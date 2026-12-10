-- One map census for object scans. FindAllOf walks every object (30-100 ms on a space map), and rivals.lua's station
-- survey, minimap.lua's survey and playareas.lua's scans looked for the same classes within seconds of each other.
-- Here each class is scanned once per world and the list kept (keyed by main.lua's raid.world, the world's name and
-- address, so a new world starts empty and nothing freed with the old one is ever read).
--   all(cls)          the kept list (scanned on first use), valid() objects only
--   all(cls, maxAge)  the same, scanned again when the kept list is older than maxAge seconds (actors that stream in
--                     later: a caller that used to rescan keeps doing so, at most every maxAge s)
--   refresh(cls)      a fresh scan now, kept for the others
-- Watched classes (WATCH) are scanned once per world and then kept current by NotifyOnNewObject, so all() never scans
-- them again whatever maxAge says. Their rescans were the regular 43-50 ms hitches every 10-20 s in raids (frame log,
-- 2026-12-05, #336): ship interiors (levelprops' hum, space, minimap, rivals) and mines (defuse, missions).
-- NotifyOnNewObject only resolves classes that are loaded when it's registered, so these are native classes (their
-- Blueprint subclasses included: verified across map loads, notified = FindAllOf counts). Callers that want one
-- Blueprint class filter by name (nameOf).
local M = {}
M.FRESH = 3 -- seconds a scan is shared by the setup surveys before the next look scans again

local WATCH = {
    RaidSpaceshipInside = "/Script/RaidGame.RaidSpaceshipInside", -- FrigateInside_* and the rest
    RaidSubNodeActor = "/Script/RaidGame.RaidSubNodeActor",       -- space mines (Small_/Nuclear_NodeMine_C), turrets
    RaidRepActor = "/Script/RaidGame.RaidRepActor",               -- station mines (MineStaticActor_C)
    RaidWeapon = "/Script/RaidGame.RaidWeapon",                   -- every gun (space.lua hides the pod's: 4 scans of ~60 ms each per flight)
}

local valid -- main.lua's valid (M.init)
local raid -- main.lua's per-raid table (M.setRaid)
local kept = { world = false }
local names = setmetatable({}, { __mode = "k" }) -- object -> its class name (nameOf)

function M.init(ctx)
    valid = ctx.valid
    for cls, path in pairs(WATCH) do
        -- (appends only to the current world's list once it exists: a new world's objects are in its first scan)
        local ok, err = pcall(NotifyOnNewObject, path, function(o)
            local e = kept[cls]
            if e then e.list[#e.list + 1] = o end
        end)
        if not ok then
            WATCH[cls] = nil -- scanned as before
            if ctx.log then ctx.log("census: can't watch " .. cls .. ": " .. tostring(err)) end
        end
    end
end
function M.setRaid(r) raid = r end

local function forWorld()
    local w = raid and raid.world
    if kept.world ~= w then kept = { world = w } end
    return kept
end

local function alive(list)
    local out = {}
    for _, o in ipairs(list) do
        if valid(o) then out[#out + 1] = o end
    end
    return out
end

function M.refresh(cls)
    local list = FindAllOf(cls) or {}
    forWorld()[cls] = { at = os.clock(), list = list }
    return alive(list)
end

function M.all(cls, maxAge)
    local e = forWorld()[cls]
    if not e then return M.refresh(cls) end
    if WATCH[cls] then
        e.list = alive(e.list) -- (drops the freed ones as it goes)
        local out = {}
        for i, o in ipairs(e.list) do out[i] = o end
        return out
    end
    if maxAge and os.clock() - e.at >= maxAge then return M.refresh(cls) end
    return alive(e.list)
end

-- The class name of a valid object ("Small_NodeMine_C"), remembered per object.
function M.nameOf(o)
    local n = names[o]
    if not n then
        n = o:GetClass():GetFName():ToString()
        names[o] = n
    end
    return n
end

-- The valid objects of one class found through a watched parent: of("RaidSubNodeActor", "Small_NodeMine_C").
function M.of(parent, cls)
    local out = {}
    for _, o in ipairs(M.all(parent)) do
        if M.nameOf(o) == cls then out[#out + 1] = o end
    end
    return out
end

return M
