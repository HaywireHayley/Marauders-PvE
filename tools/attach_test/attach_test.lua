-- Attachment modifier test (test installs only; never part of the shipped mod). Run it through the director's bridge: copy this file
-- over bridge/dir_eval.lua while bridge/profile_on exists and a raid is running (a throwaway raid: the test takes every gun you carry away).
-- It needs no F9 menu. Two layers, one after the other, in one run:
--
--   Layer 1, the sweep (nobody touches anything, about 4 minutes): every gun that has parts of its own, built bare, then with each part
--   alone, then with one of every slot together. For every build it reads, once the gun is in your hands: the slot actors that were
--   built, the magazine's MagAmmoAmount, the sight's FovModifier next to the gun's AdsFOV, the muzzle and stock sums the mod adds
--   (vertical and horizontal recoil, damage), the fire socket, the mod's own suppressed() verdict (through AI.gunshotRadius) and how
--   many actors the gun has in the pawn's list. Writes bridge/attach_test_sweep.txt.
--
--   Layer 2, the recoil climb (you shoot): for the guns whose parts change the vertical recoil, bare and with the parts that give
--   distinct values, at a wall. A banner says what to do: hold or click the left mouse button until it says the next gun is coming.
--   Aimed, 8 shots each. Writes bridge/attach_test_fire.txt. tools/attach_test/summarise.py checks both against each other and
--   the audit table.
--
-- Stand 3 to 5 m from a flat wall and look at it before layer 2 starts (the sweep ends with a banner saying so; the view is read the
-- moment layer 2 begins). Stop early by dropping a file called bridge/attach_test_stop.
local PROJECT = PROJECT or require("pveproject")
local SWEEPONLY = ATTACH_TEST_SWEEP -- ATTACH_TEST_SWEEP = { "MosinObrezPistol", ... }: the sweep for just those guns, into attach_test_sweep_extra.txt, no firing test
ATTACH_TEST_SWEEP = nil
local SWEEP = PROJECT .. "bridge/" .. (SWEEPONLY and "attach_test_sweep_extra.txt" or "attach_test_sweep.txt")
local FIRE = PROJECT .. "bridge/attach_test_fire.txt"
local STOP = PROJECT .. "bridge/attach_test_stop"
local SHOTS = 8
local SETTLE = 0.8 -- seconds a built gun is left before it is read
local BUILD_TIMEOUT = 6
local SLOTS = { "MuzzleSlot", "SightSlot", "LowerRailSlot", "UpperRailSlot", "MagSlot", "StockSlot", "SpecialSlot" }
-- the string's slot order (docs/internals/ATTACHMENTS.md): 0 muzzle, 1 lower rail, 2 upper rail, 3 magazine, 4 stock, 5 special, 6 sight
local STRING_SLOT = { muzzle = 0, mag = 3, stock = 4, sight = 6 }
local SLOT_ACTOR = { [0] = "MuzzleSlot", [3] = "MagSlot", [4] = "StockSlot", [6] = "SightSlot" }

