# Dry run of the census watch that carries across worlds (census.lua), and the controller lookups built on it (player.lua,
# cache.lua), with engine stubs. Touches no game. The point: an airlock swap is a new world, and every class was scanned again
# (about ten FindAllOf of 50 ms each); with the hook's list checked once per session there are none.
import os
from lupa import LuaRuntime

SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')

def new(existing=''):
    lua = LuaRuntime(unpack_returned_tuples=True)
    lua.execute("package.path = ... .. '/?.lua;' .. package.path", SCRIPTS)
    lua.execute('''
SCANS, FIRSTS, LOGS, HOOKS = {}, {}, {}, {}
WORLD = {}   -- class name -> list of objects that exist
local n = 0
local function named(s) return { ToString = function() return s end } end
function mk(name, cls, parent)
    n = n + 1
    local o = { alive = true, id = n, name = name, cls = cls }
    o.IsValid = function() return o.alive end
    o.GetAddress = function() return 1000 + o.id end
    o.GetFName = function() return named(name) end
    o.GetClass = function() return { GetFName = function() return named(cls) end } end
    o.IsLocalController = function() return o.local_ ~= false end
    -- made of this class or a parent listed by spawn(); a recycled object is something else
    o.IsA = function(_, c) if o.recycled then return false end for _, k in ipairs(o.of or {}) do if k == c.cls then return true end end return cls == c.cls end
    return o
end
-- an object that exists: it is in the world list of its class and every parent class listed
function StaticFindObject(path) return { alive = true, cls = path:match("%.([%w_]+)$") } end
function spawn(o, ...)
    o.of = { ... }
    for _, c in ipairs({ ... }) do WORLD[c] = WORLD[c] or {} table.insert(WORLD[c], o) end
    for _, c in ipairs({ ... }) do for _, f in ipairs(HOOKS[c] or {}) do f(o) end end
end
function FindAllOf(cls) SCANS[cls] = (SCANS[cls] or 0) + 1 local out = {} for _, o in ipairs(WORLD[cls] or {}) do if o.alive and not o.name:find("^Default__") then out[#out + 1] = o end end return out end -- (a scan never lists the class default object)
function FindFirstOf(cls) FIRSTS[cls] = (FIRSTS[cls] or 0) + 1 return (FindAllOf(cls))[1] end
function NotifyOnNewObject(path, fn)
    local cls = path:match("%.([%w_]+)$")
    if NOHOOK and NOHOOK[cls] then error("class not found: " .. path) end
    HOOKS[cls] = HOOKS[cls] or {}
    table.insert(HOOKS[cls], fn)
end
FName = function() return { GetComparisonIndex = function() return 0 end } end
package.loaded["pveproject"] = "/nonexistent/"
valid = function(o) return o ~= nil and o.alive == true end
RAID = { world = "A" }
''' + existing + '''
Census = require("census")
Census.NATIVE = false
Census.init({ valid = valid, log = function(m) LOGS[#LOGS + 1] = m end })
Census.setRaid(RAID)
''')
    return lua

def logs(lua): return list(lua.eval('LOGS').values())

# --- same set: trusted after one scan, then no scan in any world ---------------------------------------------------------
lua = new()
lua.execute('''
n1 = mk("RaidAINodeStart_1", "RaidAINodeStart") spawn(n1, "RaidAINodeStart")
n2 = mk("RaidAINodeStart_2", "RaidAINodeStart") spawn(n2, "RaidAINodeStart")
cdo = mk("Default__RaidAINodeStart", "RaidAINodeStart") spawn(cdo, "RaidAINodeStart")
L = Census.all("RaidAINodeStart")
''')
assert lua.eval('#L') == 2, "the Default__ object is not an instance"
assert lua.eval('Census.trusted("RaidAINodeStart")') is True, logs(lua)
assert any("RaidAINodeStart watch matches a scan (2 objects)" in m for m in logs(lua)), logs(lua)
before = lua.eval('SCANS.RaidAINodeStart')
lua.execute('RAID.world = "B" for _, o in ipairs({ n1, n2, cdo }) do o.alive = false end')
lua.execute('m1 = mk("RaidAINodeStart_3", "RaidAINodeStart") spawn(m1, "RaidAINodeStart") L = Census.refresh("RaidAINodeStart") L2 = Census.all("RaidAINodeStart", 3)')
assert lua.eval('#L') == 1 and lua.eval('#L2') == 1
assert lua.eval('SCANS.RaidAINodeStart') == before, "a new world, and not one scan"
print("a new world: the old objects gone, the new one there, no scan (%d scans so far for the class, from the start look and the check)" % before)

# --- an object seen by both the first look and the hook is listed once ---------------------------------------------------
lua = new()
lua.execute('''
a = mk("SIGISContractActor_1", "SIGISContractActor") spawn(a, "SIGISContractActor")
L = Census.all("SIGISContractActor")
''')
assert lua.eval('#L') == 1
print("seen twice (hook and first look): listed once")

