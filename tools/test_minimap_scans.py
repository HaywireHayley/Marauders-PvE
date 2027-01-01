# Dry run of the minimap scan changes with engine stubs: the locked door list (blowtorch.lua through the census, watched by
# NotifyOnNewObject) and the space gate look (minimap.lua gates()). Touches no game.
import os
import re
from lupa import LuaRuntime

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
SCRIPTS = os.path.join(ROOT, 'mods', 'PvEDirector', 'Scripts')

def new_lua():
    lua = LuaRuntime(unpack_returned_tuples=True)
    lua.execute("package.path = ... .. '/?.lua;' .. package.path", SCRIPTS)
    return lua

SETUP = '''
SCANS, LOGS, HOOKS, TRIED = {}, {}, {}, {}
WATCH_OK = %s  -- "first": RaidGame path resolves, "second": only the SIGISPlugin path, false: neither
local function named(n) return { ToString = function() return n end } end
function mkdoor(name, x, unlocked)
    return { IsValid = function() return true end, bIsUnlocked = unlocked or false, bIsOpen = false,
        GetFName = function() return named(name) end, GetAddress = function() return name end,
        K2_GetActorLocation = function() return { X = x, Y = 0, Z = 0 } end }
end
DOORS = { mkdoor("Door_BlowTorch_C_1", 100), mkdoor("Door_BlowTorchReq01_C_2", 200), mkdoor("Door_BlowTorch_C_3", 300, true) }
function FindAllOf(cls) SCANS[cls] = (SCANS[cls] or 0) + 1 if cls == "RaidLockedDoor" then return { table.unpack(DOORS) } end return {} end
function StaticFindObject() return nil end -- (no class check here)
function NotifyOnNewObject(path, fn)
    if path:find("RaidLockedDoor") then
        TRIED[#TRIED + 1] = path
        local ok = (WATCH_OK == "first" and path == "/Script/RaidGame.RaidLockedDoor") or (WATCH_OK == "second" and path == "/Script/SIGISPlugin.RaidLockedDoor")
        if not ok then error("class not found: " .. path) end
    end
    HOOKS[path] = fn
end
FName = function(n) return { GetComparisonIndex = function() return 0 end } end
local valid = function(o) return o ~= nil and o.IsValid ~= nil and o:IsValid() end
package.loaded["pveproject"] = "/nonexistent/"
RAID = { world = "w1" }
Census = require("census")
Census.init({ valid = valid, log = function(m) LOGS[#LOGS + 1] = m end })
Census.setRaid(RAID)
Census.NATIVE = false
BT = require("blowtorch")
BT.init({ valid = valid, log = function(m) LOGS[#LOGS + 1] = m end })
BT.setRaid(RAID)
'''

def run(watch_ok):
    lua = new_lua()
    lua.execute(SETUP % watch_ok)
    return lua

# --- doors, class watched ---------------------------------------------------------------------------------------
lua = run('"first"')
assert lua.eval('Census.watching("RaidLockedDoor")'), "first path resolves"
assert lua.eval('SCANS.RaidLockedDoor') == 1, "the hook is followed by one look at what already exists"
lua.execute('now = 1000 L = BT.lockedDoors(now)')
assert lua.eval('#L') == 2, "the unlocked door is left out"
assert lua.eval('SCANS.RaidLockedDoor') == 2, "one scan, to check the hook's list against"
assert lua.eval('Census.trusted("RaidLockedDoor")') is True
for t in (1006, 1012, 1018, 1024, 1030, 1036, 1100, 1500):
    lua.execute('L = BT.lockedDoors(%d)' % t)
assert lua.eval('SCANS.RaidLockedDoor') == 2, "no scan after the first look: %s" % dict(lua.eval('SCANS'))
print("watched: the hook's list is checked against one scan, then no scan at all (rebuilt every few seconds from the census)")

lua.execute('DOORHOOK = HOOKS["/Script/RaidGame.RaidLockedDoor"] DOORHOOK(mkdoor("Door_BlowTorch_C_4", 400)) DOORHOOK(mkdoor("Default__Door_BlowTorch_C", 0)) L = BT.lockedDoors(1600)')
assert lua.eval('#L') == 3, "a door that streams in shows up; the Default__ object never does"
assert lua.eval('SCANS.RaidLockedDoor') == 2
print("a door that loads later is added by the watch; Default__ objects are skipped")

