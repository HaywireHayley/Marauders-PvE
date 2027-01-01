# Dry run of the raid summary on the game's own results screen (endscreen.lua, #485), with widget stubs. Touches no game. The
# point: the menu always holds a collapsed results screen, and rows put in that one were never seen (2026-12-31).
import os
from lupa import LuaRuntime

SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')

def new(up):
    lua = LuaRuntime(unpack_returned_tuples=True)
    lua.execute('''
local scripts, up = ...
package.path = scripts .. '/?.lua;' .. package.path
NOW, ROWS, TOLD, UP = 0, {}, 0, up
os.clock = function() return NOW end
package.loaded.ui = { text = function(_, t) return { s = t, Text = { ToString = function() return t end } } end }
package.loaded.features = { END_SCREEN = 1 }
-- two boxes of rows; a row's Text is an FText
local function mkbox() local b = { kids = {} }
    function b.AddChild(_, t) b.kids[#b.kids + 1] = t ROWS[#ROWS + 1] = t.s end
    function b.GetChildrenCount() return #b.kids end
    function b.GetChildAt(_, i) return b.kids[i + 1] end
    return b end
KILLS, MISSIONS = mkbox(), mkbox()
local w = { GetFullName = function() return "SIGIS_EndMatch_C /Engine/Transient.X:WidgetTree.SIGIS_EndMatch" end,
    IsVisible = function() return UP end, GetAddress = function() return 7 end,
    LoggedInSuccess = function() TOLD = TOLD + 1 end,
    WidgetTree = {}, ScrollBox_Kills = KILLS, ScrollBox_Missions = MISSIONS }
function FindAllOf(cls) return cls == "SIGIS_EndMatch_C" and { w } or nil end
E = require("endscreen")
E.init({ log = function() end, valid = function(o) return o ~= nil end })
E.setSummary({ head = "ESCAPED", kills = "3 kills", loot = "2 items" }, false)
function RUN(to) while NOW < to do NOW = NOW + 0.5 E.poll() end end
''', SCRIPTS, up)
    return lua

lua = new(False)
lua.execute('RUN(12)')
assert lua.eval('#ROWS') == 0 and lua.eval('TOLD') == 0
assert lua.eval('E.state("sum")') == 'timeout'
lua.execute('E.setDeath({ "Shot by a guard" }) RUN(15)')
assert lua.eval('E.state("death")') == 'timeout', "a death waits 2 s, not 8"
print("collapsed screen: left alone, and the mod's own panel gets its turn")

lua = new(True)
lua.execute('RUN(12)')
assert lua.eval('#KILLS.kids') == 2 and lua.eval('#MISSIONS.kids') == 1 and lua.eval('TOLD') == 0 and lua.eval('E.state("sum")') == 'done'
print("a screen that is up: the rows go on it, and its XP payout isn't touched")
lua.execute('KILLS.kids, MISSIONS.kids = {}, {} RUN(20)') # the game fills the screen in and empties its boxes
assert lua.eval('#KILLS.kids') == 2 and lua.eval('#MISSIONS.kids') == 1 and lua.eval('#ROWS') == 6
lua.execute('RUN(40)')
assert lua.eval('#ROWS') == 6, "put back once, not added again and again"
print("emptied by the game: the rows are put back once")
print("all passed")
