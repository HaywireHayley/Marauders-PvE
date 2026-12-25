# Dry run of attachfix.lua (taking a gun part off in a raid) with engine stubs. Touches no game.
#   * what the game does offline (Tested): it clears the gun item's string and trims the rounds but returns nothing and leaves the
#     slot actor: the part is given back, the actor destroyed, the extra rounds returned
#   * the game also gave the part back: nothing is doubled
#   * pockets full: the part is dropped
#   * a gun whose string is 0 while it carries an actor (no change seen): left alone
import os
from lupa import LuaRuntime

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
SCRIPTS = os.path.join(ROOT, 'mods', 'PvEDirector', 'Scripts')
lua = LuaRuntime(unpack_returned_tuples=True)
lua.execute("package.path = ... .. '/?.lua;' .. package.path", SCRIPTS)

lua.execute(r'''
local function name(n) return { ToString = function() return n end } end
function FName(s) return s end
function CreateInvalidObject() return nil end
HOOKS = {}
function RegisterHook(path, pre, post) HOOKS[path] = { pre = pre, post = post } return 1, 1 end
local function param(v) return { get = function() return v end } end
function P(v) return param(v) end

package.preload["itemdata"] = function() return { get = function(row)
    if row:find("Mag") or row:find("Scope") then return { type = 15, w = 1, h = 2 } end
    return { type = 0, w = 6, h = 2 } end } end
POCKET_FREE = true
package.preload["pockets"] = function() return {
    cells = function() return {} end,
    find = function(cells, row) if POCKET_FREE then return "PocketLeft", 0, 1, false end end } end
FLASH = {}
package.preload["hints"] = function() return { flash = function(pc, t) FLASH[#FLASH + 1] = t end } end
GIVEN_AMMO = {}
package.preload["loadout"] = function() return { giveAmmo = function(g, n) GIVEN_AMMO[#GIVEN_AMMO + 1] = n end } end

function valid(o) return o ~= nil and type(o) == "table" and (not o.IsValid or o.IsValid()) end
LOGS = {}

-- world: a gun item, other items, a weapon in hand
function world(att, haveMagItem, gunClip)
    ADDED, DROPPED, DESTROYED, CALLS = {}, {}, 0, {}
    local items = {}
    local store = { Attachments = att, StackAmount = gunClip }
    GUNITEM = setmetatable({ UniqueItemGUID = name("16620993"), ItemData = name("SVT40Rifle"), MotherItemGUID = name("Sec") }, {
        __index = function(t, k) if k == "Attachments" then return name(store.Attachments) end return store[k] end,
        __newindex = function(t, k, v) store[k] = v end })
    items[#items + 1] = GUNITEM
    if haveMagItem then items[#items + 1] = { UniqueItemGUID = name("111"), ItemData = name(haveMagItem), Attachments = name("0"), MotherItemGUID = name("PocketLeft") } end
    INV = { StashedItems = { ForEach = function(self, f) for i, it in ipairs(items) do f(i, { get = function() return it end }) end end },
        IsValid = function() return true end,
        Server_AddItem = function(self, row, n, cond, con, pos, rot, id, a, b, c) ADDED[#ADDED + 1] = { row = row, con = con, id = id } end,
        Server_DropInHud = function(self, id) DROPPED[#DROPPED + 1] = id end,
        Server_UnEquipItem = function(self, id, slot) CALLS[#CALLS + 1] = "unequip " .. id .. " " .. slot end,
        Server_EquipItem = function(self, id, slot) CALLS[#CALLS + 1] = "equip " .. id .. " " .. slot end }
    MAGACTOR = { IsValid = function() return DESTROYED == 0 end, K2_DestroyActor = function() DESTROYED = DESTROYED + 1 end }
    SIGHTACTOR = { IsValid = function() return true end, K2_DestroyActor = function() end }
    GUN = { IsValid = function() return true end, UUIDSIGIS = name("16620993"), MagSlot = MAGACTOR, SightSlot = SIGHTACTOR,
        CurrentAmmoInClip = gunClip, WeaponConfig = { AmmoPerClip = 10 } }
    MAG2 = { IsValid = function() return MAG2_GONE == nil end, K2_DestroyActor = function() MAG2_GONE = true end }
    SIGHT2 = { IsValid = function() return true end, K2_DestroyActor = function() end }
    MAG2_GONE = nil
    -- the second copy the game spawns for the same item (Tested 2026-12-10), and an unrelated gun
    GUN2 = { IsValid = function() return true end, UUIDSIGIS = name("16620993"), MagSlot = MAG2, SightSlot = SIGHT2,
        CurrentAmmoInClip = gunClip, WeaponConfig = { AmmoPerClip = 10 }, GetAddress = function() return 2 end }
    OTHER = { IsValid = function() return true end, UUIDSIGIS = name("36299626"), MagSlot = { IsValid = function() return true end }, GetAddress = function() return 3 end }
    GUN.GetAddress = function() return 1 end
    local list = { GUN2, OTHER, GUN }
    EQUIPPED = {}
    PC = { Pawn = { IsValid = function() return true end, CurrentWeapon = GUN,
        ServerEquipWeapon = function(self, g) EQUIPPED[#EQUIPPED + 1] = g end,
        Inventory = { ForEach = function(self, f) for i, w in ipairs(list) do f(i, { get = function() return w end }) end end } },
        IsValid = function() return true end }
    package.loaded["player"] = { controller = function() return PC end, inventory = function() return INV end }
    return items
end

require("attachfix").init({ log = function(m) LOGS[#LOGS + 1] = m end, valid = valid })
REMOVE = "/Script/SIGISPlugin.SIGISInventoryComponent:Server_InMatchRemoveAttachmentFromWeapon"
AF = require("attachfix")
T = 100
os.clock = function() return T end
function look() AF.frame(PC, true) end
function tick(dt) T = T + dt AF.frame(PC, true) end
function setatt(a) GUNITEM.Attachments = a end
function att() return GUNITEM.Attachments:ToString() end
''')

