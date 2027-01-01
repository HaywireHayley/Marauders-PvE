-- Airlock probe, read only. Run in a raid (any map with stations): copy to bridge/dir_eval.lua with the profiler on, read
-- bridge/dir_eval.out. Lists every RaidUseableAirLockComponent: the native timers (DoorOpenTime, DoorCloseTime, InAirLockTime),
-- what state it is in, who owns it and how far you are from it. Compare two reads a few seconds apart to see which timers move.
-- AIRLOCK_NEAR (metres, set above this file's text when it is run) keeps only the ones that close to you; unset lists all.
-- DO NOT RUN THIS IN THE GAME. It crashed the game twice (2026-12-10 06:27:34 and 06:32:41 UTC), both within a second of the file being
-- read, once at a world swap and once standing still in a station. Which read is to blame is not known. Kept for the record only.
-- (Reads only. RegisterHook from here crashed the game once, NOTES 1818, so nothing is hooked.)
local out = {}
local function add(s) out[#out + 1] = s end
local function valid(o) local ok, r = pcall(function() return o ~= nil and o:IsValid() end) return ok and r end
local function try(f) local ok, v = pcall(f) if ok then return v end return nil end
local function nm(o) return o and tostring(try(function() return o:GetFName():ToString() end)) or "nil" end
local pawn = try(function() return FindFirstOf("MainPlayerController_C").Pawn end)
local here = valid(pawn) and try(function() return pawn:K2_GetActorLocation() end) or nil
local near = tonumber(rawget(_G, "AIRLOCK_NEAR"))
local n = 0
add(("t=%.1f"):format(os.clock()))
for _, c in ipairs(FindAllOf("RaidUseableAirLockComponent") or {}) do
    if valid(c) and not nm(c):find("Default__", 1, true) then
        n = n + 1
        local owner = try(function() return c:GetOwner() end)
        local loc = try(function() return c:K2_GetComponentLocation() end)
        local d = (here and loc) and math.floor(math.sqrt((loc.X - here.X) ^ 2 + (loc.Y - here.Y) ^ 2 + (loc.Z - here.Z) ^ 2) / 100) or -1
        if near and d >= 0 and d > near then goto skip end
        local docked = try(function() return c.DockedShips:GetArrayNum() end)
        add(("%d: %s | owner %s (%s) | %d m from you | DoorOpenTime %s DoorCloseTime %s InAirLockTime %s | CurrentKeyCheck %s | bHangerInUse %s Transferrring %s PendingShipTransfer %s | DockedShips %s | SisterComp %s | DoorMeshTag %s"):format(
            n, nm(c), nm(owner), tostring(try(function() return owner:GetClass():GetFName():ToString() end)), d,
            tostring(try(function() return c.DoorOpenTime end)), tostring(try(function() return c.DoorCloseTime end)),
            tostring(try(function() return c.InAirLockTime end)), tostring(try(function() return c.CurrentKeyCheck end)),
            tostring(try(function() return c.bHangerInUse end)), tostring(try(function() return c.Transferrring end)),
            tostring(try(function() return c.PendingShipTransfer end)), tostring(docked),
            nm(try(function() return c.SisterComp end)), tostring(try(function() return c.DoorMeshTag:ToString() end))))
        ::skip::
    end
end
add(("%d airlock components"):format(n))
return table.concat(out, "\n")
