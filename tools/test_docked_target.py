# Dry run of rivalcombat.lua playerDocked(): the function is cut out of the file and run with stubs. Touches no game.
import os
import re
from lupa import LuaRuntime
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts', 'rivalcombat.lua'), encoding='utf8').read()
m = re.search(r'local function playerDocked\(\).*?\nend\n', src, re.S)
assert m, "playerDocked is gone"
assert "and not playerDocked() then -- (#559)" in src, "lookForFights must skip a docked ship"
assert 'endParty(p, "stopped: your ship docked")' in src
rv = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts', 'rivals.lua'), encoding='utf8').read()
assert 'Combat.disengage(c, now, "your ship docked")' in rv and "if c.target.player and Combat.playerDocked() then reachable = false end" in rv
lua = LuaRuntime()
lua.execute('valid = function(o) return o ~= nil end S = {}\n' + m.group(0) + '\nfunction check() return playerDocked() end')
def run(setup): lua.execute('S = {}\n' + setup); return lua.eval('check()')
assert run('') is False
assert run('S.playerShip = { bDocked = false } S.homeInside = { is_Currently_Docked = false }') is False
assert run('S.playerShip = { bDocked = true }') is True
assert run('S.playerShip = { bDocked = false } S.homeInside = { is_Currently_Docked = true }') is True
print("docked ship: not a target, no boarding; flying: unchanged")
print("all passed")
