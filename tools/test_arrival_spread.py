# Dry run of the launch spread in rivalcrews.lua makeCrews: the block is cut out of the file and run with stubs. Touches no game.
import os
import re
from lupa import LuaRuntime
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')
src = open(os.path.join(root, 'rivalcrews.lua'), encoding='utf8').read()
m = re.search(r'    do\n        local busy = .*?\n    end\n', src, re.S)
assert m, "the launch spread block is gone"
rv = open(os.path.join(root, 'rivals.lua'), encoding='utf8').read()
assert "ARRIVAL_SPREAD = { 15, 150 }" in rv and "SPAWN_GRACE = 60" in rv and "SKIRMISH_FIRST = { 90, 180 }" in rv
assert "BUSY_START = 0," in open(os.path.join(root, 'features.lua'), encoding='utf8').read()
lua = LuaRuntime()
lua.execute('''
os.clock = function() return 1000 end
FEATURES = { BUSY_START = 0 }
local req = require
function require(n) if n == "features" then return FEATURES end return req(n) end
CFG = { ARRIVAL_SPREAD = { 15, 150 }, BUSY_ARRIVAL = { 5, 50 }, ARRIVAL_GAP = 12 }
function spread(n)
  crews = {}
  for i = 1, n do crews[i] = {} end
''' + m.group(0) + '''
  local t = {}
  for i = 1, n do t[i] = crews[i].launchAt - 1000 end
  table.sort(t)
  return t
end
''')
def gaps(t): return [t[i+1] - t[i] for i in range(len(t) - 1)]
for _ in range(500):
    t = list(lua.eval('spread(5)').values())
    assert 15 <= t[0] and t[-1] <= 150 + 4 * 12, t
    assert min(gaps(t)) >= 12 - 1e-9, t
print("normal start: 5 crews launch between 15 and 150 s, never closer than 12 s")
lua.execute('FEATURES.BUSY_START = 1')
for _ in range(500):
    t = list(lua.eval('spread(5)').values())
    assert 5 <= t[0] and min(gaps(t)) >= 6 - 1e-9, t
print("busy start: window 5 to 50 s, 6 s apart at least")
t = list(lua.eval('spread(1)').values()); assert len(t) == 1
print("all passed")