# --- the hook missed something: logged, and the class is scanned per world as before ------------------------------------------
lua = new()
lua.execute('''
a = mk("LevelStreamingVolume_1", "LevelStreamingVolume") spawn(a, "LevelStreamingVolume")
hidden = mk("LevelStreamingVolume_2", "LevelStreamingVolume") WORLD.LevelStreamingVolume[#WORLD.LevelStreamingVolume + 1] = hidden -- no hook call
L = Census.all("LevelStreamingVolume")
''')
assert lua.eval('Census.trusted("LevelStreamingVolume")') is False
assert any("LevelStreamingVolume watch differs from a scan" in m and "1 the hook missed" in m for m in logs(lua)), logs(lua)
assert lua.eval('#L') == 2, "the scan's answer is what is returned"
s0 = lua.eval('SCANS.LevelStreamingVolume')
lua.execute('RAID.world = "B" b = mk("LevelStreamingVolume_3", "LevelStreamingVolume") spawn(b, "LevelStreamingVolume") L = Census.refresh("LevelStreamingVolume")')
assert lua.eval('SCANS.LevelStreamingVolume') == s0 + 1, "the old path: one scan in the new world"
print("a hook that misses an object: logged, the class is scanned once per world as before")

# --- something the hook saw that a scan doesn't list -------------------------------------------------------------------------
lua = new()
lua.execute('''
a = mk("RaidFrigateStationDock_1", "RaidFrigateStationDock") spawn(a, "RaidFrigateStationDock")
ghost = mk("RaidFrigateStationDock_2", "RaidFrigateStationDock") for _, f in ipairs(HOOKS.RaidFrigateStationDock) do f(ghost) end -- hooked, not in a scan
L = Census.all("RaidFrigateStationDock")
''')
assert lua.eval('Census.trusted("RaidFrigateStationDock")') is False
assert any("1 extra, e.g. RaidFrigateStationDock_2" in m for m in logs(lua)), logs(lua)
print("an extra object in the hook's list: logged with its name, not trusted")

# --- a class whose hook can't be made ---------------------------------------------------------------------------------------
lua = new('NOHOOK = { RaidRepActor = true }')
assert not lua.eval('Census.watching("RaidRepActor")')
assert any("can't watch RaidRepActor" in m for m in logs(lua))
lua.execute('r = mk("MineStaticActor_1", "RaidRepActor") spawn(r, "RaidRepActor") L = Census.all("RaidRepActor")')
assert lua.eval('#L') == 1
print("a class that can't be hooked: logged, scanned as before")

# --- your controllers ---------------------------------------------------------------------------------------------------------
lua = new()
lua.execute('''
menu = mk("MenuPlayerController_1", "MenuPlayerController_C") spawn(menu, "PlayerController")
mainpc = mk("MainPlayerController_1", "MainPlayerController_C") spawn(mainpc, "PlayerController")
Player = require("player") Player.init({ valid = valid })
Cache = require("cache") Cache.init(valid)
c1 = Player.controller()
r1 = Cache.raidPc()
m1 = Cache.menuPc()
''')
assert lua.eval('c1 ~= nil and r1 == mainpc and m1 == menu')
assert lua.eval('Census.trusted("PlayerController")') is True, logs(lua)
scans = lua.eval('SCANS.PlayerController')
assert lua.eval('FIRSTS.MainPlayerController_C') is None and lua.eval('FIRSTS.MenuPlayerController_C') is None
# an airlock: the world changes, the controllers are new
lua.execute('''
RAID.world = "B"
menu.alive = false mainpc.alive = false
mainpc2 = mk("MainPlayerController_2", "MainPlayerController_C") spawn(mainpc2, "PlayerController")
Player.reset()
c2 = Player.controller()
r2 = Cache.raidPc()
m2 = Cache.menuPc()
''')
assert lua.eval('r2 == mainpc2 and c2 == mainpc2 and m2 == nil'), "the new controller found, no menu one"
assert lua.eval('SCANS.PlayerController') == scans, "no scan for the controllers in a new world"
assert lua.eval('FIRSTS.MainPlayerController_C') is None and lua.eval('FIRSTS.MenuPlayerController_C') is None
print("airlock swap: your new controller found from the hook's list (no FindAllOf, no FindFirstOf)")

# --- memory given to something else: the address is valid again, but it's a mesh now (the second raid never loaded, 2026-12-31) ---
for hook in (True, False): # the hook's list, and the kept list of a class it isn't trusted for
    lua = new()
    lua.execute("""
a1 = mk("Contract_1", "SIGISContractActor") spawn(a1, "SIGISContractActor")
a2 = mk("Contract_2", "SIGISContractActor") spawn(a2, "SIGISContractActor")
if ... then Census.all("SIGISContractActor") RAID.world = "B"
else
    ghost = mk("Ghost", "SIGISContractActor") WORLD.SIGISContractActor[3] = ghost -- (the hook missed it: not trusted)
    Census.all("SIGISContractActor")
end
a1.recycled = true
L = Census.all("SIGISContractActor")
LEFT = {} for _, o in ipairs(L) do LEFT[#LEFT + 1] = o.name end
""", hook)
    assert bool(lua.eval('Census.trusted("SIGISContractActor")')) is hook, logs(lua)
    left = list(lua.eval('LEFT').values())
    assert "Contract_1" not in left and "Contract_2" in left, left
print("recycled memory: an object whose address now holds something else is dropped from both lists")
print("all passed")