lua.execute('DOORS[1].bIsUnlocked = true L = BT.lockedDoors(1610)')
assert lua.eval('#L') == 2
print("an unlocked door drops out of the list")

lua.execute('RAID.world = "w2" RAID.doors = nil Census.setRaid(RAID) L = BT.lockedDoors(2000)')
assert lua.eval('SCANS.RaidLockedDoor') == 2, "a new world takes no scan"
print("a new world: no scan")

# --- doors, class not resolvable: the old behaviour ---------------------------------------------------------------
lua = run('false')
assert not lua.eval('Census.watching("RaidLockedDoor")')
assert any("can't watch RaidLockedDoor" in m for m in lua.eval('LOGS').values()), list(lua.eval('LOGS').values())
assert len(lua.eval('TRIED')) == 2, "both module paths were tried"
lua.execute('L = BT.lockedDoors(1000) L = BT.lockedDoors(1010) L = BT.lockedDoors(1029)')
assert lua.eval('SCANS.RaidLockedDoor') == 1
lua.execute('L = BT.lockedDoors(1031)')
assert lua.eval('SCANS.RaidLockedDoor') == 2 and lua.eval('#L') == 2
print("class not found: logged, and the old scan every 30 s stays")

# --- the second module path (first one missing) ---------------------------------------------------------------------
lua = run('"second"')
assert lua.eval('Census.watching("RaidLockedDoor")') and lua.eval('#TRIED') == 2
print("first module path missing: the second one is tried and watched")

# --- gates() (taken out of minimap.lua, which needs the whole HUD to load) ---------------------------------------------
src = open(os.path.join(SCRIPTS, 'minimap.lua'), newline='').read().replace('\r\n', '\n')
m = re.search(r'local function gates\(gs\)\n.*?\nend\n', src, re.S)
assert m, "gates() not found"
lua = new_lua()
lua.execute('''
SCANS = {}
GATES = {}
CFG = { GATE_RESCAN = 20 }
S = { joiner = false }
NOW = 0
os.clock = function() return NOW end
function valid(o) return o ~= nil end
function copy(v) return { X = v.X, Y = v.Y, Z = v.Z } end
function FindAllOf(cls) SCANS[cls] = (SCANS[cls] or 0) + 1 return GATES end
GS = { EvacSpawned = false }
''')
lua.execute(m.group(0).replace('local function gates', 'function gates', 1))
lua.execute('''
local g = {}
function mkgate(x) return { K2_GetActorLocation = function() return { X = x, Y = 0, Z = 0 } end } end
S.gateIn = 120
r = gates(GS)
''')
assert lua.eval('SCANS.EscapeZoneSpaceGate_C') is None
print("timer running: no scan")
lua.execute('S.gateIn = 0 NOW = 400 r = gates(GS) NOW = 500 r = gates(GS)')
assert lua.eval('SCANS.EscapeZoneSpaceGate_C') is None, "timer out but the game state says no gate yet: no scan"
print("host, EvacSpawned false: no scan")
lua.execute('GS.EvacSpawned = true NOW = 510 GATES = { mkgate(1), mkgate(2) } r = gates(GS)')
assert lua.eval('SCANS.EscapeZoneSpaceGate_C') == 1 and lua.eval('#r') == 2
lua.execute('S.gates = r for t = 520, 4000, 10 do NOW = t r = gates(GS) end')
assert lua.eval('SCANS.EscapeZoneSpaceGate_C') == 1, "found once: kept for the raid"
print("gates found: one scan, then kept (it was a scan every 2 minutes)")

lua.execute('S = { joiner = true } GS.EvacSpawned = false NOW = 0 SCANS = {} GATES = {} r = gates(GS)')
assert lua.eval('SCANS.EscapeZoneSpaceGate_C') == 1, "a joiner's EvacSpawned isn't trusted: it looks as before"
lua.execute('NOW = 21 r = gates(GS) NOW = 42 r = gates(GS) NOW = 63 r = gates(GS) NOW = 100 r = gates(GS) NOW = 200 r = gates(GS)')
assert lua.eval('SCANS.EscapeZoneSpaceGate_C') == 4, dict(lua.eval('SCANS'))  # 0, 21, 42 then every 120 s (>= 162)
print("joiner: the old look, every 20 s and then every 2 minutes when nothing is found")
print("all passed")