g = lua.globals()
res = []
def check(name, cond, extra=""):
    print(("ok   " if cond else "FAIL ") + name, extra)
    res.append(bool(cond))

SVT = "0!0!0!SVT4020Mag!0!0!SVT40Scope"
def fresh(att, clip=20):
    g.world(att, None, clip)
    lua.execute("GIVEN_AMMO = {}; FLASH = {}")
    lua.execute("require('attachfix')")  # (the module's throttle: let every look through)
    lua.execute("package.loaded['attachfix']._reset()")
    g.look()            # first look: remembers the string

# 1. the game strips the string and trims the rounds, nothing else (magazine, slot 3)
fresh(SVT)
g.setatt("0!0!0!0!0!0!SVT40Scope")
g.look()
check("part given back to the pockets", len(g.ADDED) == 1 and g.ADDED[1].row == "SVT4020Mag" and g.ADDED[1].con == "PocketLeft")
check("part id is numeric", g.ADDED[1].id.isdigit())
check("mag actor destroyed", g.DESTROYED == 1 and g.GUN.MagSlot is None)
check("scope actor untouched", g.GUN.SightSlot is not None)
check("clip cut to the gun's own size", g.GUN.CurrentAmmoInClip == 10 and g.GUNITEM.StackAmount == 10)
check("the 10 extra rounds went back", g.GIVEN_AMMO[1] == 10)
g.look()
check("a second look does nothing more", len(g.ADDED) == 1 and len(g.GIVEN_AMMO) == 1)

# 2. the scope (slot 6): the sight actor goes, rounds untouched
fresh(SVT)
g.setatt("0!0!0!SVT4020Mag!0!0!0")
g.look()
check("scope given back", len(g.ADDED) == 1 and g.ADDED[1].row == "SVT40Scope")
check("sight emptied", g.GUN.SightSlot is None)
check("clip untouched by a scope", g.GUN.CurrentAmmoInClip == 20 and len(g.GIVEN_AMMO) == 0)

# 3. both off in one look
fresh(SVT)
g.setatt("0!0!0!0!0!0!0")
g.look()
check("both parts given back", len(g.ADDED) == 2)

# 4. the game gave the part back itself: not doubled
fresh(SVT)
lua.execute("""
EXTRA = true
local old = INV.StashedItems.ForEach
INV.StashedItems.ForEach = function(self, f)
    old(self, f)
    f(99, { get = function() return { UniqueItemGUID = { ToString = function() return "222" end },
        ItemData = { ToString = function() return "SVT4020Mag" end }, MotherItemGUID = { ToString = function() return "PocketLeft" end },
        Attachments = { ToString = function() return "0" end } } end })
end""")
g.setatt("0!0!0!0!0!0!SVT40Scope")
g.look()
check("game returned the part: nothing added", len(g.ADDED) == 0, len(g.ADDED))
check("its slot is still emptied", g.GUN.MagSlot is None)

