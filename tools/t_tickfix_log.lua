-- Files every time the tick fix finds a soldier or civilian back at a 0.1 s tick interval: when, which body, how far from
-- your camera, whether it is in the view cone, whether the game says it was drawn lately, the two intervals found, and the
-- seconds since this body was last fixed (a steady number means something puts it back on a timer). First 400 go to
-- bridge/tickfix.txt. Run through bridge/dir_eval.lua (profile_on present); run again to switch off. Reads only objects the
-- fix has just read, each checked with IsValid first.
local PROJECT = PROJECT or require("pveproject") -- (not a global in the director's Lua state)
local Bots = require("bots")
if Bots.onTickFix then Bots.onTickFix = nil return "tickfix log off" end
local n, t0 = 0, os.clock()
Bots.onTickFix = function(e, a, c, at, now)
    if n >= 400 then return end
    n = n + 1
    local v, d, view = Bots.view, -1, "?"
    if v and at then
        local dx, dy, dz = at.X - v.x, at.Y - v.y, at.Z - v.z
        d = math.sqrt(dx * dx + dy * dy + dz * dz) / 100
        view = Bots.inView(at) and "in" or "out"
    end
    local name, seen = "?", "?"
    pcall(function()
        if e.bot:IsValid() then
            name = e.bot:GetFName():ToString()
            seen = tostring(e.bot:WasRecentlyRendered(0.6))
        end
    end)
    local since = e.lastFix and ("%.1f"):format(now - e.lastFix) or "first"
    e.lastFix = now
    local f = io.open(PROJECT .. "bridge/tickfix.txt", "a")
    if f then
        f:write(("%s +%.1fs %s %.0f m %s rendered %s move %.2f mesh %.2f since last fix %s\n"):format(
            os.date("%H:%M:%S"), now - t0, name, d, view, seen, a or -1, c or -1, since))
        f:close()
    end
end
return "tickfix log on: bridge/tickfix.txt"
