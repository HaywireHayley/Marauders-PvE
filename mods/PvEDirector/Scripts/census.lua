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
-- Kept across worlds (2026-12-10): a watched class's objects are collected by the hook from the first moment the mod runs, in
-- every world, so a new world (an airlock, a raid) has nothing to scan: the list is already there. The first use of each class
-- is checked against one FindAllOf (same objects or not: a mismatch is logged and that class goes back to one scan per world),
-- and that is the only scan the class ever costs in a session. At every airlock swap about ten scans of 50 ms each ran, as the
-- world changed and every class was looked for again (profile 2026-12-10, 00:13 and 00:26).
-- Native census (#664, native/pvefast.dll, Rust): pve_count(class name index) walks GUObjectArray directly (no wrappers)
-- and returns how many live instances of the class there are (subclasses included) and a fingerprint of that set. A
-- scan is skipped when the class has no instances, or when its set hasn't changed since the kept list was made. The
-- first non-empty scan of each class (once a session) is checked against FindAllOf; a mismatch turns the native path off for
-- that class (logged), so a wrong offset costs a scan, never a missed object.
local M = {}
M.FRESH = 3
M.NATIVE = true -- false: FindAllOf every time, as before -- seconds a scan is shared by the setup surveys before the next look scans again

local RG, SP, EN, NV = "/Script/RaidGame.", "/Script/SIGISPlugin.", "/Script/Engine.", "/Script/NavigationSystem."
local function mods(cls, ...) local out = {} for _, m in ipairs({ ... }) do out[#out + 1] = m .. cls end return out end
local WATCH = {
    RaidSpaceshipInside = RG .. "RaidSpaceshipInside", -- FrigateInside_* and the rest
    RaidSubNodeActor = RG .. "RaidSubNodeActor",       -- space mines (Small_/Nuclear_NodeMine_C), turrets
    RaidRepActor = RG .. "RaidRepActor",               -- station mines (MineStaticActor_C)
    RaidWeapon = RG .. "RaidWeapon",                   -- every gun (space.lua hides the pod's: 4 scans of ~60 ms each per flight)
    -- locked doors (blowtorch.lua, the minimap's door marks): a 52-63 ms scan every 30 s was the minimap's biggest hitch. The
    -- class's module isn't confirmed, so each path is tried in turn and a miss is logged (the old scan then stays)
    RaidLockedDoor = mods("RaidLockedDoor", RG, SP),
    -- The scans at every airlock swap (a new world: each class was looked for again, ~50 ms each; profile 2026-12-10). Modules
    -- are guesses from the names, tried in turn; one that doesn't resolve is logged and scanned as before.
    RaidAINodeStart = mods("RaidAINodeStart", RG, SP),
    RaidUseableAirLockComponent = mods("RaidUseableAirLockComponent", RG, SP),
    RaidFrigateStationDock = mods("RaidFrigateStationDock", RG, SP),
    SIGISContractActor = mods("SIGISContractActor", SP, RG),
    SIGISLootSingleSpawner = mods("SIGISLootSingleSpawner", SP, RG),
    LevelStreamingVolume = EN .. "LevelStreamingVolume",
    NavMeshBoundsVolume = mods("NavMeshBoundsVolume", EN, NV),
    RecastNavMesh = mods("RecastNavMesh", NV, EN),
    PlayerController = EN .. "PlayerController",       -- yours, the menu's: MainPlayerController_C, MenuPlayerController_C (cache.lua, player.lua)
}

local valid, log -- main.lua's valid and log (M.init)
local raid -- main.lua's per-raid table (M.setRaid)
local kept = { world = false }
local names = setmetatable({}, { __mode = "k" }) -- object -> its class name (nameOf)
local seen = {}  -- watched class -> { list = every object its hook saw, in any world }
local trust = {} -- watched class -> true (the hook's list matched a scan), false (it didn't: one scan per world, as before)
local instance = setmetatable({}, { __mode = "k" }) -- object -> false for a Default__ or template object
local class = {} -- watched class -> its UClass (native, so never freed)

-- valid() only says something lives at the object's address. Lists kept across worlds hold objects freed with the last one, and
-- the engine gives their memory to others: 8 of a second raid's 65 "contract actors" were wall and floor meshes, and asking one
-- for its actor location threw in every update, so that raid never left the loading screen (2026-12-31, #742).
local function still(cls, o)
    if not valid(o) then return false end
    local c = class[cls]
    return not c or o:IsA(c)
end

function M.init(ctx)
    valid, log = ctx.valid, ctx.log
    for cls, path in pairs(WATCH) do
        local s = { list = {}, limit = 512 }
        local ok, err
        for _, p in ipairs(type(path) == "table" and path or { path }) do
            ok, err = pcall(NotifyOnNewObject, p, function(o)
                if #s.list >= s.limit then -- (freed ones dropped now and then, so a long session doesn't grow it)
                    local keep = {}
                    for _, x in ipairs(s.list) do if still(cls, x) then keep[#keep + 1] = x end end
                    s.list, s.limit = keep, math.max(512, #keep * 2)
                end
                s.list[#s.list + 1] = o
                local e = kept[cls] -- the per world list of a class that isn't trusted
                if e then e.list[#e.list + 1] = o end
            end)
            if ok then
                local c = StaticFindObject(p)
                class[cls] = valid(c) and c or nil
                break
            end
        end
        if ok then
            seen[cls] = s
            -- (what already exists when the mod starts; objects made between the hook and this look are in both: verify() de duplicates)
            pcall(function() for _, o in ipairs(FindAllOf(cls) or {}) do s.list[#s.list + 1] = o end end)
        else
            WATCH[cls] = nil -- scanned as before
            if ctx.log then ctx.log("census: can't watch " .. cls .. ": " .. tostring(err)) end
        end
    end
end
function M.setRaid(r) raid = r end
-- true when cls is hooked by NotifyOnNewObject (its lists come from the hook, or from one scan a world when the hook can't be trusted)
function M.watching(cls) return WATCH[cls] ~= nil end
-- true: the hook's list matched a scan and is used alone; false: it didn't; nil: not checked yet
function M.trusted(cls) return trust[cls] end

-- The live instances the hook has seen of cls (no Default__ or template objects). The freed ones are dropped as it goes.
local function instances(cls)
    local list = seen[cls].list
    local out, n, w = {}, 0, 0
    for i = 1, #list do
        local o = list[i]
        if still(cls, o) then
            w = w + 1
            list[w] = o
            local inst = instance[o]
            if inst == nil then
                local okn, nm = pcall(function() return o:GetFName():ToString() end)
                inst = okn and not (nm:find("^Default__") or nm:find("_GEN_VARIABLE", 1, true))
                instance[o] = inst
            end
            if inst then n = n + 1 out[n] = o end
        end
    end
    for i = #list, w + 1, -1 do list[i] = nil end
    return out
end

-- (an object made between the hook and the first look is in both: each address once)
local function dedupe(cls)
    local list, got, keep = seen[cls].list, {}, {}
    for _, o in ipairs(list) do
        local addr = still(cls, o) and o:GetAddress()
        if addr and not got[addr] then got[addr] = true keep[#keep + 1] = o end
    end
    seen[cls].list = keep
end

local function forWorld()
    local w = raid and raid.world
    if kept.world ~= w then
        kept = { world = w }
        -- The old world's objects are gone: drop them. Memory given to a new object of the same class is in the list twice.
        for cls in pairs(seen) do dedupe(cls) end
    end
    return kept
end

local function alive(list)
    local out = {}
    for _, o in ipairs(list) do
        if valid(o) then out[#out + 1] = o end
    end
    return out
end

local fast -- pve_count, or false when the DLL didn't load
local nameIdx, distrust, checked = {}, {}, {}
M.stats = { native = 0, skipped = 0, scans = 0, watched = 0 }

-- (count, fingerprint) of cls's live instances, or nil when the native path is off for it.
local function count(cls)
    if not M.NATIVE or distrust[cls] then return nil end
    if fast == nil then
        fast = package.loadlib(require("pveproject") .. "native/pvefast.dll", "pve_count") or false
        if not fast and log then log("census: native/pvefast.dll didn't load; FindAllOf as before") end
    end
    if not fast then return nil end
    local idx = nameIdx[cls]
    if not idx then
        local ok, i = pcall(function() return FName(cls):GetComparisonIndex() end)
        idx = ok and type(i) == "number" and i > 0 and i or false
        nameIdx[cls] = idx
    end
    if not idx then return nil end
    local n, sig = fast(idx)
    if not n or n < 0 then return nil end
    M.stats.native = M.stats.native + 1
    return n, sig
end

-- false only when the native census says there is no live instance of cls (then FindFirstOf/FindAllOf would walk
-- every object for nothing); true otherwise, the native path off included. For lookups of something usually absent.
function M.any(cls)
    local n = count(cls)
    if n == 0 then M.stats.skipped = M.stats.skipped + 1 return false end
    return true
end

local function scan(cls, n)
    M.stats.scans = M.stats.scans + 1
    local list = FindAllOf(cls) or {}
    local k = forWorld()
    if n and not checked[cls] then
        checked[cls] = k.world
        if #list ~= n then
            distrust[cls] = true
            if log then log(("census: native count for %s was %d, FindAllOf %d: native off for it"):format(cls, n, #list)) end
        end
    end
    return list
end

-- A watched class's first look in a session: one scan, compared with what the hook saw. Same objects: the hook's list is used
-- from here on and the class is never scanned again. Different: logged, and the class goes back to a scan per world.
local function verify(cls)
    local list = scan(cls)
    dedupe(cls)
    local have, miss, extra, n = {}, 0, 0, 0
    local ex = {}
    for _, o in ipairs(instances(cls)) do have[o:GetAddress()] = o end
    local inScan = {}
    for _, o in ipairs(list) do
        if valid(o) then
            n = n + 1
            local addr = o:GetAddress()
            inScan[addr] = true
            if not have[addr] then miss = miss + 1 end
        end
    end
    for addr, o in pairs(have) do
        if not inScan[addr] then
            extra = extra + 1
            if #ex < 3 then local okn, nm = pcall(function() return o:GetFName():ToString() end) ex[#ex + 1] = okn and nm or "?" end
        end
    end
    trust[cls] = miss == 0 and extra == 0
    if log then
        if trust[cls] then log(("census: %s watch matches a scan (%d objects): no more scans of it"):format(cls, n))
        else log(("census: %s watch differs from a scan (%d objects, %d the hook missed, %d extra%s): one scan per world as before"):format(
            cls, n, miss, extra, #ex > 0 and (", e.g. " .. table.concat(ex, ", ")) or "")) end
    end
    return list
end

function M.refresh(cls)
    if seen[cls] and trust[cls] ~= false then
        if trust[cls] then
            M.stats.watched = M.stats.watched + 1
            return instances(cls)
        end
        local list = verify(cls)
        forWorld()[cls] = { at = os.clock(), list = list }
        return alive(list)
    end
    local n, sig = count(cls)
    local e = forWorld()[cls]
    if n == 0 or (e and sig and e.sig == sig) then -- none, or the same set as the kept list: no scan
        M.stats.skipped = M.stats.skipped + 1
        if n == 0 then e = { list = {} } end
        e.at, e.sig = os.clock(), sig
        forWorld()[cls] = e
        return alive(e.list)
    end
    local list = scan(cls, n)
    forWorld()[cls] = { at = os.clock(), list = list, sig = sig }
    return alive(list)
end

function M.all(cls, maxAge)
    if seen[cls] and trust[cls] then return M.refresh(cls) end
    local e = forWorld()[cls]
    if not e then return M.refresh(cls) end
    if WATCH[cls] then
        local out, keep = {}, {} -- (drops the freed ones as it goes)
        for _, o in ipairs(e.list) do
            if still(cls, o) then out[#out + 1] = o keep[#keep + 1] = o end
        end
        e.list = keep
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
