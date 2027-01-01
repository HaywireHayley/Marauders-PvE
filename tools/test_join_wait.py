# Dry run of a co-op JOIN that waits for the host's raid (launch.lua, Features:JOIN_WAIT, #743), with engine stubs and a clock
# of its own. Touches no game and no network.
import os
import sys
import tempfile
from lupa import LuaRuntime

SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')

def new(flag):
    root = tempfile.mkdtemp().replace('\\', '/') + '/'
    for d in ('config', 'bridge'):
        os.mkdir(root + d)
    lua = LuaRuntime(unpack_returned_tuples=True)
    lua.execute('''
local scripts, root, flag = ...
package.path = scripts .. '/?.lua;' .. package.path
NOW, CMDS, LOGS, MAP, HOOKS = 0, {}, {}, "/Game/Maps/MainMenu.MainMenu", {}
os.clock = function() return NOW end
for _, m in ipairs({ "mappick", "conditions", "hire" }) do package.loaded[m] = { map = function() end, maps = function() end } end
package.loaded.loading = setmetatable({}, { __index = function() return function() end end })
package.loaded.pveproject, package.loaded.pvebackend = root, root
package.loaded.features = { JOIN_WAIT = flag }
local kismet = { ExecuteConsoleCommand = function(_, _, cmd) CMDS[#CMDS + 1] = { NOW, cmd } end }
function StaticFindObject(p) if p:find("KismetSystemLibrary") then return kismet end return nil end
function FindFirstOf() return nil end
function RegisterHook(name, fn) HOOKS[name] = fn end
local world = { GetFullName = function() return "World " .. MAP end }
PC = { GetWorld = function() return world end }
Launch = require("launch")
Launch.init({ CFG = { OFFLINE_BACKEND_FLAG = root .. "flag", MM_SEARCH_SECONDS = 1e9, SPACE_MAPS = {}, MAP_POOL = { "Space_Alpha" } },
    log = function(m) LOGS[#LOGS + 1] = m end, valid = function(o) return o ~= nil end, RAID_OPTS = "?CREW=solo1" })
function RUN(to) while NOW < to do NOW = NOW + 0.5 Launch.update(PC) end end
''', SCRIPTS, root, flag)
    open(root + 'flag', 'w').close()
    with open(root + 'config/coop_join.txt', 'w') as f:
        f.write('10.0.0.2\n')
    return lua, root

def cmds(lua): return [(c[1], c[2].split('?')[0]) for c in lua.eval('CMDS').values()]
def logs(lua): return list(lua.eval('LOGS').values())

lua, root = new(0)
lua.execute('RUN(200)')
got = cmds(lua)
assert [c for _, c in got] == ['open 10.0.0.2:7777', 'cancel'], got
print("off: one try, then it stops, as before")

lua, root = new(1)
lua.execute('RUN(100)')
got = cmds(lua)
opens = [t for t, c in got if c.startswith('open')]
assert all(c == 'open 10.0.0.2:7777' for _, c in got if c != 'cancel'), got
assert len(opens) >= 3 and 34 <= opens[1] - opens[0] <= 37 and 22 <= opens[2] - opens[1] <= 25, opens
assert not os.path.exists(root + 'config/coop_join.txt')
print("on: tried again every 23 s, always the same host")

lua.execute('MAP = "/Game/Maps/Space_Alpha.Space_Alpha" RUN(110) N = #CMDS MAP = "/Game/Maps/MainMenu.MainMenu" RUN(300)')
assert lua.eval('#CMDS == N'), "no more tries once you've been in a raid"
print("in the raid and home again: the wait is over")

lua, root = new(1)
lua.execute('RUN(30) HOOKS["/Script/SIGISPlugin.SIGISGameInstanceGraphQL:AwsWs_StartSoloMatchMaking"]() N = #CMDS RUN(200)')
assert lua.eval('#CMDS == N'), cmds(lua)
assert any('raid of your own' in m for m in logs(lua)), logs(lua)
print("your own raid ends the wait")

lua, root = new(1)
lua.execute('RUN(30)')
with open(root + 'config/coop_join.txt', 'w') as f:
    f.write('10.0.0.3\n')
lua.execute('RUN(70)')
assert cmds(lua)[-1][1] in ('open 10.0.0.3:7777', 'cancel') and ('open 10.0.0.3:7777' in [c for _, c in cmds(lua)]), cmds(lua)
print("a new JOIN replaces the old one")

lua, root = new(1)
lua.execute('RUN(1200) N = #CMDS RUN(1400)')
assert lua.eval('#CMDS == N'), "stops after 15 minutes"
print("stops after 15 minutes\nall passed")
sys.exit(0)
