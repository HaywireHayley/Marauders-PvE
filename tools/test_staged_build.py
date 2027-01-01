# finishBody takes three calls for a man, four for a woman (one update each) and the civilians' station job makes one civilian a try. Stubs only, no game.
import os
import re
from lupa import LuaRuntime
here = os.path.dirname(os.path.abspath(__file__))
def read(n): return open(os.path.join(here, '..', 'mods', 'PvEDirector', 'Scripts', n), encoding='utf8').read()
rb, cv = read('rivalbodies.lua'), read('civilians.lua')
m = re.search(r'local function finishBody\(b\).*?\nend\n\nfunction R\.finishBodyLast\(b\).*?\nend\n', rb, re.S)
assert m, "finishBody / finishBodyLast are gone"
lua = LuaRuntime()
lua.execute('''
R = { WEAR = { of = function() return {} end }, wear = function() end, destroy = function() end }
calls = { head = 0, body = 0, female = 0, arm = 0 }
function valid(o) return o ~= nil end
function comps(b) return { CharacterBody0 = { SetSkeletalMesh = function() calls.body = calls.body + 1 end } } end
function gearCatalog() return { heads = { { GetFName = function() return { ToString = function() return "h" end } end } }, bodies = { {} } } end
function lib() return nil end
function pick(t) return t[1] end
function gunName() return "gun" end
function holdGun() end
Gear = { fits = function() return true end }
AI = { pickPersonality = function() return "Normal" end, power = function() return 1 end, mind = function() return {} end, tuneBody = function() end }
CFG = { GUN_WAIT = 5, TEAM_BASE = 100 }
X = { log = function() end, female = { dress = function(_, _, st) calls.female = calls.female + 1 return calls.female >= 2 end },
      arm = function() calls.arm = calls.arm + 1 return { } end }
function mkBody() return { CurrentWeapon = {}, Mesh = { SetSkeletalMesh = function() calls.head = calls.head + 1 end }, K2_GetActorLocation = function() return {} end } end
''' + m.group(0).replace('local function finishBody', 'function finishBody'))
lua.execute('b = { body = mkBody(), m = { crew = 1, hp = 100, female = true, look = {}, kit = {}, tier = {} }, startedAt = os.clock() }')
assert lua.eval('finishBody(b)') is None and lua.eval('b.stage') == 1 and lua.eval('calls.head') == 1 and lua.eval('calls.arm') == 0
assert lua.eval('finishBody(b)') is None and lua.eval('b.stage') == 2 and lua.eval('calls.female') == 0
assert lua.eval('finishBody(b)') is None and lua.eval('b.stage') == 2 and lua.eval('calls.female') == 1  # a woman's parts: not all done in one go
assert lua.eval('finishBody(b)') is None and lua.eval('b.stage') == 3 and lua.eval('calls.female') == 2
assert lua.eval('finishBody(b)') is not None and lua.eval('calls.arm') == 1
# a man: no dress step, arming on the third call
lua.execute('calls.female = 0 calls.arm = 0 b = { body = mkBody(), m = { crew = 1, hp = 100, look = {}, kit = {}, tier = {} }, startedAt = os.clock() }')
assert lua.eval('finishBody(b)') is None and lua.eval('finishBody(b)') is None and lua.eval('b.stage') == 3 and lua.eval('calls.female') == 0
assert lua.eval('finishBody(b)') is not None and lua.eval('calls.arm') == 1
# civilians: the station only queues a job; M.update works one try per 0.3 s
assert "raid.civJobs" in cv and "local function civilianStep(job, now)" in cv and "job.nextAt = now + 0.3" in cv
assert "pcall(civilianStep, job, now)" in cv
print("finishBody: head, then body, then arming, one step each; civilians: one try an update")
print("all passed")
