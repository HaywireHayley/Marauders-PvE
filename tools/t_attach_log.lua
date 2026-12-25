-- Logs what happens when you fit or take off a gun attachment, and what happens to the part. Hooks the inventory calls
-- (add, remove, move, drop, equip and unequip attachment, and the in match attach and remove calls), writes every call with its
-- arguments, the gun's seven slots and the changes in your inventory before the call, right after it and again 1.5 s and 6 s
-- later (a part that "disappears" shows up as an item removed in one of those, with the call that did it just above).
-- Output: bridge/attach_log.txt (appended). Read only apart from the hooks: nothing is changed in the game.
-- Run: copy to bridge/dir_eval.lua (profiler on). Once per game launch; a second run says so and does nothing.
local PROJECT = PROJECT or require("pveproject")
if ATTACH_LOG_ON then return "attach log already on" end
ATTACH_LOG_ON = true
local OUT = PROJECT .. "bridge/attach_log.txt"
local T0 = os.clock()

local function log(text)
    local f = io.open(OUT, "a")
    if f then f:write(("%s +%.2f  %s\n"):format(os.date("%H:%M:%S"), os.clock() - T0, text)) f:close() end
end

local function show(v)
    if v == nil then return "nil" end
    if type(v) ~= "userdata" then return tostring(v) end
    local ok, g = pcall(function() return v:get() end)
    if ok and g ~= nil then
        v = g
        if type(v) ~= "userdata" then return tostring(v) end
    end
    local okv, name = pcall(function() if v:IsValid() then return v:GetClass():GetFName():ToString() .. "/" .. v:GetFName():ToString() end end)
    if okv and name then return "<" .. name .. ">" end
    local oks, s = pcall(function() return v:ToString() end)
    if oks and type(s) == "string" and not s:find("^UObject:") then return s end
    local okc, cr = pcall(function() return "{col " .. tostring(v.Column) .. ", row " .. tostring(v.Row) .. "}" end)
    if okc and cr and not cr:find("nil, row nil") then return cr end
    return "<?>"
end

local function inventory()
    local ok, inv = pcall(function() return require("player").inventory() end)
    if ok and inv and inv:IsValid() then return inv end
end