# 5. pockets full: dropped
g.POCKET_FREE = False
fresh(SVT)
g.setatt("0!0!0!0!0!0!SVT40Scope")
g.look()
check("full pockets: dropped at the feet", len(g.DROPPED) == 1 and g.ADDED[1].con == "Equipment" and "dropped" in g.FLASH[len(g.FLASH)])
g.POCKET_FREE = True

# 6. a gun with a string of 0 and actors it came with: left alone
fresh("0!0!0!0!0!0!0")
g.look()
check("no change, no action", len(g.ADDED) == 0 and g.GUN.MagSlot is not None and g.GUN.SightSlot is not None)

# 6b. two copies of the gun (the game equips every item twice): the part comes off both, an unrelated gun is untouched
fresh(SVT)
g.setatt("0!0!0!0!0!0!SVT40Scope")
g.look()
check("the other copy's mag emptied too", g.GUN.MagSlot is None and g.GUN2.MagSlot is None)
check("the other copy's scope stays", g.GUN2.SightSlot is not None)
check("an unrelated gun is left alone", g.OTHER.MagSlot is not None)
check("the part was given back once", len(g.ADDED) == 1)
check("the other copy's clip cut too", g.GUN2.CurrentAmmoInClip == 10)

# 6c. putting a part on (Tested: the game writes the string and takes the part item but builds no actor): the gun item is
# unequipped, then equipped, then the new gun is put in your hands
fresh("0!0!0!SVT4020Mag!0!0!0")
lua.execute("GUN.SightSlot = nil")
g.setatt("0!0!0!SVT4020Mag!0!0!SVT40Scope")
g.look()
check("nothing at once", len(g.CALLS) == 0)
g.tick(0.4)
check("unequipped first, in the Sec slot", len(g.CALLS) == 1 and g.CALLS[1] == "unequip 16620993 5", list(g.CALLS.values()))
g.tick(0.4)
check("then equipped", len(g.CALLS) == 2 and g.CALLS[2] == "equip 16620993 5")
lua.execute("""NEWGUN = { IsValid = function() return true end, UUIDSIGIS = { ToString = function() return '16620993' end },
    GetAddress = function() return 9 end }
PC.Pawn.CurrentWeapon = nil
local list = {}
PC.Pawn.Inventory = { ForEach = function(self, f) f(1, { get = function() return NEWGUN end }) end }""")
g.tick(0.4)
check("the new gun is put in your hands", len(g.EQUIPPED) == 1 and lua.eval("EQUIPPED[1] == NEWGUN"))
g.tick(0.4); g.tick(0.4)
check("done: no more calls", len(g.CALLS) == 2 and len(g.EQUIPPED) == 1 and len(g.ADDED) == 0)

# 6d. a magazine put on: the slot still holds the default magazine, so the gun is built again
fresh("0!0!0!0!0!0!SVT40Scope")
lua.execute("GUN.MagSlot = { IsValid = function() return true end, GetClass = function() return { GetFName = function() return { ToString = function() return 'SVT40_Default_Magazine_C' end } end } end }")
g.setatt("0!0!0!SVT4020Mag!0!0!SVT40Scope")
g.look(); g.tick(0.4)
check("default magazine does not count as built", len(g.CALLS) == 1 and g.CALLS[1] == "unequip 16620993 5")

# 6e. the game built the actor itself: nothing to do
fresh("0!0!0!SVT4020Mag!0!0!0")
g.setatt("0!0!0!SVT4020Mag!0!0!SVT40Scope")
g.look(); g.tick(0.4); g.tick(0.4)
check("part already has its actor: left alone", len(g.CALLS) == 0)

# 7. a string field that is not an attachment row: left alone
fresh("0!0!0!SVT40Rifle!0!0!0")
g.setatt("0!0!0!0!0!0!0")
g.look()
check("not an attachment: nothing", len(g.ADDED) == 0)

print(len(res), "checks,", res.count(False), "failed")
raise SystemExit(0 if all(res) else 1)
