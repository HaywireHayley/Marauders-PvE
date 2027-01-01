# finishBuilding stops when its time budget is spent and the rest wait for the next update. Stubs only, no game.
import os
import re
from lupa import LuaRuntime
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts', 'rivals.lua'), encoding='utf8').read()
m = re.search(r'local BUILD_BUDGET = 0\.03\nlocal function finishBuilding\(now, mark\).*?\nend\n', src, re.S)
assert m, "BUILD_BUDGET / finishBuilding are gone"
lua = LuaRuntime()
lua.execute('''
t = 0
os.clock = function() return t end
S = { building = {} }
X = { log = function() end, raid = function() return { bots = {} } end }
Bodies = { finishBody = function(b) t = t + 0.05 return nil end }   -- each body takes 50 ms and is not done yet
CFG = {}
''' + m.group(0).replace('local function', 'function').replace('local BUILD_BUDGET', 'BUILD_BUDGET'))
lua.execute('for i = 1, 4 do S.building[i] = { b = { stage = 0 } } end calls = 0 Bodies.finishBody = function(b) calls = calls + 1 t = t + 0.05 return nil end finishBuilding(0, function() end)')
assert lua.eval('calls') == 1, "one 50 ms body spends the 30 ms budget: the other three wait"
lua.execute('calls = 0 t = 0 for i = 1, 4 do S.building[i] = { b = { stage = 0 } } end Bodies.finishBody = function(b) calls = calls + 1 t = t + 0.001 return nil end finishBuilding(0, function() end)')
assert lua.eval('calls') == 4, "quick bodies all get their turn"
lua.execute("calls = 0 t = 0 S.building = {} for i = 1, 4 do S.building[i] = { b = { stage = 0 } } end Bodies.finishBody = function(b) calls = calls + 1 t = t + 0.05 return false end finishBuilding(0, function() end)")
assert lua.eval("calls") == 1 and lua.eval("#S.building") == 3, "finished bodies leave the list; the budget still holds"
print("a slow body spends the update's budget; quick ones all run")
print("all passed")
