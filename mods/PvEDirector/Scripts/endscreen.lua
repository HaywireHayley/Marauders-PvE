-- The game's own end-of-raid screen (#485, first pass). The game has a results widget, SIGIS_EndMatch (kills you made,
-- XP, missions) with ScrollBox_Kills / ScrollBox_Missions. The mod used to show its own panels next to it (death screen
-- #331, raid summary #390); this adds the same facts as plain rows to the game's screen instead, and the two panels
-- stay away while that works.
--
-- Flow: raidsummary.lua (a closed raid's tally) and deathscreen.lua (your death) hand over plain strings
-- (setSummary / setDeath) and with them start a wait of WAIT_SECONDS. poll() (raidsummary's lobby frame, deathscreen's
-- raid frame) looks for a live SIGIS_EndMatch at most once a second, only while something waits, and appends the rows
-- once (the data is consumed: that is the mark). state(kind) tells the panels: "wait" (hold your panel), "done" (the rows
-- are on the game's screen: no panel), "timeout" or "off" (show your own panel as before).
-- Only strings are kept across a world change; no widget reference outlives one poll (M.reset). Nothing is rooted.
-- Only a screen that is up counts: the menu and the overlay each hold a collapsed one, and the rows went into those while the
-- mod's own panel stayed away, so no summary was seen at all (in game, 2026-12-31). One that is up stays black until PLAY: the
-- login fills it in and empties its boxes, so the rows are put back then. Never call its LoggedInSuccess to hurry it: every
-- call pays the raid's XP into the save again.
local M = {}
local UI = require("ui")
local log, valid
local CFG = { WAIT_SECONDS = 8, DEATH_WAIT = 2, KEEP_SECONDS = 120, POLL_SECONDS = 1, DEATH_MAX_AGE = 600 }
M.CFG = CFG
local ACCENT = { R = 0.95, G = 0.5, B = 0.12, A = 1 }
local LIGHT = { R = 0.92, G = 0.92, B = 0.9, A = 1 }
local MUTED = { R = 0.6, G = 0.62, B = 0.65, A = 1 }

local P = {}         -- kind ("sum", "death") -> { data, at, st = "wait" | "done" | "timeout" }
local nextAt = 0
local loggedFind
local placed -- { rows, at }: what was added; the game empties its boxes when it fills the screen in, so it is put back then

function M.init(ctx) log, valid = ctx.log, ctx.valid end
-- The strings in P are plain Lua and wait for the lobby; only the poll timer is per world.
function M.reset() nextAt, placed = 0, nil end
local function on() return require("features").END_SCREEN == 1 end

-- data: { head, kills, crew, loot, prog } (strings); died: the raid ended in your death.
function M.setSummary(data, died)
    if not on() then return end
    P.sum = { data = data, died = died, at = os.clock(), st = "wait" }
end

-- lines: plain strings, the first is the headline.
function M.setDeath(lines)
    if not on() then return end
    P.death = { data = lines, at = os.clock(), st = "wait" }
end

function M.state(kind)
    if not on() then return "off" end
    local p = P[kind]
    return p and p.st or "off"
end

local function find()
    for _, cn in ipairs({ "SIGIS_EndMatch_C", "SIGIS_EndMatch" }) do
        local ok, all = pcall(FindAllOf, cn)
        if ok and type(all) == "table" then
            for _, w in ipairs(all) do
                if valid(w) then
                    local okn, fn = pcall(function() return w:GetFullName() end)
                    if okn and type(fn) == "string" and fn:find("Transient", 1, true) and not fn:find("Default__", 1, true)
                        and w:IsVisible() == true then
                        return w, fn
                    end
                end
            end
        end
    end
end

local function prop(w, name)
    local ok, v = pcall(function() return w[name] end)
    if ok and v and valid(v) then return v end
end

-- The rows for what is waiting, as { text, col, size, box }.
local function rows()
    local out = {}
    local function add(t, col, size, box) if t and t ~= "" then out[#out + 1] = { t, col or LIGHT, size or 14, box } end end
    local s, d = P.sum, P.death
    local sumWaits = s and s.st == "wait"
    if sumWaits then
        local x = s.data
        add("Raid summary: " .. (x.head or ""), ACCENT, 13, "kills")
        add(x.kills, LIGHT, 12, "kills")
        add(x.crew, LIGHT, 12, "kills")
        add(x.loot, LIGHT, 12, "missions")
        add(x.prog, MUTED, 12, "missions")
    end
    -- the death rows ride on the summary of a raid you died in, or alone (the end screen came up in the raid)
    local useDeath = d and os.clock() - d.at <= CFG.DEATH_MAX_AGE
        and ((d.st == "wait" and (not sumWaits or s.died)) or (d.st == "timeout" and sumWaits and s.died))
    if useDeath then
        add("How you died", ACCENT, 13, "kills")
        for i, l in ipairs(d.data) do add(l, i == 1 and LIGHT or MUTED, i == 1 and 12 or 11, "kills") end
    end
    return out, useDeath and true or false
end

-- Is the row with this text still in the box?
local function has(box, text)
    for i = 0, box:GetChildrenCount() - 1 do
        local c = box:GetChildAt(i)
        local ok, t = pcall(function() return valid(c) and c.Text:ToString() end)
        if ok and t == text then return true end
    end
    return false
end

local function inject(w, list)
    local tree = prop(w, "WidgetTree")
    local kills, missions = prop(w, "ScrollBox_Kills"), prop(w, "ScrollBox_Missions")
    if not tree or not (kills or missions) then return false end
    local added, missing = 0, {}
    for _, r in ipairs(list) do
        local box = (r[4] == "missions" and missions) or kills or missions
        if not has(box, r[1]) then missing[#missing + 1] = { r, box } end
    end
    for _, m in ipairs(missing) do
        local r, box = m[1], m[2]
        local ok, err = pcall(function()
            local t = UI.text(tree, r[1], r[3], r[2])
            t.AutoWrapText = true -- (the boxes are narrow: a long row was cut off)
            box:AddChild(t)
        end)
        if ok then added = added + 1 else log("end screen: row failed: " .. tostring(err)) end
    end
    return true, added
end

-- From raidsummary's lobby frame and deathscreen's raid frame. Cheap unless something is waiting.
function M.poll()
    local now = os.clock()
    local waiting = false
    for kind, p in pairs(P) do
        -- (your death shows in the raid, where there is little time before the menu)
        local wait = kind == "death" and CFG.DEATH_WAIT or CFG.WAIT_SECONDS
        if p.st == "wait" and now - p.at > wait then
            p.st = "timeout"
            log(("end screen: the game's own isn't up after %d s: the mod's panel is used"):format(wait))
        end
        if p.st == "wait" then waiting = true end
    end
    if placed and now - placed.at > CFG.KEEP_SECONDS then placed = nil end
    if not (waiting or placed) or now < nextAt then return end
    nextAt = now + CFG.POLL_SECONDS
    local w, fn = find()
    if not w then placed = nil return end
    if not loggedFind then loggedFind = true log("end screen: found " .. tostring(fn)) end
    local list, useDeath = rows()
    if #list == 0 then
        if placed then pcall(inject, w, placed.rows) end
        return
    end
    local ok, done = pcall(inject, w, list)
    if not ok then log("end screen: injection failed: " .. tostring(done)) return end
    if not done then return end -- the scroll boxes aren't there yet: try again next second
    placed = { rows = list, at = now }
    if P.sum and P.sum.st == "wait" then P.sum.st = "done" end
    if useDeath then P.death.st = "done" end
    log(("end screen: %d rows added to the game's end screen"):format(#list))
end

return M
