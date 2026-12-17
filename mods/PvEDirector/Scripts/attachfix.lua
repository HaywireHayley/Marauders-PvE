-- Taking a gun attachment off in a raid, offline (docs/internals/ATTACHMENTS.md, "In a raid").
-- What the game does offline when the remove button is used (Tested 2026-12-10): the gun item's attachments string loses the part
-- and the item's rounds are cut to the smaller clip, but the part never comes back as an item, the rounds above the new clip size
-- are gone, and the gun in your hands keeps the slot actor (so recoil, scope and clip size stay as they were until you swap to
-- the gun's item is taken out of its slot and put back, which builds the gun again from the string). This watches the gun in your hands every 0.4 s and, when a slot
-- of its attachments string goes from a part to 0, finishes the job:
--   1. the part goes into your inventory as an item (pockets first; dropped at your feet when they are full), unless the game
--      already put one back;
--   2. the part's actor on the gun is destroyed and its slot emptied, so the stats revert at once;
--   3. for a magazine, the rounds above the new clip size go back into your pockets.
-- Putting a part on is the other half (Tested 2026-12-10): the game takes the part item out of your inventory and writes it into
-- the gun item's string, but builds no slot actor, so the gun in your hands is unchanged until its item is unequipped and equipped
-- again (taking the gun out of its slot and putting it back did exactly that, and the new gun came with the part). So when a slot
-- of the string goes from 0 to a part and the gun in your hands has no actor in that slot, the gun item is unequipped and equipped
-- again here, and the new gun is put in your hands.
-- It only acts on a change it sees, never on a gun whose string is 0 while the actor is there (a gun built with parts of its own).
-- The slot numbers are the game's attachment slot enum (AttachmentSlot of the Blueprints, Tested): 0 muzzle, 1 lower rail,
-- 2 upper rail, 3 magazine, 4 stock, 5 special, 6 sight; the attachments string lists them in this order.
local M = {}
local X -- log, valid
local Items = require("itemdata")
local Pockets = require("pockets")

local SLOT = { [0] = "MuzzleSlot", "LowerRailSlot", "UpperRailSlot", "MagSlot", "StockSlot", "SpecialSlot", "SightSlot" }
local MAG = 3
local ATTACHMENT_TYPE = 15
local known = {} -- gun id -> { att = fields, stack = rounds, counts = { row = items carried } } as of the last look
local lastLook = 0
local EQUIP_SLOT = { Prim = 4, Sec = 5, Pistol = 6 } -- the equip call's slot for the weapon containers (Tested: STG 44 4, SVT 40 5, Mosin pistol 6)
local job -- the gun being built again: { guid, slot, step, at, part }
local JOB_STEP = 0.35 -- seconds between unequip, equip and putting the new gun in your hands

local function text(v)
    if type(v) == "userdata" then
        local ok, s = pcall(function() return v:ToString() end)
        return ok and s or nil
    end
    return v
end

-- A hook parameter's value (a string or a number), or nil.
local function param(p)
    local ok, v = pcall(function() return p:get() end)
    if not ok then return nil end
    return text(v)
end

local function fields(att)
    local t = {}
    for f in (att .. "!"):gmatch("(.-)!") do t[#t + 1] = f end
    return t
end

-- The gun's item, and how many items of each row you carry (the stash, which a raid still lists, does not count).
local function scan(inv, guid)
    local gun, counts = nil, {}
    pcall(function()
        inv.StashedItems:ForEach(function(_, e)
            local it = e:get()
            if X.valid(it) then
                if it.UniqueItemGUID:ToString() == guid then gun = it end
                if it.MotherItemGUID:ToString() ~= "Stash" then
                    local row = it.ItemData:ToString()
                    counts[row] = (counts[row] or 0) + 1
                end
            end
        end)
    end)
    return gun, counts
end

-- The gun in your hands and its id.
local function held(pc)
    local pawn = pc and X.valid(pc.Pawn) and pc.Pawn
    local gun = pawn and X.valid(pawn.CurrentWeapon) and pawn.CurrentWeapon
    if not gun then return nil end
    local ok, id = pcall(function() return gun.UUIDSIGIS:ToString() end)
    if ok and id and id ~= "" then return gun, id end
end

local function tell(pc, msg)
    if pc then pcall(function() require("hints").flash(pc, msg, 3) end) end
end

-- Puts a part into your inventory. Returns where it went ("pockets" or "ground").
local function giveBack(inv, row, pc)
    local id = tostring(math.random(10000000, 99999999)) -- (numeric ids only: the game's loadout parser splits on dashes)
    local cells = Pockets.cells(inv)
    local pocket, col, line, rot = Pockets.find(cells, row)
    if pocket then
        inv:Server_AddItem(FName(row), 1, 100, pocket, { Column = col, Row = line }, rot and true or false, id, 0, "", 100)
        return "pockets"
    end
    -- No room: it goes on the ground, the way the J key drops an item.
    inv:Server_AddItem(FName(row), 1, 100, "Equipment", { Column = 0, Row = 0 }, false, id, 0, "", 100)
    inv:Server_DropInHud(id)
    return "ground"
end

-- Empties a slot on the gun: the part's actor is destroyed and the property cleared. Returns whether the slot is empty now.
local function clearSlot(gun, name)
    local part = gun[name]
    if not X.valid(part) then return false end
    pcall(function() part:K2_DestroyActor() end)
    local ok = pcall(function() gun[name] = nil end)
    if not ok or X.valid(gun[name]) then pcall(function() gun[name] = CreateInvalidObject() end) end
    return not X.valid(gun[name])
end

-- Every weapon you carry that is this gun. Tested 2026-12-10: the game equips each raid item twice and spawns a weapon actor
-- each time, so a gun comes as two actors with one item id, both fitted. Taking a part off the one in your hands left it on the
-- other, and swapping to that one showed the part again after you had been given it back.
local function copies(pc, guid, gun)
    local list, me = { gun }, nil
    pcall(function() me = gun:GetAddress() end)
    pcall(function()
        pc.Pawn.Inventory:ForEach(function(_, w)
            local g = w:get()
            if X.valid(g) and g:GetAddress() ~= me then
                local ok, id = pcall(function() return g.UUIDSIGIS:ToString() end)
                if ok and id == guid then list[#list + 1] = g end
            end
        end)
    end)
    return list
end

local function removed(inv, pc, gun, item, guid, slot, row, rec, counts)
    local did = {}
    -- 1. the part (when the game put one back itself the count has gone up)
    local where
    if (counts[row] or 0) <= (rec.counts[row] or 0) then
        where = giveBack(inv, row, pc)
        did[#did + 1] = "part to " .. where
    end
    -- 2. the actor on the gun in your hands, and on every other copy of it
    local all, emptied = copies(pc, guid, gun), 0
    for _, g in ipairs(all) do if clearSlot(g, SLOT[slot]) then emptied = emptied + 1 end end
    if emptied > 0 then did[#did + 1] = SLOT[slot] .. " emptied" .. (#all > 1 and (" on %d of %d copies"):format(emptied, #all) or "") end
    -- 3. rounds the smaller clip can no longer hold
    if slot == MAG then
        local cap
        pcall(function() cap = gun.WeaponConfig.AmmoPerClip end)
        local extra = (cap and cap > 0) and ((rec.stack or 0) - cap) or 0
        if extra > 0 then
            for _, g in ipairs(all) do pcall(function() if g.CurrentAmmoInClip > cap then g.CurrentAmmoInClip = cap end end) end
            if item.StackAmount > cap then item.StackAmount = cap end
            pcall(function() require("loadout").giveAmmo(gun, extra) end)
            did[#did + 1] = ("%d rounds returned"):format(extra)
        end
    end
    X.log(("attachments: %s came off slot %d of %s: %s"):format(row, slot, guid, #did > 0 and table.concat(did, ", ") or "nothing to do"))
    tell(pc, where == "ground" and ("No room for the " .. row .. ", dropped it") or ("Took off " .. row))
end

-- Whether the slot holds a part's actor. A magazine slot always holds the gun's default magazine (Tested: SVT40_Default_Magazine_C).
local function built(gun, slot)
    local a = gun[SLOT[slot]]
    if not X.valid(a) then return false end
    local ok, name = pcall(function() return a:GetClass():GetFName():ToString() end)
    return not (ok and name and name:find("Default", 1, true))
end

-- The game built no actor for a part you put on: unequip and equip the gun item again, then take the new gun in your hands.
-- Equipping without unequipping spawns a second gun (Tested: the raid start's second round of equips), so the order matters.
local function rebuildStep(pc, inv)
    local now = os.clock()
    if not job or now < job.at then return end
    local item = scan(inv, job.guid)
    if not item then X.log("attachments: the gun item " .. job.guid .. " is gone; not rebuilding") job = nil return end
    if job.step == 1 then
        local ok, err = pcall(function() inv:Server_UnEquipItem(job.guid, job.slot) end)
        if not ok then X.log("attachments: unequip failed: " .. tostring(err)) job = nil return end
        job.step, job.at = 2, now + JOB_STEP
    elseif job.step == 2 then
        local ok, err = pcall(function() inv:Server_EquipItem(job.guid, job.slot) end)
        X.log(("attachments: %s fitted to %s: gun item unequipped and equipped again (equip %s, now in %s)"):format(job.part, job.guid,
            ok and "ok" or tostring(err), item.MotherItemGUID:ToString()))
        job.step, job.at = 3, now + JOB_STEP
    else
        local pawn = pc and pc.Pawn
        local cur = pawn and X.valid(pawn.CurrentWeapon) and pawn.CurrentWeapon
        local newest
        pcall(function()
            pawn.Inventory:ForEach(function(_, w)
                local g = w:get()
                if X.valid(g) and g.UUIDSIGIS:ToString() == job.guid then newest = g end
            end)
        end)
        local isIt = false
        pcall(function() isIt = cur and newest and cur:GetAddress() == newest:GetAddress() end)
        if newest and not isIt then pcall(function() pawn:ServerEquipWeapon(newest) end) end
        X.log(("attachments: new %s in your hands: %s"):format(job.guid, newest and (isIt and "already" or "equipped") or "NOT FOUND"))
        tell(pc, "Fitted " .. job.part)
        job = nil
    end
end

-- One look at the gun in your hands.
local function sync(pc)
    local inv = require("player").inventory()
    if X.valid(inv) and job then return rebuildStep(pc, inv) end
    local gun, guid = held(pc)
    if not (gun and X.valid(inv)) then return end
    local item, counts = scan(inv, guid)
    if not item then return end
    local att = fields(item.Attachments:ToString())
    local rec = known[guid]
    if rec then
        for i = 1, 7 do
            local before = rec.att[i]
            if before and before ~= "0" and before ~= "" and att[i] == "0" then
                local info = Items.get(before)
                if info and info.type == ATTACHMENT_TYPE then
                    removed(inv, pc, gun, item, guid, i - 1, before, rec, counts)
                end
            end
            -- a part put on that the game left without an actor
            local now_ = att[i]
            if (before == "0" or before == "") and now_ and now_ ~= "0" and now_ ~= "" and not job then
                local info = Items.get(now_)
                local where = EQUIP_SLOT[item.MotherItemGUID:ToString()]
                if info and info.type == ATTACHMENT_TYPE and where and not built(gun, i - 1) then
                    job = { guid = guid, slot = where, step = 1, at = os.clock() + JOB_STEP, part = now_ }
                end
            end
        end
    end
    known[guid] = { att = att, stack = item.StackAmount, counts = counts }
end

-- Every frame in a raid (main.lua); looks 2.5 times a second (`now_` forces a look).
function M.frame(pc, now_)
    local now = os.clock()
    if not now_ and now - lastLook < 0.4 then return end
    lastLook = now
    local ok, err = pcall(sync, pc)
    if not ok then X.log("attachments: " .. tostring(err)) end
end

function M.init(ctx)
    X = ctx
    -- The remove call itself is a hint to look at once (the call runs, then this).
    local path = "/Script/SIGISPlugin.SIGISInventoryComponent:Server_InMatchRemoveAttachmentFromWeapon"
    local ok, err = pcall(RegisterHook, path, function() end, function()
        local pc = require("player").controller()
        if pc then pcall(M.frame, pc, true) end
    end)
    if not ok then X.log("attachments: could not hook the removal call: " .. tostring(err)) end
end

function M._reset() known, lastLook, job = {}, 0, nil end
M._fields, M._SLOT = fields, SLOT
return M
