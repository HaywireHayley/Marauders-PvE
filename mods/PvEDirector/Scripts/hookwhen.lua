-- RegisterHook on Blueprint functions whose classes load later. Two ways, by F10 > Features > "Quit crash fix":
--   SAFE_QUIT 1: no thread polls. A Blueprint's class is loaded once something of it is made, so the game thread looks
--     again whenever a widget or a player controller is, and stops once every hook is in.
--   SAFE_QUIT 0 (the default until the other is tested on Windows): LoopAsync looks once a second. Quit before the first
--     raid and that thread can still be in StaticFindObject while the engine destroys its objects: the game crashes inside
--     UE4SS (UObjectBase::InternalIndex of a freed object).
-- Found and written by Zer0ardiance for their fork. Same file in PvEDirector and PvEBridge (each has its own Scripts folder).
-- Call from a mod script as it loads: NotifyOnNewObject is not allowed on the game thread.
local MADE = { "/Script/UMG.UserWidget", "/Script/Engine.PlayerController" }

-- Read from the file, not features.lua: the hooks go in before tuning.lua has loaded the player's settings.
local function safeQuit()
    local f = io.open(require("pveproject") .. "config/ai_tuning.txt", "r")
    if not f then return false end
    local text = f:read("a")
    f:close()
    return ("\n" .. text):match("\nFeatures:SAFE_QUIT%s*=%s*(%d+)") == "1"
end

return function(functions, callback)
    local hooked, left = {}, #functions
    local function look()
        if left == 0 then return true end
        for _, fn in ipairs(functions) do
            if not hooked[fn] and StaticFindObject(fn):IsValid() and pcall(RegisterHook, fn, callback) then
                hooked[fn], left = true, left - 1
                print("[hookwhen] hooked " .. fn .. "\n")
            end
        end
        return left == 0 -- true ends LoopAsync's loop
    end
    if not safeQuit() then LoopAsync(1000, look) return end
    print("[hookwhen] quit crash fix on: no polling thread\n")
    look()
    for _, class in ipairs(MADE) do NotifyOnNewObject(class, function() look() end) end
end
