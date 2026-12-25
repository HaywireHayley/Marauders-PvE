-- Reads what the game itself holds for every gun attachment, and what the gun in your hands has fitted. Read only: no spawns, no
-- calls on live objects except property reads behind IsValid. Run it through the director's bridge: copy this file and
-- bridge/attachments_list.txt (python tools/attachments_table.py --list <file>) into the install's bridge folder, then copy
-- this file over bridge/dir_eval.lua. Safe at the main menu or in the lobby (it loads the attachment Blueprints, a few ms each,
-- all at once, a second or two); run it again in a raid holding a gun to get the fitted part as well.
-- Output: bridge/attachments.txt (tab separated). tools/attachments_check.py compares it with the table of
-- docs/internals/ATTACHMENTS.md.
local PROJECT = PROJECT or require("pveproject")
local OUT = PROJECT .. "bridge/attachments.txt"
local LIST = PROJECT .. "bridge/attachments_list.txt"
local ROOT = "/Game/Blueprints/Attachments/"
local FIELDS = { "VerticalRecoilAdjustment", "HorizontalRecoilAdjustmentMin", "HorizontalRecoilAdjustmentMax", "DamageAdjustment",
    "MagAmmoAmount", "SpreadModifier", "RecoilModifier", "SpreadRegenModifier", "FovModifier", "AimZoomModifier" }
local SLOTS = { "MuzzleSlot", "SightSlot", "LowerRailSlot", "UpperRailSlot", "MagSlot", "StockSlot", "SpecialSlot" }

local function valid(o)
    local ok, v = pcall(function() return o ~= nil and o:IsValid() end)
    return ok and v
end
local function read(o, k)
    local ok, v = pcall(function() return o[k] end)
    if not ok or v == nil then return "-" end
    if type(v) == "number" then return ("%.4g"):format(v) end
    if type(v) == "boolean" then return tostring(v) end
    local okn, s = pcall(function() return v:ToString() end)
    s = okn and s or tostring(v)
    if s:find("^UObject:") then return "-" end -- (a name the class does not have comes back as a stray object)
    return s
end

local rows = { "kind\tname\t" .. table.concat(FIELDS, "\t") .. "\tFireSocketOverride\tAttachmentSlot\tnote" }
local function row(kind, name, o, note)
    local cells = { kind, name }
    for _, k in ipairs(FIELDS) do cells[#cells + 1] = read(o, k) end
    cells[#cells + 1] = read(o, "FireSocketOverride")
    cells[#cells + 1] = read(o, "AttachmentSlot")
    cells[#cells + 1] = note or ""
    rows[#rows + 1] = table.concat(cells, "\t")
end
local function flush()
    local f = io.open(OUT, "w")
    if f then f:write(table.concat(rows, "\n") .. "\n") f:close() end
end

-- the native parents: what a Blueprint that does not name a value gets
for _, cls in ipairs({ "RaidWeaponAttachment", "RaidWeaponAttachment_Magazine", "RaidWeaponAttachment_Sight",
    "RaidWeaponAttachment_Muzzle", "RaidWeaponAttachment_Special" }) do
    local o = StaticFindObject("/Script/RaidGame.Default__" .. cls)
    if valid(o) then row("native", cls, o) else rows[#rows + 1] = "native\t" .. cls .. "\tnot found" end
end

-- the fitted part of the gun in your hands (a raid, on foot)
do
    local ok, err = pcall(function()
        local pc = require("cache").raidPc()
        local pawn = valid(pc) and pc.Pawn
        if not (pawn and valid(pawn) and pawn:GetClass():GetFName():ToString() == "PlayerPawn_C") then return end
        local gun = pawn.CurrentWeapon
        if not valid(gun) then return end
        local gname = gun:GetClass():GetFName():ToString()
        local cfg = gun.WeaponConfig
        rows[#rows + 1] = ("gun\t%s\tAmmoPerClip %s\tTimeBetweenShots %s\tVerticalRecoil %s\tVerticalRecoilADS %s\tBulletType %s\tCurrentAmmoInClip %s"):format(
            gname, read(cfg, "AmmoPerClip"), read(cfg, "TimeBetweenShots"), read(cfg, "VerticalRecoil"), read(cfg, "VerticalRecoilADS"),
            read(gun, "BulletType"), read(gun, "CurrentAmmoInClip"))
        local cam
        pcall(function() cam = pawn.FirstPersonCamera end)
        if not valid(cam) then pcall(function() cam = pawn.Camera end) end
        rows[#rows + 1] = ("view\tAdsFOV %s\tbIsTargeting %s\tcamera FieldOfView %s\tMyPawn set %s"):format(
            read(gun, "AdsFOV"), read(pawn, "bIsTargeting"), valid(cam) and read(cam, "FieldOfView") or "-", tostring(valid(gun.MyPawn)))
        for _, slot in ipairs(SLOTS) do
            local a = gun[slot]
            if valid(a) then row("fitted", gname .. "." .. slot .. "=" .. a:GetClass():GetFName():ToString(), a)
            else rows[#rows + 1] = "fitted\t" .. gname .. "." .. slot .. "\t(empty)" end
        end
    end)
    if not ok then rows[#rows + 1] = "fitted\terror\t" .. tostring(err) end
end
flush()

-- every attachment Blueprint (one at a time; a Blueprint that is not loaded yet is loaded first). All in one go: do this at the
-- menu or in the lobby, where a second or two of loading does no harm.
local n = 0
for line in io.lines(LIST) do
    local folder, bp = line:match("^([^/]+)/(.+)$")
    if folder then
        n = n + 1
        local base = ROOT .. (folder == "Attachments" and "" or (folder .. "/")) .. bp
        local clsPath = base .. "." .. bp .. "_C"
        local cls = StaticFindObject(clsPath)
        local note
        if not valid(cls) then
            -- (the director's own loader: LoadAsset alone leaves the class to be collected before it can be read)
            local okl, got = pcall(require("female").preload, clsPath)
            cls = okl and got or nil
            note = "loaded here"
        end
        local d
        if valid(cls) then
            local okc, cdo = pcall(function() return cls:GetCDO() end)
            if okc then d = cdo end
        end
        if valid(d) then row("bp", folder .. "/" .. bp, d, note) else rows[#rows + 1] = "bp\t" .. folder .. "/" .. bp .. "\tnot found" end
    end
end
flush()
return ("attachments: %d Blueprints read, output bridge/attachments.txt"):format(n)
