# Dry run of bots.lua animDistance: cut out of the file and run with stubs. Touches no game.
import os
import re
from lupa import LuaRuntime
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts', 'bots.lua'), encoding='utf8').read()
m = re.search(r'local function animDistance\(e, cam, farOn\).*?\nend\n', src, re.S)
assert m, "animDistance is gone"
lua = LuaRuntime()
lua.execute('''
CFG = { ANIM_FAR = 6000 }
now = 100
os.clock = function() return now end
function dist(a, b) return math.abs(a.X - b) end
_G.PVE_PROF = nil
rendered = false
inCone = false
function inView(at) return inCone end
function mk(x) local mesh = { VisibilityBasedAnimTickOption = 1, bEnableUpdateRateOptimizations = false }
  return { Mesh = mesh, K2_GetActorLocation = function() return { X = x } end, WasRecentlyRendered = function(self, t) return rendered end } end
''' + m.group(0).replace('local function', 'function', 1))
def run(x, rend, adv=0.0, e=None):
    lua.execute(f'now = now + {adv} rendered = {str(rend).lower()}')
    if e: lua.execute('E = ' + e)
    lua.execute(f'if not E then E = {{ bot = mk({x}) }} end animDistance(E, 0, true)')
    return lua.eval('E.animFar'), lua.eval('E.bot.Mesh.bEnableUpdateRateOptimizations'), lua.eval('E.bot.Mesh.VisibilityBasedAnimTickOption')
lua.execute('E = nil')
assert run(3000, False) == (False, False, 1)      # near: full animation
lua.execute('E = nil')
assert run(9000, False) == (True, True, 2)         # far and not drawn: cheap way
lua.execute('E = nil')
assert run(9000, True) == (False, False, 1)        # far but drawn (a long range fight): full animation
assert run(9000, False, 0.1) == (False, False, 1)  # asked only twice a second: still the last answer
assert run(9000, False, 0.6) == (True, True, 2)    # looked away: cheap again
lua.execute('E = nil inCone = true now = now + 5')
assert run(9000, False) == (False, False, 1)      # far, not drawn but in your view cone: full animation
lua.execute('inCone = false')
print("far bots keep their animation while drawn; undrawn ones go cheap; asked twice a second")
print("all passed")
