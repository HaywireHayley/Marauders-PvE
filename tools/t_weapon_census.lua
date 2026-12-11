-- Counts weapon actors around the raid loadout, to find out why every gun had two actors (2026-12-10: STG 44, SVT 40 and
-- Mosin pistol each twice in pawn.Inventory, one item per gun). Logs, to bridge/weapon_census.txt (appended):
--   * every RaidWeapon the game constructs (name, class, which phase), capped at 200 lines per launch,
--   * the loadout call (Server_AwsN_EquippedItemsReturned): how many entries it was given, and a census right before,
--     right after, and 0.5 s, 2 s, 10 s and 30 s later,
--   * calls to weapon equip and swap functions on the pawn (the "2" key included), each with a census,
--   * a census whenever you ask: create bridge/census_now (it is deleted when read; checked with each weapon event).
-- A census = every gun in the player's pawn.Inventory (name, item id, clip, held, parts) plus every RaidWeapon actor
-- whose MyPawn is the player (those missing from pawn.Inventory are listed as orphans).
-- Read only apart from the hooks. Run once per launch (a second run says so): copy to bridge/dir_eval.lua.
local PROJECT = PROJECT or require("pveproject")
if WEAPON_CENSUS_ON then return "weapon census already on" end
WEAPON_CENSUS_ON = true
local OUT = PROJECT .. "bridge/weapon_census.txt"
local T0 = os.clock()
local phase, calls, spawnLines = "before the loadout call", 0, 0

local function log(text)
    local f = io.open(OUT, "a")
    if f then f:write(("%s +%.2f  %s\n"):format(os.date("%H:%M:%S"), os.clock() - T0, text)) f:close() end
end
local function after(ms, f) if not pcall(ExecuteWithDelay, ms, f) then pcall(f) end end
local function ok(o) return o ~= nil and pcall(function() return o:IsValid() end) and o:IsValid() end

local function player()
    local okp, pc = pcall(function() return require("cache").raidPc() end)
    if okp and ok(pc) and ok(pc.Pawn) then return pc, pc.Pawn end
end

