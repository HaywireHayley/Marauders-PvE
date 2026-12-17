-- Objects many modules look up again and again, found once and kept while valid (main.lua's valid: pve_alive first).
-- A FindFirstOf walks every object in the game: the lobby helpers asked for the menu's player controller every frame
-- (~600 scans and ~7 s of every 10 s in a tester's frames: log, build 23), and two space-map helpers asked for the
-- world twice a second (#336).
local M = {}
local valid = function() return false end
local MISS_WAIT = 2 -- s before looking again after finding nothing (there's no menu controller in a raid)
local kept, missAt = {}, {}

function M.init(v) valid = v end

-- Your controllers come from the census (it keeps every PlayerController its hook saw, checked once against a scan), so
-- a new world doesn't cost a 40-55 ms FindFirstOf for each of them (profile 2026-12-10: five a window at an airlock swap).
local CONTROLLERS = { MainPlayerController_C = true, MenuPlayerController_C = true }
local function viaCensus(cls)
    if not CONTROLLERS[cls] then return false end
    local C = require("census")
    if not C.watching("PlayerController") or C.trusted("PlayerController") == false then return false end
    local ok, list = pcall(C.of, "PlayerController", cls)
    if not ok then return false end
    if C.trusted("PlayerController") ~= true then return false end
    return true, list[1]
end

local function find(cls)
    local o = kept[cls]
    if valid(o) then return o end
    kept[cls] = nil
    local now = os.clock()
    if missAt[cls] and now - missAt[cls] < MISS_WAIT then return nil end
    local via, got = viaCensus(cls)
    if via then
        if valid(got) then kept[cls], missAt[cls] = got, nil return got end
        missAt[cls] = now
        return nil
    end
    o = FindFirstOf(cls)
    if valid(o) then kept[cls], missAt[cls] = o, nil return o end
    missAt[cls] = now
    return nil
end

function M.menuPc() return find("MenuPlayerController_C") end

function M.world() return find("World") end

-- Your raid controller and the game instance (a FindFirstOf of either was 30-60 ms, several times a minute: players'
-- frames: lines, build 40, #336).
function M.raidPc() return find("MainPlayerController_C") end

function M.gameInstance() return find("SIGIS_ExampleGameInstance_C") end

return M
