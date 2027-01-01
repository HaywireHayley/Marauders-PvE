# hookwhen.lua: hooks go in once their class is loaded, each once, a failed RegisterHook is tried again, and nothing is
# looked up once they are all in; with SAFE_QUIT off it polls with LoopAsync as it always did. Runs the Lua with stand-ins
# for UE4SS's functions; no game needed.
import os
import sys
import tempfile

import lupa

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'scripts'))
from pvepaths import ROOT  # noqa: E402

STANDINS = """
    loaded, hooks, made, looks, refuse, loops = {}, {}, {}, 0, false, {}
    print = function() end
    function StaticFindObject(p) looks = looks + 1 return { IsValid = function() return loaded[p] == true end } end
    function RegisterHook(p, f) if refuse then error("not yet") end hooks[p] = (hooks[p] or 0) + 1 end
    function NotifyOnNewObject(c, f) made[#made + 1] = f end
    function LoopAsync(ms, f) loops[#loops + 1] = f end
    -- one second of the polling thread, or one widget made
    function step()
        for _, f in ipairs(made) do f() end
        for i = #loops, 1, -1 do if loops[i]() then table.remove(loops, i) end end
    end
"""


def run(mod, settings, safe):
    with tempfile.TemporaryDirectory() as root:
        os.mkdir(os.path.join(root, "config"))
        if settings is not None:
            with open(os.path.join(root, "config", "ai_tuning.txt"), "w", encoding="utf-8") as f:
                f.write(settings)
        lua = lupa.LuaRuntime(unpack_returned_tuples=True)
        lua.execute(STANDINS)
        g = lua.globals()
        g.package.loaded.pveproject = root.replace("\\", "/") + "/"
        with open(os.path.join(ROOT, "mods", mod, "Scripts", "hookwhen.lua"), encoding="utf-8") as f:
            g.hookwhen = lua.execute(f.read())
        lua.execute('loaded.menu = true; hookwhen({ "menu", "raid" }, function() end)')
        assert (len(g.loops), len(g.made)) == ((0, 2) if safe else (1, 0)), "one way or the other, never both"
        lua.execute("step()")
        assert g.hooks.menu == 1 and g.hooks.raid is None, "the loaded one is in, the other waits"
        lua.execute("loaded.raid = true; refuse = true; step()")
        assert g.hooks.raid is None, "RegisterHook failed"
        lua.execute("refuse = false; step()")
        assert g.hooks.raid == 1, "and is tried again"
        before = g.looks
        lua.execute("step()")
        assert g.looks == before and g.hooks.menu == 1 and g.hooks.raid == 1, "all in: no more lookups"
        assert len(g.loops) == 0, "the polling thread has ended"


for name in ("PvEDirector", "PvEBridge"):
    run(name, None, False)
    run(name, "Features:SAFE_QUIT=0\n", False)
    run(name, "Crews:BARON=1\nFeatures:SAFE_QUIT=1\n", True)
print("hookwhen: ok")
