-- Extinguisher test (test installs only; never part of the shipped mod). Stand inside your ship in a space raid (your own, or one you
-- took) with the fire extinguisher in your hands. The test hurts the ship to a set share of its hull, you spray the engine until the
-- hull is full, and it hurts the ship again at the next level: back and forth, five rounds. It writes bridge/extinguisher_test.txt.
--
-- What it checks (extinguisher.lua): that spraying the engine mends the hull, at HULL_PER_SECOND (24 a second) whatever the ship, on a
-- taken ship too. Per round it follows the hull while you spray and writes
--   HURT   the ship, the level it was hurt to (hull before and after)
--   TICK   once a second while mending: hull, share of the full hull, the extinguisher's charge, seconds since the charge last
--          dropped (a spray shows as a drop; extinguisher.lua reads it from there), the hull gained a second over the last second
--   ROUND  hull gained, seconds the hull was rising, the rate a second, charge spent, then the verdict:
--            OK         the rate is within 25 percent of 24 a second
--            OFF        it mended, at another rate (the game's own native repair is about 10)
--            NO REPAIR  the hull did not rise in 3 minutes (is the extinguisher in your hands, and are you spraying the engine?)
--   RUN, END  the start and the finish.
-- The ship is never taken below 15 percent, so its life support (the torch's job) is never broken by the test.
-- tools/extinguisher_test/README.md says how to run it.
local PROJECT = require("pveproject")
local M = {}

local OUT = PROJECT .. "bridge/extinguisher_test.txt"
local AUTO = PROJECT .. "bridge/extinguisher_autostart" -- its text is a label for the run; starts 10 s after you are on foot in a raid (once)
local LEVELS = { 0.30, 0.60, 0.15, 0.45, 0.75 } -- the shares of its hull the ship is hurt to, in turn
local EXPECT = 24      -- hull points a second (extinguisher.lua HULL_PER_SECOND)
local TOLERANCE = 0.25 -- share of EXPECT the measured rate may be off by
local LOOK = 0.1       -- seconds between looks
local FULL = 0.995     -- share of the hull that counts as mended
local PAUSE = 4        -- seconds between a mended ship and the next hurt
local GIVE_UP = 180    -- seconds a round waits for the hull to rise
local GIVE = { "FireExtinguisher", "Fire extinguisher", 0, 50 } -- row, name, kind (0 long gun slot), charge

local S            -- the run
local autoChk, autoSince = 0, nil

local function valid(o)
    local ok, v = pcall(function() return o ~= nil and o:IsValid() end)
    return ok and v
end
local function put(text)
    local f = io.open(OUT, "a")
    if f then f:write(text, "\n") f:close() end
end
local function say(pc, text)
    print("[PvEDirector] extinguisher test: " .. text .. "\n")
    if pc then pcall(function() require("hints").flash(pc, "Extinguisher test: " .. text, 6) end) end -- (ClientMessage text never shows in this game)
end

local function controller()
    local pc = FindFirstOf("MainPlayerController_C")
    if not (pc and pc:IsValid()) then return nil end
    local pawn = pc.Pawn
    if not (pawn and pawn:IsValid() and pawn:GetClass():GetFName():ToString() == "PlayerPawn_C") then return nil end
    return pc
end

local function heldClass(pc)
    local n = ""
    pcall(function() n = pc.Pawn.CurrentWeapon:GetClass():GetFName():ToString() end)
    return n
end

local function charge(pc)
    local c
    pcall(function() c = pc.Pawn.CurrentWeapon.CurrentAmmoInClip end)
    return type(c) == "number" and c or nil
end

-- Your ship, its interior and its full hull: the ship you are aboard (yours or one you took).
local function myShip()
    local ok, ship, inside, maxHull = pcall(function() return require("rivals").aboardShip() end)
    if ok and valid(ship) and type(maxHull) == "number" and maxHull > 0 then return ship, inside, maxHull end
end

local function spentAge(now)
    local ok, at = pcall(function() return require("blowtorch").spentAt() end)
    if ok and type(at) == "number" then return now - at end
end

local function setHull(ship, inside, to)
    local old = ship.MainHullHealth
    ship.MainHullHealth = to
    -- told with the interior's own event, as blowtorch.lua and extinguisher.lua do
    if valid(inside) then pcall(function() inside:ShipHullHealthChangeEvent(old, to) end) end
    return old
end

local function nameOf(o)
    local n = "?"
    pcall(function() n = o:GetFName():ToString() end)
    return n
end

local function hurt(pc, ship, inside, maxHull)
    local level = S.levels[(S.round - 1) % #S.levels + 1]
    local old = setHull(ship, inside, maxHull * level)
    S.phase, S.hurtTo, S.startAt, S.lastAt, S.lastLog = "mend", level, os.clock(), os.clock(), os.clock()
    S.gain, S.rising, S.lastHull, S.chargeStart = 0, 0, ship.MainHullHealth, charge(pc)
    S.lastLogHull = S.lastHull
    put(("HURT | round %d | %s | level %d%% | hull %.0f -> %.0f of %.0f"):format(S.round, nameOf(ship), level * 100, old or -1, S.lastHull, maxHull))
    say(pc, ("round %d of %d: the ship is at %d%%. Spray the engine until the hull is full."):format(S.round, S.rounds, level * 100))
end

local function finish(pc, why)
    put(("END | %s | %d round(s)"):format(why, S and S.round or 0))
    say(pc, why)
    S = nil
end

function M.start(label, rounds)
    if S then return end
    local pc = controller()
    if not pc then return end
    S = { label = label or "run", rounds = rounds or #LEVELS, levels = LEVELS, round = 1, phase = "wait", nextAt = 0 }
    put(("RUN | %s | %s | expect %d a second"):format(os.date("%H:%M:%S"), S.label, EXPECT))
    local okG, give = pcall(require, "debuggive")
    if heldClass(pc):find("FireExtinguisher", 1, true) == nil and okG and type(give) == "table" and give.giveGun then
        local ok, slot = pcall(give.giveGun, GIVE[1], GIVE[2], GIVE[3], GIVE[4])
        put(("GIVE | %s | %s"):format(GIVE[1], ok and tostring(slot) or "failed: " .. tostring(slot)))
    end
    say(pc, "started. Stand inside your ship with the fire extinguisher in your hands.")
end

function M.stop()
    local pc = controller()
    if S then finish(pc, "stopped") end
end

local function round(pc, ship, maxHull, timeout)
    local used = (S.chargeStart and charge(pc)) and (S.chargeStart - charge(pc)) or nil
    local rate = S.rising > 0 and S.gain / S.rising or 0
    local verdict
    if timeout and S.gain <= 0 then
        verdict = "NO REPAIR"
    elseif math.abs(rate - EXPECT) <= EXPECT * TOLERANCE then
        verdict = "OK"
    else
        verdict = "OFF"
    end
    put(("ROUND | round %d | %s | level %d%% | gained %.1f in %.1f s rising | %.1f a second | charge spent %s | %s"):format(
        S.round, nameOf(ship), S.hurtTo * 100, S.gain, S.rising, rate, used and ("%d"):format(used) or "?", verdict))
    say(pc, ("round %d: %.1f a second (%s)"):format(S.round, rate, verdict))
    if S.round >= S.rounds then return finish(pc, "done") end
    S.round, S.phase, S.nextAt = S.round + 1, "wait", os.clock() + PAUSE
end

function M.tick(now, pc)
    if not S then
        if now - autoChk > 1 then
            autoChk = now
            local fa = io.open(AUTO, "r")
            if fa then
                local label = (fa:read("*a") or ""):match("%S+") or "run"
                fa:close()
                if controller() then
                    autoSince = autoSince or now
                    if now - autoSince > 10 then
                        os.remove(AUTO)
                        autoSince = nil
                        M.start(label)
                    end
                else
                    autoSince = nil
                end
            end
        end
        return
    end
    if now - (S.lookAt or 0) < LOOK then return end
    S.lookAt = now
    if not controller() then return end
    local ship, inside, maxHull = myShip()
    if not ship then
        if now - (S.noShipAt or 0) > 8 then
            S.noShipAt = now
            say(pc, "stand inside your ship (on foot, in its interior)")
        end
        return
    end
    if S.phase == "wait" then
        if now >= S.nextAt then hurt(pc, ship, inside, maxHull) end
        return
    end
    -- mending: follow the hull
    local hull = ship.MainHullHealth
    if type(hull) ~= "number" then return end
    local dt = math.min(now - S.lastAt, 0.25)
    S.lastAt = now
    local d = hull - S.lastHull
    if d > 0 then S.gain, S.rising = S.gain + d, S.rising + dt end
    S.lastHull = hull
    if now - S.lastLog >= 1 then
        local age = spentAge(now)
        put(("TICK | %5.1f s | hull %.0f (%d%%) | charge %s | charge dropped %s s ago | %+.1f a second"):format(
            now - S.startAt, hull, hull / maxHull * 100, tostring(charge(pc)), age and ("%.1f"):format(age) or "never",
            (hull - S.lastLogHull) / (now - S.lastLog)))
        S.lastLog, S.lastLogHull = now, hull
    end
    if hull >= maxHull * FULL then return round(pc, ship, maxHull, false) end
    if now - S.startAt > GIVE_UP then return round(pc, ship, maxHull, true) end
end

function M.actions()
    local function inRaid() return controller() ~= nil end
    return {
        { id = "exttest", label = function() return S and "Extinguisher test: running (click to stop)" or "Extinguisher test (hurt, mend, repeat)" end,
          help = "Stand inside your ship with the extinguisher in your hands: it hurts the ship, you mend it, five rounds",
          when = inRaid, unusable = "In a raid, on foot", run = function() if S then return M.stop() end return M.start("menu") end },
        { id = "extonce", label = function() return "Extinguisher test: hurt my ship once (to 30%)" end,
          help = "One round at 30 percent of the hull", when = inRaid, unusable = "In a raid, on foot",
          run = function() if not S then M.start("once", 1) end end },
    }
end

return M
