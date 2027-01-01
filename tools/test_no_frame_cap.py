# upscale.lua's UNLIMITED_FPS: the cap and the engine's smoothing both go, come back when it's switched off, and go again
# when the game writes its cap back. Runs the Lua with stand-ins for UE4SS's functions; no game needed.
# After Zer0ardiance's scripts/test_upscale.lua.
import os
import sys

import lupa

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'scripts'))
from pvepaths import ROOT  # noqa: E402

STANDINS = """
    Features = { TAAU = 0, SHARPEN = 0, RENDER_SCALE = 0, MOTION_BLUR = 1, UNLIMITED_FPS = 1 }
    package.loaded.features = Features
    cvars, sent, now, looks = { ["t.MaxFPS"] = 144 }, 0, 0, 0
    os.clock = function() return now end
    local function valid(t) t.IsValid = function() return true end return t end
    engine = valid({ bSmoothFrameRate = true })
    local kismet = valid({
        GetConsoleVariableFloatValue = function(_, name) return cvars[name] or 0 end,
        ExecuteConsoleCommand = function(_, _, cmd)
            local name, v = cmd:match("^(%S+) (%S+)$")
            cvars[name] = tonumber(v)
            sent = sent + 1
        end,
    })
    local statics = valid({ GetPlayerController = function() return valid({}) end })
    function StaticFindObject(path) return path:find("Kismet") and kismet or statics end
    function FindFirstOf(cls) assert(cls == "GameEngine") looks = looks + 1 return engine end
    function tick() now = now + 2 U.tick({}, function() end) end
"""


def fresh(before=""):
    lua = lupa.LuaRuntime(unpack_returned_tuples=True)
    lua.execute(STANDINS + before)
    with open(os.path.join(ROOT, "mods", "PvEDirector", "Scripts", "upscale.lua"), encoding="utf-8") as f:
        lua.globals().U = lua.execute(f.read())
    return lua, lua.globals()


def cap(g):
    return g.cvars["t.MaxFPS"]


lua, g = fresh()
lua.execute("tick()")
assert cap(g) == 0 and g.engine.bSmoothFrameRate is False, "on: no cap, no smoothing"
lua.execute('cvars["t.MaxFPS"] = 144; engine.bSmoothFrameRate = true; tick()')
assert cap(g) == 0 and g.engine.bSmoothFrameRate is False, "on: lifted again after the game puts them back"
n = g.sent
lua.execute("tick()")
assert g.sent == n and g.looks == 1, "nothing to change: nothing sent, the engine looked for once"
lua.execute("Features.UNLIMITED_FPS = 0; tick()")
assert cap(g) == 144 and g.engine.bSmoothFrameRate is True, "off: the game's own again"
lua.execute('cvars["t.MaxFPS"] = 60; tick()')
assert cap(g) == 60, "off: a cap the player picks is left alone"

lua, g = fresh("Features.UNLIMITED_FPS = 0")
lua.execute("tick()")
assert g.sent == 0 and g.looks == 0, "off from the start: nothing sent, nothing looked for"

lua, g = fresh("engine.bSmoothFrameRate = false")
lua.execute("tick(); Features.UNLIMITED_FPS = 0; tick()")
assert g.engine.bSmoothFrameRate is False, "smoothing the player had off stays off"

lua, g = fresh("FindFirstOf = function() looks = looks + 1 return nil end")
lua.execute("tick(); tick()")
assert cap(g) == 0 and g.looks == 1, "no engine found: the cap still goes, and it isn't looked for again"
print("no frame cap: ok")
