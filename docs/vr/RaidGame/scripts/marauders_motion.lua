-- Marauders motion controls for UEVR (#696). UNTESTED in a headset: written from the pawn layout the
-- PvE mod already uses (pawn.CurrentWeapon.Mesh1P, pawn.FPSMask, ShooterGame-style Mesh1P arms).
-- Puts the held weapon in the right hand, hides the first-person arms and the FPS mask.
-- Tune OFFSETS below in game, then export the profile from the UEVR menu.

local api = uevr.api

local OFFSETS = {
    loc = Vector3f.new(0, 0, 0),   -- cm, controller space
    rot = Vector3f.new(0, 0, 0),   -- degrees; if the gun points sideways try (0, 90, 0) or (0, -90, 0)
}
local HIDE_ARMS = true
local HIDE_CHECK_EVERY = 0.5 -- seconds between mask/arms visibility checks (and at once on respawn)

local attached, lastWeapon, lastPawn = nil, nil, nil
local hideTimer = 0

local function valid(o) return o ~= nil and UEVR_UObjectHook.exists(o) end

local function prop(o, name)
    local ok, v = pcall(function() return o[name] end)
    if ok then return v end
end

local function addr(o)
    local ok, a = pcall(function() return o:get_address() end)
    return ok and a or nil
end

local function hide(c)
    if valid(c) and c:IsVisible() then c:SetVisibility(false, false) end
end

local function attach(mesh)
    if attached and valid(attached) then UEVR_UObjectHook.remove_motion_controller_state(attached) end
    local st = UEVR_UObjectHook.get_or_add_motion_controller_state(mesh)
    st:set_hand(1)
    st:set_permanent(true)
    st:set_location_offset(OFFSETS.loc)
    st:set_rotation_offset(OFFSETS.rot)
    attached = mesh
end

uevr.sdk.callbacks.on_pre_engine_tick(function(engine, delta)
    local pawn = api:get_local_pawn(0)
    if not valid(pawn) then attached, lastWeapon, lastPawn = nil, nil, nil return end
    local p = addr(pawn)
    if p ~= lastPawn then lastPawn, lastWeapon, hideTimer = p, nil, 0 end -- respawn: new pawn, re-attach

    hideTimer = hideTimer - delta
    if hideTimer <= 0 then -- re-checked in case the game shows them again
        hideTimer = HIDE_CHECK_EVERY
        hide(prop(pawn, "FPSMask"))
        if HIDE_ARMS then hide(prop(pawn, "Mesh1P")) end
    end

    local gun = prop(pawn, "CurrentWeapon")
    local g = valid(gun) and addr(gun) or nil
    if g ~= lastWeapon then
        lastWeapon = g -- compared by address: UEVR may hand back a new wrapper each tick
        local mesh = valid(gun) and prop(gun, "Mesh1P")
        if valid(mesh) then attach(mesh) end
    end
end)
