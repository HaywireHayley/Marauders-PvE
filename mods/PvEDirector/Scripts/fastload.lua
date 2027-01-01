-- Faster raid loads (#664 follow up): the engine's time budgets for finishing a level are small, because they are
-- meant to keep a game running smoothly while it streams. Behind the raid's black loading screen nobody sees a frame,
-- so for that stretch the budgets are raised and the game's own values put back when the screen lifts.
--   s.AsyncLoadingTimeLimit                     ms a frame the game thread spends finishing loaded packages (PostLoad)
--   s.LevelStreamingActorsUpdateTimeLimit       ms a frame spent adding a streamed level's actors to the world
--   s.PriorityLevelStreamingActorsUpdateExtraTime  extra ms for a level the game is waiting on
--   s.LevelStreamingComponentsRegistrationGranularity  components registered between two looks at the clock
--   s.LevelStreamingAddPrimitiveGranularity     primitives added to the scene between two looks at the clock
-- Measured: none yet (UE 4.26 source names; "aboard after Ns (ready at Xs...)" in the log is the number to compare, with
-- FAST_LOAD 1 and 0). Each value is read first, and a variable this build doesn't have (it reads 0) is left alone.
-- Applied when the raid is launched (launch.lua: the map read itself is the long part), kept until the loading screen
-- lifts (main.lua's update calls tick every half second, in the menu too, so a raid that ended any other way gets its
-- values back in the lobby).
local M = {}
local Features = require("features")

local RAISED = {
    { "s.AsyncLoadingTimeLimit", 50 },
    { "s.LevelStreamingActorsUpdateTimeLimit", 50 },
    { "s.PriorityLevelStreamingActorsUpdateExtraTime", 50 },
    { "s.LevelStreamingComponentsRegistrationGranularity", 100 },
    { "s.LevelStreamingAddPrimitiveGranularity", 100 },
}
M.RAISED = RAISED

local log = function() end
function M.init(ctx) log = ctx.log or log end

local orig, appliedAt = nil, nil -- cvar -> the game's value; when we raised them
local said = {}                  -- cvars this build doesn't have, logged once

local function console(pc)
    local k = StaticFindObject("/Script/Engine.Default__KismetSystemLibrary")
    if not (k and k:IsValid() and pc and pc:IsValid()) then return nil end
    return k
end

function M.active() return orig ~= nil end

-- Raise the budgets (once). pc: any valid player controller.
function M.apply(pc)
    if orig or (tonumber(Features.FAST_LOAD) or 0) < 1 then return false end
    local k = console(pc)
    if not k then return false end
    orig = {}
    local raised = {}
    for _, e in ipairs(RAISED) do
        local name, want = e[1], e[2]
        local ok, cur = pcall(function() return k:GetConsoleVariableFloatValue(name) end)
        if ok and type(cur) == "number" and cur > 0 and cur < want then
            orig[#orig + 1] = { name, cur }
            k:ExecuteConsoleCommand(pc, ("%s %s"):format(name, tostring(want)), pc)
            raised[#raised + 1] = ("%s %s>%s"):format(name:gsub("^s%.", ""), tostring(cur), tostring(want))
        elseif not said[name] then
            said[name] = true
            log(("fast load: %s reads %s here: left alone"):format(name, tostring(ok and cur or "nothing")))
        end
    end
    appliedAt = os.clock()
    log(("fast load: loading budgets raised (%s)"):format(#raised > 0 and table.concat(raised, ", ") or "none found"))
    return true
end

-- Put the game's own values back (once).
function M.restore(pc)
    if not orig then return false end
    local k = console(pc)
    if not k then return false end -- (no controller to run the command: tried again on the next call)
    for _, e in ipairs(orig) do k:ExecuteConsoleCommand(pc, ("%s %s"):format(e[1], tostring(e[2])), pc) end
    log(("fast load: the game's own budgets back after %.0f s"):format(os.clock() - (appliedAt or os.clock())))
    orig, appliedAt = nil, nil
    return true
end

-- Every update (0.5 s): keeps the raised values only while a space raid's loading screen is up. Switching FAST_LOAD
-- off in F10 mid load puts them back too.
function M.tick(pc, loading)
    if not orig then
        if loading then M.apply(pc) end -- (a raid that wasn't launched from this menu: co-op join)
    elseif not loading or (tonumber(Features.FAST_LOAD) or 0) < 1 then
        M.restore(pc)
    end
end

return M
