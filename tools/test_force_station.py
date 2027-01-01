# Dry run of rivalships.lua chooseStation with a condition's forced station: cut out of the file and run with stubs. Touches no game.
import os
import re
from lupa import LuaRuntime
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')
src = open(os.path.join(root, 'rivalships.lua'), encoding='utf8').read()
m = re.search(r'local function chooseStation\(c\).*?\nend\n', src, re.S)
assert m, "chooseStation is gone"
cond = open(os.path.join(root, 'conditions.lua'), encoding='utf8').read()
assert 'k == "station"' in cond and 'function M.station()' in cond
lua = LuaRuntime()
lua.execute('''
valid = function(o) return o ~= nil end
CFG = { STATION_CROWD = 1 }
R = { conditions = { station = function() return FORCE end } }
function berthFree(b) return b end
function stationCapacity(st) return 1 end
function stationLoad(st, c) return 0 end
local function mk(n) return { name = n, berths = { true }, frigate = nil } end
S = { stations = { mk("Navy Outpost"), mk("Spaceport"), mk("Merchant"), mk("Fortress") } }
''' + m.group(0).replace('local function', 'function', 1) + '''
function pickMany(n) local seen = {} for i = 1, n do local st = chooseStation({}) seen[st and st.name or "none"] = true end return seen end
''')
def names(force, n=200):
    lua.execute('FORCE = ' + ('nil' if force is None else '"%s"' % force))
    return sorted(lua.eval('pickMany(%d)' % n).keys())
assert names(None) == ['Fortress', 'Merchant', 'Navy Outpost', 'Spaceport']
assert names('navyoutpost') == ['Navy Outpost']
assert names('nosuchplace') == ['Fortress', 'Merchant', 'Navy Outpost', 'Spaceport']  # a name that matches nothing changes nothing
lua.execute('S.stations[1].berths = { false }')  # Navy Outpost full: still the only one
assert names('navyoutpost') == ['Navy Outpost']
print("a condition's station: every crew picks it, full berths or not; no condition or an unknown name: as before")
print("all passed")