-- guid -> description of every item
local function snapshot()
    local inv, map, n = inventory(), {}, 0
    if not inv then return map, 0 end
    pcall(function()
        inv.StashedItems:ForEach(function(_, e)
            local it = e:get()
            if it and it:IsValid() then
                n = n + 1
                local att = ""
                pcall(function()
                    local a = it.Attachments:ToString()
                    if a:find("[^0!]") then att = " [" .. a .. "]" end -- (a gun's fitted parts, by slot number)
                end)
                map[it.UniqueItemGUID:ToString()] = ("%s in %s at %s,%s x%s%s"):format(it.ItemData:ToString(), it.MotherItemGUID:ToString(),
                    tostring(it.ItemInSlot.Column), tostring(it.ItemInSlot.Row), tostring(it.StackAmount), att)
            end
        end)
    end)
    return map, n
end

local function diff(a, b, tag)
    local lines = {}
    for g, d in pairs(b) do
        if not a[g] then lines[#lines + 1] = "   + " .. d .. "  (" .. g .. ")"
        elseif a[g] ~= d then lines[#lines + 1] = "   ~ " .. a[g] .. "  ->  " .. d .. "  (" .. g .. ")" end
    end
    for g, d in pairs(a) do
        if not b[g] then lines[#lines + 1] = "   - " .. d .. "  (" .. g .. ")" end
    end
    table.sort(lines)
    if #lines == 0 then log(tag .. ": inventory unchanged") else log(tag .. ": inventory changes\n" .. table.concat(lines, "\n")) end
end

local SLOTS = { "MuzzleSlot", "SightSlot", "LowerRailSlot", "UpperRailSlot", "MagSlot", "StockSlot", "SpecialSlot" }
local function slots()
    local out = {}
    pcall(function()
        local pc = require("cache").raidPc()
        local pawn = pc and pc:IsValid() and pc.Pawn
        local gun = pawn and pawn:IsValid() and pawn.CurrentWeapon
        if not (gun and gun:IsValid()) then out[1] = "no gun in hand" return end
        out[1] = gun:GetClass():GetFName():ToString() .. " clip " .. tostring(gun.CurrentAmmoInClip)
        for _, s in ipairs(SLOTS) do
            local a = gun[s]
            out[#out + 1] = s:gsub("Slot", "") .. "=" .. ((a and a:IsValid()) and a:GetClass():GetFName():ToString() or "empty")
        end
    end)
    return table.concat(out, ", ")
end

local ATTACH = { Server_AddAttachmentToWeaponInMatch = true, Server_InMatchRemoveAttachmentFromWeapon = true, Server_EquipAttachment = true,
    Server_UnEquipAttachment = true, Client_EquipAttachment = true, Client_UnequipAttachment = true, ServerEquipAttachment = true,
    ServerUnequipAttachment = true, EquipAttachmentItem = true, UnEquipAttachmentItem = true, RemoveWeaponAttachment = true,
    AddAttachment = true, OnWeaponAttachmentChanged = true, RemoveAllWeaponAttachments = true }
local FUNCS = { "Server_AddAttachmentToWeaponInMatch", "Server_InMatchRemoveAttachmentFromWeapon", "Server_EquipAttachment",
    "Server_UnEquipAttachment", "Client_EquipAttachment", "Client_UnequipAttachment", "ServerEquipAttachment", "ServerUnequipAttachment",
    "EquipAttachmentItem", "UnEquipAttachmentItem", "RemoveWeaponAttachment", "AddAttachment", "OnWeaponAttachmentChanged",
    "RemoveAllWeaponAttachments",
    "Server_AddItem", "Server_RemoveItem", "Server_MoveItem", "Server_DropItem", "Server_DestoryEquippedItem", "Server_SwapItem",
    "Server_CtrlClickItem", "Server_EquipItem", "Server_UnEquipItem", "Server_ChangeItemAmount", "Server_DropInHud",
    "Client_AddItem", "Client_RemoveItem", "Client_MoveItem", "Client_SwapItem", "Client_EquipItemToSlot", "Client_UnequipItem",
    "Client_DroppedItem", "Client_PickedUpItem", "Client_ChangeItemAmount", "Client_RemoveEquippedItems", "Client_ValidateEquippedInventory",
    "Server_ValidateEquippedInventory", "ServerEquipItemToSlot", "ServerUnequipItem", "ServerMoveItemInInventory" }
local CLASSES = { "/Script/SIGISPlugin.SIGISInventoryComponent", "/Script/SIGISPlugin.SIGISEquipmentComponent", "/Script/RaidGame.RaidWeapon",
    "/Script/RaidGame.RaidPlayerController", "/Script/RaidGame.RaidCharacter", "/Script/SIGISPlugin.SIGISPlayerController" }

local pending = {}
local function after(ms, f) if not pcall(ExecuteWithDelay, ms, f) then pcall(f) end end

local function onCall(name, cls)
    return function(self, ...)
        local args = {}
        for i = 1, select("#", ...) do args[#args + 1] = show((select(i, ...))) end
        local before = snapshot()
        pending[name] = before
        log(("CALL %s (%s)\n   args: %s\n   gun: %s"):format(name, cls:match("[^.]+$"), table.concat(args, ", "), slots()))
        if ATTACH[name] then
            -- a part that vanishes later: look again after the game has had time to move it
            after(1500, function() local b = snapshot() diff(before, b, name .. " +1.5s") log("   gun: " .. slots()) end)
            after(6000, function() local b = snapshot() diff(before, b, name .. " +6s") log("   gun: " .. slots()) end)
        end
    end, function(self, ...)
        local before = pending[name]
        if before then
            local b = snapshot()
            diff(before, b, name .. " done")
            if ATTACH[name] then log("   gun after: " .. slots()) end
        end
    end
end

local on, failed = {}, 0
for _, cls in ipairs(CLASSES) do
    for _, fn in ipairs(FUNCS) do
        local pre, post = onCall(fn, cls)
        local ok, err = pcall(RegisterHook, cls .. ":" .. fn, pre, post)
        if ok then on[#on + 1] = cls:match("[^.]+$") .. ":" .. fn else failed = failed + 1 end
    end
end
log("attach log on: " .. #on .. " hooks (" .. failed .. " names not on those classes)\n   " .. table.concat(on, "\n   "))
log("inventory now: " .. select(2, snapshot()) .. " items; gun: " .. slots())
return ("attach log on: %d hooks, output bridge/attach_log.txt"):format(#on)