local function describe(g, heldAddr)
    local id, clip, parts = "?", "?", ""
    pcall(function() id = g.UUIDSIGIS:ToString() end)
    pcall(function() clip = tostring(g.CurrentAmmoInClip) end)
    pcall(function()
        local t = {}
        for _, s in ipairs({ "MuzzleSlot", "SightSlot", "LowerRailSlot", "UpperRailSlot", "MagSlot", "StockSlot", "SpecialSlot" }) do
            local a = g[s]
            if ok(a) then t[#t + 1] = s:gsub("Slot", "") .. "=" .. a:GetClass():GetFName():ToString() end
        end
        parts = table.concat(t, ",")
    end)
    local held = ""
    pcall(function() if heldAddr and g:GetAddress() == heldAddr then held = " HELD" end end)
    return ("%s id %s clip %s%s [%s]"):format(g:GetFName():ToString(), id, clip, held, parts)
end

local function census(tag)
    local pc, pawn = player()
    if not pawn then return log("census " .. tag .. ": no player pawn yet") end
    local held
    pcall(function() if ok(pawn.CurrentWeapon) then held = pawn.CurrentWeapon:GetAddress() end end)
    local inList, lines, n = {}, {}, 0
    pcall(function()
        pawn.Inventory:ForEach(function(i, w)
            local g = w:get()
            if ok(g) then n = n + 1 inList[g:GetAddress()] = true lines[#lines + 1] = ("   list[%d] %s"):format(i, describe(g, held)) end
        end)
    end)
    local mine, orphans, byClass = 0, {}, {}
    local pawnAddr = pawn:GetAddress()
    pcall(function()
        for _, g in ipairs(FindAllOf("RaidWeapon") or {}) do
            if ok(g) then
                local mp
                pcall(function() mp = g.MyPawn end)
                if ok(mp) and mp:GetAddress() == pawnAddr then
                    mine = mine + 1
                    local c = g:GetClass():GetFName():ToString()
                    byClass[c] = (byClass[c] or 0) + 1
                    if not inList[g:GetAddress()] then orphans[#orphans + 1] = "   orphan " .. describe(g, held) end
                end
            end
        end
    end)
    local per = {}
    for c, k in pairs(byClass) do per[#per + 1] = c .. " x" .. k end
    table.sort(per)
    log(("census %s: pawn.Inventory %d guns, %d RaidWeapon actors owned by the player (%s)\n%s%s"):format(tag, n, mine,
        table.concat(per, ", "), table.concat(lines, "\n"), #orphans > 0 and ("\n" .. table.concat(orphans, "\n")) or ""))
end

local function maybeNow()
    local f = io.open(PROJECT .. "bridge/census_now", "r")
    if f then f:close() os.remove(PROJECT .. "bridge/census_now") census("asked for") end
end

-- every weapon the game constructs
pcall(NotifyOnNewObject, "/Script/RaidGame.RaidWeapon", function(o)
    spawnLines = spawnLines + 1
    if spawnLines <= 200 then
        local okn, name = pcall(function() return o:GetClass():GetFName():ToString() .. "/" .. o:GetFName():ToString() end)
        log(("new weapon %s  (phase: %s)"):format(okn and name or "?", phase))
    end
end)

-- the loadout call
local function entries(json)
    local ids = {}
    for v in tostring(json):gmatch('"value":"([^"]*)"') do ids[#ids + 1] = v:sub(1, 48) end
    return ids
end
pcall(RegisterHook, "/Script/SIGISPlugin.SIGISPlayerController:Server_AwsN_EquippedItemsReturned", function(self, json)
    calls = calls + 1
    local s = ""
    pcall(function() s = json:get():ToString() end)
    local ids = entries(s)
    log(("LOADOUT CALL #%d: %d chars, %d entries\n   %s"):format(calls, #s, #ids, table.concat(ids, "\n   ")))
    census("before loadout call #" .. calls)
    phase = "inside loadout call #" .. calls
end, function(self, json)
    phase = "after loadout call #" .. calls
    census("right after loadout call #" .. calls)
    local n = calls
    for _, ms in ipairs({ 500, 2000, 10000, 30000 }) do
        after(ms, function() census(("%.1f s after loadout call #%d"):format(ms / 1000, n)) end)
    end
end)

-- the calls our own director makes right after the loadout (2026-12-10: every item was equipped a second time right after the
-- loadout call returned; this shows whether that second round runs inside one of these)
local marks = 0
local function marker(path, label)
    pcall(RegisterHook, path, function()
        marks = marks + 1
        if marks <= 60 then log("MARK start " .. label) end
        phase = "inside " .. label
    end, function()
        if marks <= 60 then log("MARK end " .. label) end
        phase = "after " .. label
    end)
end
marker("/Script/SIGISPlugin.SIGISPlayerController:Server_AwsN_EquippedplayerCosmeticsReturned", "cosmetics call")
marker("/Script/RaidGame.RaidCharacter:OnRep_SetHead", "OnRep_SetHead")

-- equip and swap calls on the pawn and its weapons (names not on a class are skipped)
local FUNCS = { "ServerEquipWeapon", "EquipWeapon", "AddWeapon", "GiveWeapon", "ServerSwapWeapon", "ServerNextWeapon",
    "ServerPreviousWeapon", "SwitchWeapon", "ServerSelectWeapon", "SelectWeapon", "ServerEquipWeaponSlot", "ServerChangeWeapon",
    "ChangeWeapon", "Server_EquipItem", "Server_ChangeWeapon", "Server_SwapWeapon", "OnRep_CurrentWeapon", "OnRep_MyPawn",
    "ServerSetCurrentWeapon", "SetCurrentWeapon", "ServerDropWeapon", "DropWeapon", "ServerUnequipWeapon", "UnequipWeapon",
    "Server_InMatchRemoveAttachmentFromWeapon", "Server_AddAttachmentToWeaponInMatch" }
local CLASSES = { "/Script/RaidGame.RaidCharacter", "/Script/RaidGame.RaidWeapon", "/Script/RaidGame.RaidPlayerController",
    "/Script/SIGISPlugin.SIGISInventoryComponent", "/Script/SIGISPlugin.SIGISPlayerController" }
local on = {}
local calls2 = 0
for _, cls in ipairs(CLASSES) do
    for _, fn in ipairs(FUNCS) do
        local okh = pcall(RegisterHook, cls .. ":" .. fn, function(self, ...)
            calls2 = calls2 + 1
            if calls2 > 400 then return end
            local who = "?"
            pcall(function() who = self:get():GetFName():ToString() end)
            if fn == "OnRep_MyPawn" then
                log(("call %s:%s on %s"):format(cls:match("[^.]+$"), fn, who)) -- no census: fires for every bot gun
                return
            end
            log(("call %s:%s on %s"):format(cls:match("[^.]+$"), fn, who))
            census("at " .. fn)
            maybeNow()
        end)
        if okh then on[#on + 1] = cls:match("[^.]+$") .. ":" .. fn end
    end
end
log("weapon census on: " .. #on .. " call hooks\n   " .. table.concat(on, "\n   "))
census("hooks installed")
return ("weapon census on: %d call hooks, output bridge/weapon_census.txt"):format(#on)
