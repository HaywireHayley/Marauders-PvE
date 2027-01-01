-- Who sets a component's tick interval above 0? Copy to bridge/dir_eval.lua in a raid (profile_on present). Hooks
-- ActorComponent:SetComponentTickInterval (the Blueprint callable one) and files, to bridge/tick_hook.txt, the first 60 calls
-- that set an interval above 0: the interval, the component's class, its owner's class and the Lua stack (empty when the
-- engine or a Blueprint made the call). If the file stays empty while soldiers still flip to 0.1 (the profile's tickFixes), the
-- game sets it without going through this function (a direct native write). Nothing is changed in the game.
local PROJECT = PROJECT or require("pveproject") -- (not a global in the director's Lua state)
TH = TH or { n = 0, hooked = false }
if TH.hooked then return ("already hooked, %d filed"):format(TH.n) end
local function cls(o)
    local ok, v = pcall(function() return o:IsValid() and o:GetClass():GetFName():ToString() or "invalid" end)
    return ok and v or "?"
end
local ok, err = pcall(RegisterHook, "/Script/Engine.ActorComponent:SetComponentTickInterval", function(self, interval)
    pcall(function()
        local v = interval:get()
        if type(v) ~= "number" or v < 0.001 or TH.n >= 60 then return end
        local comp = self:get()
        local owner = "?"
        pcall(function() local o = comp:GetOwner() owner = cls(o) end)
        if not owner:find("Bot", 1, true) and not owner:find("Raider", 1, true) then return end -- ships and the player set theirs at load: not what we look for
        TH.n = TH.n + 1
        local f = io.open(PROJECT .. "bridge/tick_hook.txt", "a")
        if f then
            f:write(("%s interval %.4f component %s owner %s | lua: %s\n"):format(os.date("%H:%M:%S"), v, cls(comp), owner,
                (debug.traceback("", 2):gsub("\n", " < "))))
            f:close()
        end
    end)
end)
TH.hooked = ok
return ok and "hook on: bridge/tick_hook.txt gets calls that set an interval above 0" or ("hook failed: " .. tostring(err))
