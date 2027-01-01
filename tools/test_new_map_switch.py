# minimap.lua steps aside only while the new map (native/pvemap, #741) is switched on AND running. Stubs only, no game.
import os
import tempfile

from lupa import LuaRuntime

SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mods', 'PvEDirector', 'Scripts')

with tempfile.TemporaryDirectory() as tmp:
    root = tmp.replace('\\', '/') + '/'
    for d in ('bridge', 'config'):
        os.mkdir(root + d)
    up = root + 'bridge/new_map_on'
    lua = LuaRuntime(unpack_returned_tuples=True)
    lua.execute("package.path = ... .. '/?.lua;' .. package.path", SCRIPTS)
    lua.execute('''
        package.loaded["pveproject"] = ...
        NOW, LOGS = 0, {}
        os.clock = function() return NOW end
        FName = function(n) return n end
        FindAllOf = function() return {} end
        RegisterHook = function() end
        M = require("minimap")
        M.init({ log = function(m) LOGS[#LOGS + 1] = m end, valid = function() return false end, lib = function() end, raid = function() return {} end })
        function at(t, switch) NOW = t require("features").NEW_MAP = switch return M.replaced() end
    ''', root)
    hidden = lambda: open(root + 'config/minimap.txt').read().startswith('hidden')  # noqa: E731

    assert lua.eval('at(10, 0)') is False, "switched off"
    open(up, 'w').close()
    assert lua.eval('at(20, 0)') is False, "switched off: a file left behind changes nothing"
    assert lua.eval('at(30, 1)') is True, "switched on and running"
    lua.execute('M.toggle() M.expand() M.next()')
    assert not os.path.exists(root + 'config/minimap.txt'), "its keys do nothing meanwhile"
    os.remove(up)
    assert lua.eval('at(31, 1)') is True, "looked at every 2 s"
    assert lua.eval('at(33, 1)') is False, "the new map failed or never started: this one is back"
    before = os.path.exists(root + 'config/minimap.txt') and hidden()
    lua.execute('M.toggle()')
    assert hidden() != before, "and so are its keys"
    assert lua.eval('#LOGS') == 2, list(lua.eval('LOGS').values())
print("new map switch: ok")