-- gun item row, the start of the names of its own parts, kind (0 long gun, 1 pistol), and part rows with another name that may fit it
local GUNS = {
    { "SVT40Rifle", "SVT40", 0 }, { "M16Rifle", "M16", 0, { "556ExtendedMag" } }, { "BARRifle", "BAR", 0 }, { "FALRifle", "FAL", 0 },
    { "Mat49Rifle", "Mat49", 0 }, { "MP40Rifle", "MP40", 0 }, { "StenSMG", "Sten", 0 }, { "ThompsonSMG", "Thompson", 0 },
    { "M45CarlSMG", "M45", 0 }, { "PPSHSmg", "PPSH", 0 }, { "UziSmg", "Uzi", 0 }, { "Mac10Rifle", "Mac10", 0 },
    { "KlobbSMG", "Klobb", 0 }, { "GreaseGun", "GreaseGun", 0 }, { "SterlingRifle", "Sterling", 0 },
    { "M50ReisingRifle", "M50Reising", 0 }, { "JohnsonRifle", "Johnson", 0 }, { "M1ParaRifle", "M1Para", 0 },
    { "DeLisleRifle", "Delisle", 0 }, { "DaewooK1Rifle", "K1", 0, { "556ExtendedMag" } }, { "KrasaRifle", "Krasa", 0 }, { "AC14Rifle", "AC14", 0 },
    { "BrenMk2Rifle", "Bren", 0 }, { "ViperMk1", "Viper", 0 }, { "APSRifle", "APS", 0 }, { "M712SpecialSMG", "M712", 0 },
    { "M712Pistol", "M712", 1 }, { "TrenchShotgun", "Trenchgun", 0 },
    { "MosinObrezPistol", "Mosin", 1 }, { "StonerRifle", "Stoner", 0, { "556ExtendedMag" } },
}
-- every part item row there is (assets/saves/items.json, type 15, the Test* ones left out)
local PARTS = {
    "M712Stock", "UziWoodenStock", "UziMetalSock", "UziSupressor", "Mat49Stock", "StenMK2Stock01", "StenMK2Stock02", "StenMK2Supressor01",
    "MP40MetalStock", "M712Magazine", "M50Reising_magSmall", "M50Reising_magLarge", "M50Reising_Supressor", "M50Reising_Compensator",
    "M712MagSmall", "K1DefaultMag", "556ExtendedMag", "K1Compensator", "K1WireStock", "Mac10HeavyBarrel", "Mac10Suppressor",
    "ThompsonDefaultMag", "ThompsonWoodStock", "ThompsonDrumMag", "M16DefaultMag", "BARDefaultMag", "BARExtendedMag", "BARCompensator",
    "MP40Suppressor", "M16ExtendedMag", "UziDefaultMag", "UziExtendedMag", "PPSHDefaultMag", "PPSHDrumMag", "StenDefaultMag", "StenDrumMag",
    "StenWoodStock", "StenCompensator", "M712Suppressor01", "FALCompensator", "FALDefaultMag", "FALExtendedMag", "SVT40Scope", "M16Scope",
    "M1ParaDefaultMag", "M1Para30Mag", "M1ParaCompensator", "M1ParaSuppressor", "SVT40DefaultMag", "SVT4020Mag", "SVT40DrumMag",
    "SVT40Supressor", "KrasaDefaultMag", "Krasa30Mag", "KrasaCompensator", "KrasaSuppressor", "KrasaWireStock", "ViperMk1DrumMag",
    "BrenDefaultMag", "Bren30Mag", "BrenDrumMag", "BrenSight", "M16Suppressor", "ViperSuppressor", "APSStock01", "DelisleDefaultMag",
    "DelisleExtendedMag", "KlobbSuppressor", "KlobbDefaultMag", "KlobbExtendedMag", "KlobbDrumMag", "Mat49DefaultMag", "Mat49ExtendedMag",
    "Mat49Suppressor", "Mat49WoodenStock", "M45DefaultMag", "M45DrumMag", "M45Suppressor", "M45Compensator", "JohnsonDefaultMag",
    "JohnsonExtendedMag", "JohnsonCompensator", "TrenchgunDrumMag", "GreaseGunStock01", "GreaseGunSuppressor01", "SterlingDefaultMag",
    "SterlingRegularMag", "MosinDefaultMag", "MosinExtendedMag", "MosinExtendedBarrel", "AC14DefaultMag",
}

local API = {}
ATTACH_TEST_API = API

-- The slot a part row goes in (string slot number), by its name: nil for a name that says nothing.
function API.slotOf(row)
    local n = row:lower()
    if n:find("scope", 1, true) or n:find("sight", 1, true) then return STRING_SLOT.sight end
    if n:find("stock", 1, true) or n:find("sock", 1, true) then return STRING_SLOT.stock end
    if n:find("mag", 1, true) then return STRING_SLOT.mag end
    if n:find("supp", 1, true) or n:find("supr", 1, true) or n:find("compens", 1, true) or n:find("barrel", 1, true) then return STRING_SLOT.muzzle end
    return nil
end

