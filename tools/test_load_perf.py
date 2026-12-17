# Dry run of the raid load changes with stubs for the engine: fastload.lua (raise, restore, skip what a build lacks) and
# invsync.lua (nothing during the loading screen; your inventory from the controller, not a scan). Touches no game.
import os
import sys
from lupa import LuaRuntime

SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')
lua = LuaRuntime(unpack_returned_tuples=True)
lua.execute("package.path = ... .. '/?.lua;' .. package.path", SCRIPTS)

lua.execute('''
CMDS, LOGS, SCANS, ASKED = {}, {}, {}, {}
CV = { ["s.AsyncLoadingTimeLimit"] = 5.0, ["s.LevelStreamingActorsUpdateTimeLimit"] = 5.0,
       ["s.PriorityLevelStreamingActorsUpdateExtraTime"] = 5.0, ["s.LevelStreamingComponentsRegistrationGranularity"] = 10.0 }
-- (LevelStreamingAddPrimitiveGranularity is missing in this stand in build: it reads 0)
local kismet = { IsValid = function() return true end,
    GetConsoleVariableFloatValue = function(_, name) return CV[name] or 0 end,
    ExecuteConsoleCommand = function(_, pc, cmd) local n, v = cmd:match("^(%S+) (%S+)$") CMDS[#CMDS + 1] = cmd CV[n] = tonumber(v) end }
local pc = { IsValid = function() return true end }
PC = pc
function StaticFindObject(path)
    if path == "/Script/Engine.Default__KismetSystemLibrary" then return kismet end
    ASKED[#ASKED + 1] = path
    return nil
end
function FindAllOf(cls) SCANS[cls] = (SCANS[cls] or 0) + 1 return {} end
''')

# --- fastload -------------------------------------------------------------------------------------------------
lua.execute('''
package.loaded["features"] = { FAST_LOAD = 1 }
FL = require("fastload")
FL.init({ log = function(m) LOGS[#LOGS + 1] = m end })
''')
lua.execute('assert(FL.apply(PC), "apply")')
assert lua.eval('#CMDS') == 4, lua.eval('table.concat(CMDS, ", ")')
assert lua.eval('CV["s.AsyncLoadingTimeLimit"]') == 50 and lua.eval('CV["s.LevelStreamingComponentsRegistrationGranularity"]') == 100
assert lua.eval('FL.active()')
print("raised the four budgets this build has:", lua.eval('table.concat(CMDS, ", ")'))
assert any("AddPrimitiveGranularity reads 0" in m for m in lua.eval('LOGS').values()), lua.eval('table.concat(LOGS, " | ")')
print("a budget this build lacks is left alone and logged")

lua.execute('assert(not FL.apply(PC), "second apply is a no op")')
assert lua.eval('#CMDS') == 4
lua.execute('FL.tick(PC, true)')
assert lua.eval('#CMDS') == 4 and lua.eval('FL.active()'), "tick while loading keeps them"
lua.execute('FL.tick(PC, false)')
assert not lua.eval('FL.active()')
assert lua.eval('CV["s.AsyncLoadingTimeLimit"]') == 5 and lua.eval('CV["s.LevelStreamingActorsUpdateTimeLimit"]') == 5
assert lua.eval('CV["s.LevelStreamingComponentsRegistrationGranularity"]') == 10
print("the game's own values back when the loading screen lifts")

lua.execute('package.loaded["features"].FAST_LOAD = 0 CMDS = {}')
lua.execute('assert(not FL.apply(PC)) FL.tick(PC, true)')
assert lua.eval('#CMDS') == 0 and not lua.eval('FL.active()')
print("FAST_LOAD 0: nothing is touched")

lua.execute('package.loaded["features"].FAST_LOAD = 1 CMDS = {} FL.apply(PC)')
lua.execute('package.loaded["features"].FAST_LOAD = 0 FL.tick(PC, true)')
assert not lua.eval('FL.active()') and lua.eval('CV["s.AsyncLoadingTimeLimit"]') == 5
print("switched off in F10 mid load: values back")

# --- invsync --------------------------------------------------------------------------------------------------
lua.execute('''
SCANS, ASKED = {}, {}
local function named(n) return { ToString = function() return n end } end
local function cls(n) return { GetFName = function() return named(n) end } end
INV = { GetFullName = function() return "SIGISInventoryComponent /Game/Maps/X.X:PersistentLevel.MainPlayerController_C_1.Inv" end,
        IsValid = function() return true end, StashedItems = { ForEach = function() end } }
local controller = { IsValid = function() return true end, bShowMouseCursor = true,
    GetClass = function() return cls("MainPlayerController_C") end,
    IsInputKeyDown = function() return false end,
    K2_GetComponentsByClass = function() return { { get = function() return INV end } } end }
CTRL = controller
FName = function(n) return n end
function StaticFindObject(path) ASKED[#ASKED + 1] = path return nil end
LOADING = true
IS = require("invsync")
IS.init({ log = function() end, valid = function(o) return o ~= nil end, loading = function() return LOADING end })
''')
lua.execute('IS.tick(CTRL)')
assert lua.eval('next(SCANS)') is None, dict(lua.eval('SCANS'))
print("loading screen up: invsync scans nothing")

lua.execute('LOADING = false IS.tick(CTRL)')
scans = dict(lua.eval('SCANS'))
assert "SIGISInventoryComponent" not in scans, scans
assert scans.get("InventoryContainerWidget") == 1, scans
print("screen lifted: widgets looked up once, your inventory taken from the controller (no SIGISInventoryComponent scan)")
