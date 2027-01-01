# Dry run of bots.lua inView and fullTick: cut out of the file and run with stubs. Touches no game.
import os
import re
from lupa import LuaRuntime
here = os.path.dirname(os.path.abspath(__file__))
def read(n): return open(os.path.join(here, '..', 'mods', 'PvEDirector', 'Scripts', n), encoding='utf8').read()
src, civ, mn = read('bots.lua'), read('civilians.lua'), read('main.lua')
m = re.search(r'local function inView\(at\).*?\nend\n.*?\nlocal function fullTick\(e, now, at\).*?\nend\n', src, re.S)
assert m, "inView / fullTick are gone"
assert "fullTick(e, os.clock(), e.updAt)" in src, "updateBots must call it"
assert "X.fullTick(c, now, c.at)" in civ, "civilians must call it (they are not in raid.bots)"
assert "fullTick = Bots.fullTick" in mn, "main.lua must hand it to Civilians.init"
assert "M.fullTick = fullTick" in src
assert "inView(e.updAt)" in src, "a far bot in view keeps full animation"
lua = LuaRuntime()
lua.execute('''
_G.PVE_PROF = {}
M = {}
calls = 0
function comp(iv) return { PrimaryComponentTick = { TickInterval = iv }, SetComponentTickInterval = function(self, v) self.PrimaryComponentTick.TickInterval = v calls = calls + 1 end } end
function mk(a, c) return { bot = { CharacterMovement = comp(a), Mesh = comp(c) } } end
function bad(e) return e.bot.CharacterMovement.PrimaryComponentTick.TickInterval > 0 or e.bot.Mesh.PrimaryComponentTick.TickInterval > 0 end
''' + m.group(0).replace('local function', 'function'))
# camera at the origin looking along +X
lua.execute('M.view = { x = 0, y = 0, z = 0, fx = 1, fy = 0, fz = 0, at = os.clock() }')
assert lua.eval('inView({ X = 5000, Y = 0, Z = 0 })') and lua.eval('inView({ X = 5000, Y = 3000, Z = 0 })')
assert not lua.eval('inView({ X = -5000, Y = 0, Z = 0 })') and not lua.eval('inView({ X = 0, Y = 5000, Z = 0 })')
assert lua.eval('inView({ X = -100, Y = 0, Z = 0 })')                               # right next to you counts
lua.execute('e = mk(0.1, 0.1) fullTick(e, 10, { X = 5000, Y = 0, Z = 0 })')          # in view: mended at once
assert not lua.eval('bad(e)') and lua.eval('PVE_PROF.tickFixes') == 1
lua.execute('e.bot.Mesh.PrimaryComponentTick.TickInterval = 0.1 fullTick(e, 10.02, { X = 5000, Y = 0, Z = 0 })')
assert not lua.eval('bad(e)')                                                         # in view: put back on the very next call
lua.execute('b = mk(0.1, 0.1) fullTick(b, 20, { X = -5000, Y = 0, Z = 0 }) b.bot.Mesh.PrimaryComponentTick.TickInterval = 0.1')
lua.execute('fullTick(b, 20.1, { X = -5000, Y = 0, Z = 0 })')                         # behind you: only twice a second
assert lua.eval('b.bot.Mesh.PrimaryComponentTick.TickInterval') == 0.1
lua.execute('fullTick(b, 20.6, { X = -5000, Y = 0, Z = 0 })')
assert not lua.eval('bad(b)')
lua.execute('M.view = nil z = mk(0.1, 0.1) fullTick(z, 30, nil)')                    # no camera: everything counts as seen
assert not lua.eval('bad(z)')
lua.execute('calls = 0 e2 = mk(0, 0) fullTick(e2, 40, { X = 5000, Y = 0, Z = 0 })')
assert lua.eval('calls') == 0                                                         # already every frame: nothing written
lua.execute('e3 = { bot = {} } fullTick(e3, 50, nil)')                                # a broken bot is skipped, not an error
print("in view: ticked every frame again on every update; behind you: twice a second")
print("all passed")