-- The parts of a gun: name matched, each with its string slot.
function API.partsOf(prefix)
    local out, p = {}, prefix:lower()
    for _, row in ipairs(PARTS) do
        if row:lower():sub(1, #p) == p then
            local s = API.slotOf(row)
            if s then out[#out + 1] = { row = row, slot = s } end
        end
    end
    return out
end

-- The attachments field of an item string: seven slots, "0" for an empty one.
function API.attString(fit)
    local f = {}
    for i = 0, 6 do f[i + 1] = fit[i] or "0" end
    return table.concat(f, "!")
end

function API.itemString(id, row, stack, container, fit)
    local s = ("%s-%s-%d-100-0-0-0-%s"):format(id, row, stack, container)
    if fit and next(fit) then s = s .. "-" .. API.attString(fit) end
    return s
end

-- The builds of one gun: bare, each part alone, then one of every slot together (the largest magazine: the last one listed).
function API.cells(gun)
    local parts = API.partsOf(gun[2])
    for _, row in ipairs(gun[4] or {}) do
        local sl = API.slotOf(row)
        if sl then parts[#parts + 1] = { row = row, slot = sl } end
    end
    local cells = { { label = "bare", fit = {} } }
    local bySlot = {}
    for _, p in ipairs(parts) do
        cells[#cells + 1] = { label = p.row, fit = { [p.slot] = p.row }, part = p }
        bySlot[p.slot] = p.row
    end
    local n = 0
    for _ in pairs(bySlot) do n = n + 1 end
    if n >= 2 then cells[#cells + 1] = { label = "all slots", fit = bySlot } end
    return cells, #parts
end

if ATTACH_TEST_NOAUTO then return API end
if ATTACH_TEST_ON then return "attach test already running" end
ATTACH_TEST_ON = true

local T0 = os.clock()
local function valid(o)
    local ok, v = pcall(function() return o ~= nil and o:IsValid() end)
    return ok and v
end
local function put(path, text)
    local f = io.open(path, "a")
    if f then f:write(text, "\n") f:close() end
end
-- Steps run on the GAME thread: ExecuteWithDelay callbacks run on another thread, and the two crashes of this test (2026-12-10 16:32 and
-- 17:34, an access violation inside UE4SS at the first loadout call) came from calling the game from one. A hook on the player
-- controller's tick runs what is due, as the director's own frame does.
local QUEUE = package.loaded["attachtest.queue"]
if not QUEUE then
    QUEUE = { items = {} }
    package.loaded["attachtest.queue"] = QUEUE
    local okh, errh = pcall(RegisterHook, "/Game/Blueprints/Player/MainPlayerController.MainPlayerController_C:ReceiveTick", function()
        local now = os.clock()
        local items = QUEUE.items
        if #items == 0 then return end
        local due = {}
        for i = #items, 1, -1 do
            if items[i].at <= now then due[#due + 1] = table.remove(items, i) end
        end
        table.sort(due, function(a, b) return a.at < b.at end)
        for _, it in ipairs(due) do pcall(it.f) end
    end)
    if not okh then print("[PvEDirector] attach test: tick hook failed: " .. tostring(errh) .. "\n") end
end
local function after(ms, f) QUEUE.items[#QUEUE.items + 1] = { at = os.clock() + ms / 1000, f = f } end
-- A step log (bridge/attach_test_trace.txt, one cell's worth, written before each risky call): after a crash its last line is the call.
local TRACE = PROJECT .. "bridge/attach_test_trace.txt"
local function trace(text, fresh)
    local f = io.open(TRACE, fresh and "w" or "a")
    if f then f:write(("%.2f %s\n"):format(os.clock() - T0, text)) f:close() end
end
local function say(text) print("[PvEDirector] attach test: " .. text .. "\n") end
local function stopped()
    local f = io.open(STOP, "r")
    if f then f:close() return true end
    return false
end
local function player()
    local ok, pc = pcall(function() return require("cache").raidPc() end)
    if ok and valid(pc) and valid(pc.Pawn) and pc.Pawn:GetClass():GetFName():ToString() == "PlayerPawn_C" then return pc, pc.Pawn end
end
local function className(o)
    local ok, n = pcall(function() return o:GetClass():GetFName():ToString() end)
    return ok and n or "?"
end
local function num(f, d)
    local ok, v = pcall(f)
    if ok and type(v) == "number" then return v end
    return d
end

-- Big text on the screen (the widget the recoil test uses).
local BANNER, shown
local HOST = "/SIGISPlugin/Widgets/DebugInfo_Widget.DebugInfo_Widget_C"
local function banner(text)
    if text == shown then return end
    shown = text
    pcall(function()
        if text == nil then
            if BANNER and valid(BANNER.host) then BANNER.host:SetVisibility(1) end
            return
        end
        if not (BANNER and valid(BANNER.host)) then
            local cls = StaticFindObject(HOST)
            if not valid(cls) then pcall(LoadAsset, (HOST:match("^[^.]+"))) cls = StaticFindObject(HOST) end
            local pc = player()
            if not (valid(cls) and pc) then return end
            local host = StaticFindObject("/Script/UMG.Default__WidgetBlueprintLibrary"):Create(pc, cls, pc)
            if not valid(host) then return end
            local tree = host.WidgetTree
            local root = tree.RootWidget
            root:ClearChildren()
            local bg = StaticConstructObject(StaticFindObject("/Script/UMG.Border"), tree)
            bg:SetBrushColor({ R = 0.03, G = 0.03, B = 0.04, A = 0.85 })
            local s1 = root:AddChildToCanvas(bg)
            s1:SetPosition({ X = 360, Y = 90 })
            s1:SetSize({ X = 1200, Y = 90 })
            local t = StaticConstructObject(StaticFindObject("/Script/UMG.TextBlock"), tree)
            t.Font.Size = 36
            local s2 = root:AddChildToCanvas(t)
            s2:SetPosition({ X = 390, Y = 112 })
            s2:SetSize({ X = 1140, Y = 60 })
            host:AddToViewport(5020)
            BANNER = { host = host, text = t }
        end
        BANNER.text:SetText(FText(text))
        BANNER.host:SetVisibility(3)
    end)
end

-- Shots of the player's gun, with the view's pitch and yaw at each one (a hook on the server call, once per shot).
local SHOT = package.loaded["attachtest.shots"]
if not SHOT then
    SHOT = { n = 0, at = 0, rows = {} }
    package.loaded["attachtest.shots"] = SHOT
    local ok, err = pcall(RegisterHook, "/Script/RaidGame.RaidWeapon:ServerMultiSimulateWeaponFire", function(ctx)
        pcall(function()
            local owner = ctx:get().MyPawn
            if valid(owner) and owner:GetClass():GetFName():ToString() == "PlayerPawn_C" then
                SHOT.n = SHOT.n + 1
                SHOT.at = os.clock()
                local pc = player()
                if pc then
                    local r = pc:GetControlRotation()
                    SHOT.rows[#SHOT.rows + 1] = { at = SHOT.at, pitch = r.Pitch, yaw = r.Yaw }
                end
            end
        end)
    end)
    if not ok then say("shot hook failed: " .. tostring(err)) end
end

local function inventoryComponent()
    local ok, inv = pcall(function() return require("player").inventory() end)
    if ok and valid(inv) then return inv end
    return FindFirstOf("SIGISInventoryComponent")
end

-- Every gun in the player's list: { gun, ... }.
local function guns(pawn)
    local out = {}
    pcall(function()
        pawn.Inventory:ForEach(function(_, w)
            local g = w:get()
            if valid(g) then out[#out + 1] = g end
        end)
    end)
    return out
end
local function uuid(g)
    local ok, v = pcall(function() return g.UUIDSIGIS:ToString() end)
    return ok and v or nil
end

local function removeAll(pawn)
    local inv = inventoryComponent()
    local seen = {}
    for _, g in ipairs(guns(pawn)) do
        local id = uuid(g)
        if id and not seen[id] and valid(inv) then
            seen[id] = true
            pcall(function() inv:Server_RemoveItem(id) end)
        end
    end
end

-- Bottomless mags (the debug menu's toggle, switched on through its own action).
local function bottomlessOn()
    local ok, G = pcall(require, "debuggive")
    if not (ok and type(G) == "table" and G.actions) then return false end
    for _, a in ipairs(G.actions()) do
        if a.id == "bottomless" then
            local lab = type(a.label) == "function" and a.label() or a.label
            if not tostring(lab):find("ON") then a.run() end
            return true
        end
    end
    return false
end

-- True when no item sits in a weapon slot any more (the inventory's own view, which lags the actors by a moment).
local function slotsFree()
    local inv = inventoryComponent()
    if not valid(inv) then return true end
    local free = true
    pcall(function()
        inv.StashedItems:ForEach(function(_, e)
            local it = e:get()
            if valid(it) then
                local con = it.MotherItemGUID:ToString()
                if con == "Prim" or con == "Sec" or con == "Pistol" then free = false end
            end
        end)
    end)
    return free
end

-- Build one gun with parts in the player's hands: the old guns go first, then the loadout call with the attachments on the string.
-- cb(gun or nil, reason).
local function build(gun, cell, stack, cb)
    local pc, pawn = player()
    if not pc then return cb(nil, "no player on foot") end
    trace(("BUILD %s %s: remove old guns"):format(gun[1], cell.label), true)
    removeAll(pawn)
    trace("old guns removed")
    local t0 = os.clock()
    local given, unequipped, freeSince = false, false, nil
    local function poll()
        if stopped() then return cb(nil, "stopped") end
        local pc2, pawn2 = player()
        if not pc2 then return cb(nil, "player gone") end
        local list = guns(pawn2)
        if not given then
            if #list == 0 and not slotsFree() then
                if os.clock() - t0 > 6 then return cb(nil, "old gun items would not leave their slots") end
                return after(200, poll)
            elseif #list == 0 and not freeSince then
                freeSince = os.clock()
                return after(1000, poll) -- a pause once the slots are free
            elseif #list == 0 then
                given = true
                trace("loadout call (slots free, 1 s pause first)")
                local id = tostring(math.random(10000000, 99999999))
                local con = gun[3] == 1 and "Pistol" or "Prim"
                pc2:Server_AwsN_EquippedItemsReturned(('[{"value":{"equip":true,"value":"%s"}}]'):format(API.itemString(id, gun[1], stack, con, cell.fit)))
                t0 = os.clock()
                trace("loadout call returned, waiting 1.5 s before touching anything")
                return after(1500, poll)
            elseif os.clock() - t0 > 1.5 and not unequipped then
                -- a gun the removal call does not take (the mod's own pve-gun items have dashed ids): unequip it, which destroys its
                -- actor and sends the item to your pockets or bag
                unequipped = true
                trace("old guns would not go: unequipping")
                local inv = inventoryComponent()
                for _, g in ipairs(list) do
                    local id = uuid(g)
                    for _, slot in ipairs({ 4, 5, 6 }) do
                        if id and valid(inv) then pcall(function() inv:Server_UnEquipItem(id, slot) end) end
                    end
                end
            elseif os.clock() - t0 > 5 then
                return cb(nil, "old guns would not go (" .. #list .. " left)")
            end
            return after(150, poll)
        end
        trace(("poll: %d guns"):format(#list))
        local held
        pcall(function() held = pawn2.CurrentWeapon end)
        trace("poll: held read")
        if #list >= 1 and valid(held) then
            trace("gun in hands, settling")
            return after(math.floor(SETTLE * 1000), function() cb(held, nil) end)
        end
        if os.clock() - t0 > BUILD_TIMEOUT then return cb(nil, "gun never showed up in your hands") end
        after(150, poll)
    end
    poll()
end

local function nameSuppresses(name)
    name = name:lower()
    return (name:find("supp", 1, true) or name:find("supr", 1, true) or name:find("silenc", 1, true)) and true or false
end

-- One reading of the held gun.
local function read(gun, cell)
    local pc, pawn = player()
    local g = pawn and pawn.CurrentWeapon
    if not valid(g) then return nil, "no gun" end
    trace("read: list")
    local list = guns(pawn)
    local id = uuid(g)
    local copies = 0
    for _, o in ipairs(list) do if uuid(o) == id then copies = copies + 1 end end
    local r = { gun = gun[1], label = cell.label, class = className(g), n = #list, copies = copies }
    trace("read: config")
    r.clip = num(function() return g.CurrentAmmoInClip end, "?")
    r.apc = num(function() return g.WeaponConfig.AmmoPerClip end, "?")
    r.vrec = num(function() return g.WeaponConfig.VerticalRecoil end, "?")
    r.vads = num(function() return g.WeaponConfig.VerticalRecoilADS end, "?")
    r.fov = num(function() return g.AdsFOV end, "?")
    local classes, adj = {}, { v = 0, hmin = 0, hmax = 0, d = 0 }
    r.mag, r.fovmod, r.zoommod, r.sock = "-", "-", "-", "-"
    for _, slot in ipairs(SLOTS) do
        local a
        trace("read: " .. slot)
        pcall(function() a = g[slot] end)
        if valid(a) then
            classes[#classes + 1] = slot:gsub("Slot", "") .. "=" .. className(a)
            if slot == "MuzzleSlot" or slot == "StockSlot" then
                adj.v = adj.v + num(function() return a.VerticalRecoilAdjustment end, 0)
                adj.hmin = adj.hmin + num(function() return a.HorizontalRecoilAdjustmentMin end, 0)
                adj.hmax = adj.hmax + num(function() return a.HorizontalRecoilAdjustmentMax end, 0)
                adj.d = adj.d + num(function() return a.DamageAdjustment end, 0)
            end
            if slot == "MagSlot" then r.mag = num(function() return a.MagAmmoAmount end, "?") end
            if slot == "SightSlot" then
                r.fovmod = num(function() return a.FovModifier end, "?")
                r.zoommod = num(function() return a.AimZoomModifier end, "?")
            end
            if slot == "MuzzleSlot" then
                local ok, s = pcall(function() return a.FireSocketOverride:ToString() end)
                r.sock = ok and s or "-"
            end
        end
    end
    r.slots = #classes > 0 and table.concat(classes, ",") or "(none)"
    r.adj = adj
    -- the mod's own verdict: a gunshot radius of 1000 at strength 0 and a suppressed multiplier of 0.5 (so 500 = suppressed)
    r.radius = "?"
    trace("read: ai radius")
    pcall(function() r.radius = require("ai").gunshotRadius(g, 1000, 0, 0.5) end)
    r.supp = nameSuppresses(r.class) or false
    trace("read: done")
    return r
end

local function line(r)
    local a = r.adj
    return ("CELL | %s | %s | n %d | copies %d | class %s | clip %s | apc %s | vrec %s | vads %s | adsfov %s | slots %s | mag %s | fovmod %s | zoommod %s | vadj %.4f | hmin %.4f | hmax %.4f | dadj %.4f | sock %s | radius %s"):format(
        r.gun, r.label, r.n, r.copies, r.class, tostring(r.clip), tostring(r.apc), tostring(r.vrec), tostring(r.vads), tostring(r.fov), r.slots,
        tostring(r.mag), tostring(r.fovmod), tostring(r.zoommod), a.v, a.hmin, a.hmax, a.d, r.sock, tostring(r.radius))
end

local ONLY = ATTACH_TEST_ONLY -- read once at load, so a later run starts clean
ATTACH_TEST_ONLY = nil
local GIVE = ATTACH_TEST_GIVE -- ATTACH_TEST_GIVE = { gun = "BARRifle", fit = { [0] = "BARCompensator", [3] = "BARExtendedMag" }, stack = 40 }: build one gun and keep it
ATTACH_TEST_GIVE = nil
local SOUNDMODE = ATTACH_TEST_SOUND -- ATTACH_TEST_SOUND = true: only read every muzzle part's fire sound
ATTACH_TEST_SOUND = nil
local FOVMODE = ATTACH_TEST_FOV -- ATTACH_TEST_FOV = true: only the sight field of view probe
ATTACH_TEST_FOV = nil
local RESULTS = {} -- gun row -> { cell = reading } for layer 2

local layer2

-- Layer 1.
local function sweep()
    os.remove(SWEEP)
    local queue = {}
    local want = {}
    for _, row in ipairs(SWEEPONLY or {}) do want[row] = true end
    for _, gun in ipairs(GUNS) do
        local cells, nparts = API.cells(gun)
        if nparts > 0 and (not SWEEPONLY or want[gun[1]]) then
            for _, c in ipairs(cells) do queue[#queue + 1] = { gun = gun, cell = c } end
        end
    end
    put(SWEEP, ("RUN | %s | %d builds queued"):format(os.date("%Y-%m-%d %H:%M:%S"), #queue))
    local i = 0
    local function nextCell()
        i = i + 1
        if i > #queue or stopped() then
            put(SWEEP, ("END | %d of %d builds, %.0f s"):format(i - 1, #queue, os.clock() - T0))
            local pc, pawn = player()
            if pawn then removeAll(pawn) end
            if stopped() then banner("ATTACH TEST STOPPED") after(5000, function() banner(nil) end) ATTACH_TEST_ON = nil return end
            if SWEEPONLY then
                banner("ATTACH SWEEP DONE: bridge/attach_test_sweep_extra.txt")
                after(6000, function() banner(nil) ATTACH_TEST_ON = nil end)
                return
            end
            return layer2()
        end
        local q = queue[i]
        banner(("ATTACH SWEEP %d of %d: %s, %s"):format(i, #queue, q.gun[1], q.cell.label))
        build(q.gun, q.cell, 10, function(g, why)
            if not g then
                put(SWEEP, ("CELL | %s | %s | skipped: %s"):format(q.gun[1], q.cell.label, tostring(why)))
            else
                local r, err = read(q.gun, q.cell)
                if r then
                    put(SWEEP, line(r))
                    RESULTS[q.gun[1]] = RESULTS[q.gun[1]] or {}
                    RESULTS[q.gun[1]][#RESULTS[q.gun[1]] + 1] = { cell = q.cell, r = r }
                else
                    put(SWEEP, ("CELL | %s | %s | no reading: %s"):format(q.gun[1], q.cell.label, tostring(err)))
                end
            end
            after(100, nextCell)
        end)
    end
    nextCell()
end

-- Layer 2: for each gun with parts that move the vertical recoil, bare and with each distinct value (the most negative and the most
-- positive), aimed, SHOTS shots each at a wall.
function layer2()
    local plan = {}
    -- ATTACH_TEST_ONLY = { { "ThompsonSMG", "bare" }, ... } redoes just those firing builds (a gun row and a cell label)
    if ONLY then
        for _, want in ipairs(ONLY) do
            for _, g in ipairs(GUNS) do
                if g[1] == want[1] then
                    local cells = API.cells(g)
                    for _, c in ipairs(cells) do
                        if c.label == want[2] then plan[#plan + 1] = { gun = g, cell = c } end
                    end
                end
            end
        end
    end
    local order = ONLY and {} or { "SVT40Rifle", "M16Rifle", "ThompsonSMG", "StenSMG", "Mac10Rifle", "DaewooK1Rifle", "UziSmg", "KrasaRifle", "BARRifle", "FALRifle" }
    for _, row in ipairs(order) do
        local list = RESULTS[row]
        if list and #plan < 18 then
            local gun
            for _, g in ipairs(GUNS) do if g[1] == row then gun = g end end
            local seenV, picks = {}, {}
            for _, e in ipairs(list) do
                local v = e.r.adj.v
                if e.cell.part and v ~= 0 and not seenV[v] then seenV[v] = true picks[#picks + 1] = e end
            end
            table.sort(picks, function(a, b) return a.r.adj.v < b.r.adj.v end)
            if #picks > 2 then picks = { picks[1], picks[#picks] } end
            if #picks > 0 then
                plan[#plan + 1] = { gun = gun, cell = { label = "bare", fit = {} } }
                for _, e in ipairs(picks) do plan[#plan + 1] = { gun = gun, cell = e.cell } end
            end
        end
    end
    os.remove(FIRE)
    put(FIRE, ("RUN | %s | %d firing builds, %d shots each, aimed"):format(os.date("%Y-%m-%d %H:%M:%S"), #plan, SHOTS))
    if #plan == 0 then
        banner("ATTACH TEST: sweep done, nothing to fire")
        after(6000, function() banner(nil) ATTACH_TEST_ON = nil end)
        return
    end
    bottomlessOn()
    banner("SWEEP DONE. FACE A WALL, FIRING TEST STARTS IN 10 SECONDS")
    local centre
    local j = 0
    local function nextFire()
        j = j + 1
        if j > #plan or stopped() then
            put(FIRE, "END | " .. (stopped() and "stopped" or "done"))
            local pc, pawn = player()
            if pawn then removeAll(pawn) end
            banner("ATTACH TEST DONE: bridge/attach_test_sweep.txt and attach_test_fire.txt")
            after(12000, function() banner(nil) ATTACH_TEST_ON = nil end)
            return
        end
        local q = plan[j]
        build(q.gun, q.cell, 20, function(g, why)
            if not g then
                put(FIRE, ("GUN | %s | %s | skipped: %s"):format(q.gun[1], q.cell.label, tostring(why)))
                return after(100, nextFire)
            end
            local pc, pawn = player()
            if not centre and pc then
                local ok, r = pcall(function() return pc:GetControlRotation() end)
                if ok and r then centre = { Pitch = r.Pitch, Yaw = r.Yaw } end
            end
            local r = read(q.gun, q.cell)
            if r then put(FIRE, line(r):gsub("^CELL", "CFG")) end
            -- the view back on the wall, aim down sights on, then wait for the shots
            pcall(function() if centre then pc:SetControlRotation({ Pitch = centre.Pitch, Yaw = centre.Yaw, Roll = 0 }) end end)
            pcall(function() if not pawn:IsTargeting() then pawn:ServerSetTargeting(true) end end)
            local n0 = SHOT.n
            SHOT.rows = {}
            local t1, last = os.clock(), nil
            local function waitShots()
                local fired = SHOT.n - n0
                banner(("%s, %s: HOLD THE LEFT MOUSE BUTTON AT THE WALL, SHOT %d OF %d"):format(q.gun[1], q.cell.label, math.min(fired, SHOTS), SHOTS))
                if stopped() then return after(100, nextFire) end
                if fired >= SHOTS or os.clock() - t1 > 60 then
                    if fired >= SHOTS then last = last or os.clock() end
                    if fired < SHOTS then
                        put(FIRE, ("GUN | %s | %s | only %d shots in 60 s"):format(q.gun[1], q.cell.label, fired))
                        return after(100, nextFire)
                    end
                    if os.clock() - last < 0.6 then return after(50, waitShots) end -- the last kick settles
                    local p0 = SHOT.rows[1] and SHOT.rows[1].pitch or 0
                    for k, row in ipairs(SHOT.rows) do
                        if k <= SHOTS then
                            put(FIRE, ("S | %s | %s | %d | %.3f | %.3f"):format(q.gun[1], q.cell.label, k, row.pitch - p0, (row.yaw - (SHOT.rows[1].yaw or 0) + 180) % 360 - 180))
                        end
                    end
                    local final = 0
                    pcall(function() final = pc:GetControlRotation().Pitch - p0 end)
                    put(FIRE, ("GUN | %s | %s | %d shots, pitch after the last shot settled %.3f, vadj %.4f, vrec %s, vads %s"):format(
                        q.gun[1], q.cell.label, math.min(SHOT.n - n0, SHOTS), final, r and r.adj.v or 0, r and tostring(r.vrec) or "?", r and tostring(r.vads) or "?"))
                    banner(("%s, %s done"):format(q.gun[1], q.cell.label))
                    return after(400, nextFire)
                end
                after(50, waitShots)
            end
            waitShots()
        end)
    end
    after(10000, nextFire)
end


-- The sight field of view probe: for each gun with a sight, bare and with the sight, read the camera component's FieldOfView at the hip,
-- then aim (ServerSetTargeting) and sample it for 2.5 s. Plain property reads on valid objects; the camera is found the way fov.lua does.
local FOVOUT = PROJECT .. "bridge/attach_test_fov.txt"
local function findCamera(pawn)
    local c
    pcall(function() c = pawn.FirstPersonCamera end)
    if not valid(c) then pcall(function() c = pawn.Camera end) end
    if not valid(c) then
        local cls = StaticFindObject("/Script/Engine.CameraComponent")
        if valid(cls) then pcall(function() c = pawn:GetComponentByClass(cls) end) end
    end
    if valid(c) then return c end
end

local function fovProbe()
    os.remove(FOVOUT)
    local plan = {}
    local manual = FOVMODE == "manual"
    -- manual: the player aims with the right mouse button, so the game's own aim handling runs (the server call alone may not zoom the view)
    local wants = manual and { { "SVT40Rifle", "SVT40Scope" }, { "SVT40Rifle", "bare" }, { "M16Rifle", "M16Scope" }, { "BrenMk2Rifle", "BrenSight" } }
        or { { "SVT40Rifle", "SVT40Scope" }, { "M16Rifle", "M16Scope" }, { "BrenMk2Rifle", "BrenSight" } }
    for _, want in ipairs(wants) do
        for _, g in ipairs(GUNS) do
            if g[1] == want[1] then
                for _, c in ipairs((API.cells(g))) do
                    if manual then
                        if c.label == want[2] then plan[#plan + 1] = { gun = g, cell = c } end
                    elseif c.label == "bare" or c.label == want[2] then
                        plan[#plan + 1] = { gun = g, cell = c }
                    end
                end
            end
        end
    end
    put(FOVOUT, ("RUN | %s | %d builds"):format(os.date("%Y-%m-%d %H:%M:%S"), #plan))
    local i = 0
    local function nextOne()
        i = i + 1
        if i > #plan or stopped() then
            put(FOVOUT, "END")
            local pc, pawn = player()
            if pawn then removeAll(pawn) end
            banner("FOV PROBE DONE")
            after(6000, function() banner(nil) ATTACH_TEST_ON = nil end)
            return
        end
        local q = plan[i]
        banner(("FOV PROBE %d of %d: %s, %s. LEAVE THE MOUSE ALONE"):format(i, #plan, q.gun[1], q.cell.label))
        build(q.gun, q.cell, 10, function(g, why)
            if not g then
                put(FOVOUT, ("GUN | %s | %s | skipped: %s"):format(q.gun[1], q.cell.label, tostring(why)))
                return after(100, nextOne)
            end
            local pc, pawn = player()
            local r = read(q.gun, q.cell)
            local comp = pawn and findCamera(pawn)
            local function fov()
                local v
                pcall(function() v = comp.FieldOfView end)
                return tonumber(v)
            end
            local hip = comp and fov()
            if not manual then pcall(function() if not pawn:IsTargeting() then pawn:ServerSetTargeting(true) end end) end
            if manual then banner(("FOV %d of %d: %s, %s. AIM WITH THE RIGHT MOUSE, HOLD 4 SECONDS, LET GO"):format(i, #plan, q.gun[1], q.cell.label)) end
            local pcm
            pcall(function() pcm = pc.PlayerCameraManager end)
            local function pcmFov()
                local v
                if valid(pcm) then pcall(function() v = pcm:GetFOVAngle() end) end
                return tonumber(v)
            end
            local t0, lo, last, plo, plast, sawAim, aimedAt = os.clock(), nil, nil, nil, nil, false, nil
            local function sample()
                last = comp and fov()
                if last and (not lo or last < lo) then lo = last end
                plast = pcmFov()
                if plast and (not plo or plast < plo) then plo = plast end
                local aiming
                pcall(function() aiming = pawn.bIsTargeting end)
                if aiming == true then sawAim = true aimedAt = aimedAt or os.clock() end
                local limit = manual and 60 or 2.5
                local done = os.clock() - t0 >= limit or (manual and sawAim and aiming ~= true and os.clock() - aimedAt > 1)
                if not done and not stopped() then return after(100, sample) end
                put(FOVOUT, ("GUN | %s | %s | hip %s | camera component ads end %s | lowest %s | camera manager end %s | lowest %s | aimed %s | gun AdsFOV %s | sight FovModifier %s"):format(
                    q.gun[1], q.cell.label, tostring(hip), tostring(last), tostring(lo), tostring(plast), tostring(plo), tostring(sawAim), r and tostring(r.fov) or "?", r and tostring(r.fovmod) or "?"))
                if not manual then pcall(function() if pawn:IsTargeting() then pawn:ServerSetTargeting(false) end end) end
                after(manual and 2500 or 1500, nextOne)
            end
            after(500, sample)
        end)
    end
    nextOne()
end


-- The muzzle sound probe: one build per muzzle part, reads the part's AttachmentFireSound name next to its fire socket and the mod's radius.
local SOUNDOUT = PROJECT .. "bridge/attach_test_sound.txt"
local function soundProbe()
    os.remove(SOUNDOUT)
    local plan = {}
    for _, g in ipairs(GUNS) do
        for _, c in ipairs((API.cells(g))) do
            if c.part and c.part.slot == STRING_SLOT.muzzle then plan[#plan + 1] = { gun = g, cell = c } end
        end
    end
    put(SOUNDOUT, ("RUN | %s | %d builds"):format(os.date("%Y-%m-%d %H:%M:%S"), #plan))
    local i = 0
    local function nextOne()
        i = i + 1
        if i > #plan or stopped() then
            put(SOUNDOUT, "END")
            local pc, pawn = player()
            if pawn then removeAll(pawn) end
            banner("SOUND PROBE DONE")
            after(5000, function() banner(nil) ATTACH_TEST_ON = nil end)
            return
        end
        local q = plan[i]
        banner(("SOUND PROBE %d of %d: %s, %s"):format(i, #plan, q.gun[1], q.cell.label))
        build(q.gun, q.cell, 10, function(g, why)
            if not g then
                put(SOUNDOUT, ("PART | %s | %s | skipped: %s"):format(q.gun[1], q.cell.label, tostring(why)))
                return after(100, nextOne)
            end
            local r = read(q.gun, q.cell)
            local a, snd
            pcall(function() a = g.MuzzleSlot end)
            if valid(a) then
                pcall(function()
                    local o = a.AttachmentFireSound
                    if valid(o) then snd = o:GetFName():ToString() end
                end)
            end
            put(SOUNDOUT, ("PART | %s | %s | %s | sock %s | sound %s | radius %s"):format(
                q.gun[1], q.cell.label, a and valid(a) and className(a) or "-", r and r.sock or "?", tostring(snd), r and tostring(r.radius) or "?"))
            after(100, nextOne)
        end)
    end
    nextOne()
end


-- Give one gun with the chosen parts and leave it in the slot (the guns you hold are removed first).
local function giveOne()
    local gun
    for _, g in ipairs(GUNS) do if g[1] == GIVE.gun then gun = g end end
    if not gun then banner("GIVE: no such gun " .. tostring(GIVE.gun)) after(5000, function() banner(nil) ATTACH_TEST_ON = nil end) return end
    local label = GIVE.gun
    banner("GIVING " .. label .. ", LEAVE THE INVENTORY ALONE")
    build(gun, { label = "give", fit = GIVE.fit or {} }, GIVE.stack or 30, function(g, why)
        if not g then
            put(PROJECT .. "bridge/attach_test_give.txt", "skipped: " .. tostring(why))
            banner("GIVE FAILED: " .. tostring(why))
        else
            local r = read(gun, { label = "give", fit = GIVE.fit or {} })
            -- a full magazine: the magazine part's size, when the clip reads less
            local before = r and tonumber(r.clip)
            if r and tonumber(r.mag) and before and before < tonumber(r.mag) and valid(g) then
                pcall(function() g.CurrentAmmoInClip = tonumber(r.mag) end)
            end
            local after_clip = num(function() return g.CurrentAmmoInClip end, "?")
            put(PROJECT .. "bridge/attach_test_give.txt", (r and line(r) or "built, no reading") .. " | clip before " .. tostring(before) .. " after " .. tostring(after_clip))
            banner(label .. " IS IN YOUR HANDS")
        end
        after(6000, function() banner(nil) ATTACH_TEST_ON = nil end)
    end)
end

say("started")
after(500, GIVE and giveOne or SOUNDMODE and soundProbe or (FOVMODE and fovProbe or (ONLY and layer2 or sweep))) -- on the game thread, from the tick hook
return "attach test started: bridge/attach_test_sweep.txt, then attach_test_fire.txt"
