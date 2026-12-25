-- Finds where a long step in the director's Lua goes. Copy to bridge/dir_eval.lua with the game running in a raid and the
-- profiler on (bridge/profile_on). A VM instruction count hook looks at the clock every 200 instructions; when more than
-- 25 ms passed since the last look, the Lua stack at that moment is filed (so a slow native call, a FindAllOf or a
-- K2_ call, shows as the line right after it). Nothing is written to the game. Every 10 s the top of the table goes to
-- bridge/hitch_trace.txt. Run it again to switch it off.
-- Gaps that start between ticks (the engine's own time) show a stack of only the tick entry: those are not Lua.
local PROJECT = PROJECT or require("pveproject") -- (not a global in the director's Lua state)
H = H or {}
if H.on then
    debug.sethook()
    _G.PVE_TICKHOOK = nil
    for _, w in pairs(H.wrapped or {}) do w.M[w.name] = w.orig end
    H.wrapped = {}
    H.on = false
    return "hitch trace off"
end
H.on, H.last, H.at, H.rows = true, os.clock(), os.clock(), {}
local THRESHOLD = 0.025
local function here(level)
    local info = debug.getinfo(level, "Sl")
    return info and (((info.short_src or "?"):match("([^/\\]+)$") or "?") .. ":" .. tostring(info.currentline)) or "?"
end
local function where()
    local out = {}
    for level = 4, 9 do
        local info = debug.getinfo(level, "Sl")
        if not info then break end
        local src = (info.short_src or "?"):match("([^/\\]+)$") or "?"
        out[#out + 1] = src .. ":" .. tostring(info.currentline)
    end
    return table.concat(out, " < ")
end
local function flush()
    local list = {}
    for k, v in pairs(H.rows) do list[#list + 1] = { k, v } end
    table.sort(list, function(a, b) return a[2].ms > b[2].ms end)
    local f = io.open(PROJECT .. "bridge/hitch_trace.txt", "w")
    if not f then return end
    f:write(os.date("%H:%M:%S"), "  long steps (over 25 ms), by where the Lua stack was when it ended\n")
    for i = 1, math.min(25, #list) do
        local r = list[i][2]
        f:write(("%6.0f ms in %3d  max %4.0f  heap freed %6.0f KB  %s\n"):format(r.ms, r.n, r.max, r.freed or 0, list[i][1]))
    end
    f:close()
end
local function hook()
    local now = os.clock()
    local d = now - H.last
    H.last = now
    local kb = collectgarbage("count")
    local freed = (H.kb or kb) - kb -- KB the collector gave back since the last look: a big number in a long step means a collection ran in it
    H.kb = kb
    local before = H.where
    H.where = here(3)
    if d >= THRESHOLD then
        local ok, key = pcall(where)
        key = "from " .. tostring(before) .. " to " .. (ok and key or "?")
        local r = H.rows[key]
        if not r then r = { n = 0, ms = 0, max = 0 } H.rows[key] = r end
        r.n, r.ms, r.freed = r.n + 1, r.ms + d * 1000, (r.freed or 0) + freed
        if d * 1000 > r.max then r.max = d * 1000 end
    end
    if now - H.at >= 10 then H.at = now pcall(flush) end
end
_G.PVE_TICKHOOK = hook -- main.lua sets it again each tick (a build with that line)
-- Without that line (a game already running): the director's own entry points set the hook again on each call, so the part
-- of a tick that runs in them is covered whichever coroutine it runs on. They are put back when this is run again to switch off.
H.wrapped = {}
for _, spec in ipairs({ { "rivals", "update" }, { "rivals", "frame" }, { "bots", "updateBots" }, { "civilians", "update" } }) do
    local ok, M = pcall(require, spec[1])
    if ok and type(M) == "table" and type(M[spec[2]]) == "function" then
        local orig = M[spec[2]]
        H.wrapped[spec[1] .. "." .. spec[2]] = { M = M, name = spec[2], orig = orig }
        M[spec[2]] = function(...)
            if H.on then debug.sethook(hook, "", 200) end
            return orig(...)
        end
    end
end
debug.sethook(hook, "", 200)
return "hitch trace on: bridge/hitch_trace.txt every 10 s"
