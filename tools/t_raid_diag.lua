-- One file for a whole raid: the long step finder, the tick fix log and the tick interval hook. Copy to bridge/dir_eval.lua
-- before starting the game (profile_on present): it runs on the director's first tick and is deleted. Output goes to
-- bridge/hitch_trace.txt, bridge/tickfix.txt and bridge/tick_hook.txt. Nothing in the game is changed.
local PROJECT = PROJECT or require("pveproject") -- (not a global in the director's Lua state)
local out = {}
for _, name in ipairs({ "t_hitch_trace.lua", "t_tickfix_log.lua", "t_tick_hook.lua" }) do
    local ok, r = pcall(dofile, PROJECT .. "bridge/" .. name)
    out[#out + 1] = name .. ": " .. tostring(ok and r or ("error " .. tostring(r)))
end
return table.concat(out, " | ")
