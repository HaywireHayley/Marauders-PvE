# NOTES.md has moved

The research log now lives in [docs/notes/](docs/notes/README.md), one file per system. This page maps every section
that used to be here to the file it is in now, so a reference like "NOTES.md, section X" in a code comment or an old
issue still leads somewhere. Add new findings to the right file in docs/notes/, not here.

| Old section | Now in |
| --- | --- |
| Goals (user's words, 2026-10-30) | [docs/notes/project.md](docs/notes/project.md#goals-users-words-2026-10-30) |
| Ground rules | [docs/notes/project.md](docs/notes/project.md#ground-rules) |
| Layout | [docs/notes/project.md](docs/notes/project.md#layout) |
| UE4SS quirks in this game | [docs/notes/engine.md](docs/notes/engine.md#ue4ss-quirks-in-this-game) |
| Online backend (what offline mode must replace) | [docs/notes/backend.md](docs/notes/backend.md#online-backend-what-offline-mode-must-replace) |
| Raids offline — WORKS (first test) | [docs/notes/raids.md](docs/notes/raids.md#raids-offline--works-first-test) |
| PvE AI — WORKS (mods/PvEDirector, 2026-10-30) | [docs/notes/ai.md](docs/notes/ai.md#pve-ai--works-modspvedirector-2026-10-30) |
| Inventory / loot system (SIGIS plugin) — findings | [docs/notes/raids.md](docs/notes/raids.md#inventory--loot-system-sigis-plugin--findings) |
| Pak key (not found yet; may not be needed) | [docs/notes/engine.md](docs/notes/engine.md#pak-key-not-found-yet-may-not-be-needed) |
| Native helper (native/pvenative.c, built by native/build.sh with WinLibs MinGW) — 2026-10-30 | [docs/notes/engine.md](docs/notes/engine.md#native-helper-nativepvenativec-built-by-nativebuildsh-with-winlibs-mingw--2026-10-30) |
| Offline inventory/equip findings — 2026-10-30 (session 3) | [docs/notes/raids.md](docs/notes/raids.md#offline-inventoryequip-findings--2026-10-30-session-3) |
| Player gun fires — FIXED (2026-10-30, session 4) | [docs/notes/weapons.md](docs/notes/weapons.md#player-gun-fires--fixed-2026-10-30-session-4) |
| Player damage, fire effects, native reload — WORKING (2026-10-30, session 4b; fresh-launch tested) | [docs/notes/weapons.md](docs/notes/weapons.md#player-damage-fire-effects-native-reload--working-2026-10-30-session-4b-fresh-launch-tested) |
| Backend capture (2026-10-30, session 5) | [docs/notes/backend.md](docs/notes/backend.md#backend-capture-2026-10-30-session-5) |
| Local Nakama stand-in — WORKING (2026-10-30, session 5) | [docs/notes/backend.md](docs/notes/backend.md#local-nakama-stand-in--working-2026-10-30-session-5) |
| Raid loadout from the stash (WORKING, 2026-10-30) | [docs/notes/raids.md](docs/notes/raids.md#raid-loadout-from-the-stash-working-2026-10-30) |
| End of raid: extraction and death (WORKING, 2026-10-30) | [docs/notes/raids.md](docs/notes/raids.md#end-of-raid-extraction-and-death-working-2026-10-30) |
| Stability fixes (2026-10-30) | [docs/notes/engine.md](docs/notes/engine.md#stability-fixes-2026-10-30) |
| Start Matchmaking -> space raid in your ship (WORKING, 2026-10-30) | [docs/notes/space.md](docs/notes/space.md#start-matchmaking---space-raid-in-your-ship-working-2026-10-30) |
| Flying the ship; interaction offline; per-update cost (2026-10-30) | [docs/notes/space.md](docs/notes/space.md#flying-the-ship-interaction-offline-per-update-cost-2026-10-30) |
| Docking at a station (WORKING, 2026-10-30) | [docs/notes/space.md](docs/notes/space.md#docking-at-a-station-working-2026-10-30) |
| Player-like rival bots — survey (2026-10-31) | [docs/notes/rivals.md](docs/notes/rivals.md#player-like-rival-bots--survey-2026-10-31) |
| Rivals module (mods/PvEDirector/Scripts/rivals.lua) — first build, 2026-10-31 | [docs/notes/rivals.md](docs/notes/rivals.md#rivals-module-modspvedirectorscriptsrivalslua--first-build-2026-10-31) |
| Shared AI brain, step 1-2 (2026-10-31): ai.lua | [docs/notes/ai.md](docs/notes/ai.md#shared-ai-brain-step-1-2-2026-10-31-ailua) |
| Bot leg animation vs speed (2026-10-31) | [docs/notes/ai.md](docs/notes/ai.md#bot-leg-animation-vs-speed-2026-10-31) |
| Container loot (WORKING, 2026-10-31) | [docs/notes/raids.md](docs/notes/raids.md#container-loot-working-2026-10-31) |
| Enemy bodies (WORKING, user-confirmed 2026-10-31) | [docs/notes/ai.md](docs/notes/ai.md#enemy-bodies-working-user-confirmed-2026-10-31) |
| Cover and peeking, faster (2026-10-31, untested in game) | [docs/notes/ai.md](docs/notes/ai.md#cover-and-peeking-faster-2026-10-31-untested-in-game) |
| Recoil, bullet impacts, gore (2026-10-31) | [docs/notes/weapons.md](docs/notes/weapons.md#recoil-bullet-impacts-gore-2026-10-31) |
| Dead-bot crash (FIXED 2026-10-31) | [docs/notes/crashes.md](docs/notes/crashes.md#dead-bot-crash-fixed-2026-10-31) |
| Offline audit (2026-10-31) | [docs/notes/project.md](docs/notes/project.md#offline-audit-2026-10-31) |
| Rival ships dock into berths (2026-10-31, user-confirmed) | [docs/notes/rivals.md](docs/notes/rivals.md#rival-ships-dock-into-berths-2026-10-31-user-confirmed) |
| Progression / missions — survey (2026-10-31) | [docs/notes/raids.md](docs/notes/raids.md#progression--missions--survey-2026-10-31) |
| Missions offline — WORKING (2026-10-31, mods/PvEDirector/Scripts/missions.lua) | [docs/notes/raids.md](docs/notes/raids.md#missions-offline--working-2026-10-31-modspvedirectorscriptsmissionslua) |
| Rival ship combat (2026-10-31, rivals.lua) | [docs/notes/rivals.md](docs/notes/rivals.md#rival-ship-combat-2026-10-31-rivalslua) |
| Factions, station garrisons, rushers (2026-11-01) | [docs/notes/ai.md](docs/notes/ai.md#factions-station-garrisons-rushers-2026-11-01) |
| Station defenders = the levels' own NPCs (2026-11-01) | [docs/notes/ai.md](docs/notes/ai.md#station-defenders--the-levels-own-npcs-2026-11-01) |
| 8 defenders per station; space-map navmesh bug (2026-11-01) | [docs/notes/ai.md](docs/notes/ai.md#8-defenders-per-station-space-map-navmesh-bug-2026-11-01) |
| Trailer tooling (2026-11-01, trailer/) | [docs/notes/project.md](docs/notes/project.md#trailer-tooling-2026-11-01-trailer) |
| Event: the Red Baron in every raid (2026-11-16, #78; rivals.lua R.baron, F3 > Rival ships) | [docs/notes/rivals.md](docs/notes/rivals.md#event-the-red-baron-in-every-raid-2026-11-16-78-rivalslua-rbaron-f3--rival-ships) |
| Rival hulls and turrets (2026-11-01, rivals.lua) | [docs/notes/rivals.md](docs/notes/rivals.md#rival-hulls-and-turrets-2026-11-01-rivalslua) |
| Busier stations (2026-11-01) | [docs/notes/ai.md](docs/notes/ai.md#busier-stations-2026-11-01) |
| Bot corpses: empty loot, frozen ragdolls (2026-11-06) | [docs/notes/ai.md](docs/notes/ai.md#bot-corpses-empty-loot-frozen-ragdolls-2026-11-06) |
| Giant shapes in the space sky (2026-11-06) | [docs/notes/space.md](docs/notes/space.md#giant-shapes-in-the-space-sky-2026-11-06) |
| Space gate extraction (WORKING, 2026-11-06) | [docs/notes/space.md](docs/notes/space.md#space-gate-extraction-working-2026-11-06) |
| AI tuning menu, aim variety, firing on the move (2026-11-06) | [docs/notes/ai.md](docs/notes/ai.md#ai-tuning-menu-aim-variety-firing-on-the-move-2026-11-06) |
| Difficulty presets (2026-11-06) | [docs/notes/ai.md](docs/notes/ai.md#difficulty-presets-2026-11-06) |
| Your own presets (2026-11-06) | [docs/notes/ai.md](docs/notes/ai.md#your-own-presets-2026-11-06) |
| Faster space raid loads (2026-11-06) | [docs/notes/space.md](docs/notes/space.md#faster-space-raid-loads-2026-11-06) |
| Raid loading screen (2026-11-06) | [docs/notes/space.md](docs/notes/space.md#raid-loading-screen-2026-11-06) |
| Startup video re-cut (2026-11-06) | [docs/notes/project.md](docs/notes/project.md#startup-video-re-cut-2026-11-06) |
| Startup video, second pass (2026-11-06, replaces the timing above) | [docs/notes/project.md](docs/notes/project.md#startup-video-second-pass-2026-11-06-replaces-the-timing-above) |
| Startup video, third pass (2026-11-06, replaces the loop and levels above) | [docs/notes/project.md](docs/notes/project.md#startup-video-third-pass-2026-11-06-replaces-the-loop-and-levels-above) |
| Startup video, fourth pass (2026-11-06, replaces the music levels above) | [docs/notes/project.md](docs/notes/project.md#startup-video-fourth-pass-2026-11-06-replaces-the-music-levels-above) |
| Splash screen logo and credit (2026-11-06) | [docs/notes/project.md](docs/notes/project.md#splash-screen-logo-and-credit-2026-11-06) |
| Footsteps (2026-11-06) | [docs/notes/ai.md](docs/notes/ai.md#footsteps-2026-11-06) |
| Rival boarding and morale (2026-11-06, rivals.lua) | [docs/notes/ai.md](docs/notes/ai.md#rival-boarding-and-morale-2026-11-06-rivalslua) |
| Player boarding and stealing rival ships (2026-11-06, rivals.lua; first build) | [docs/notes/rivals.md](docs/notes/rivals.md#player-boarding-and-stealing-rival-ships-2026-11-06-rivalslua-first-build) |
| Rival interiors (2026-11-06, rivals.lua CFG designs `inside`) | [docs/notes/rivals.md](docs/notes/rivals.md#rival-interiors-2026-11-06-rivalslua-cfg-designs-inside) |
| Keeping a stolen ship (2026-11-06) | [docs/notes/rivals.md](docs/notes/rivals.md#keeping-a-stolen-ship-2026-11-06) |
| Spawning your active ship (2026-11-06, replaces the in-raid swap idea) | [docs/notes/rivals.md](docs/notes/rivals.md#spawning-your-active-ship-2026-11-06-replaces-the-in-raid-swap-idea) |
| Task minimap (2026-11-06, minimap.lua) | [docs/notes/space.md](docs/notes/space.md#task-minimap-2026-11-06-minimaplua) |
| Stutter, lighting, bot aim, kit looks (2026-11-06, written; NOT yet run in game) | [docs/notes/ai.md](docs/notes/ai.md#stutter-lighting-bot-aim-kit-looks-2026-11-06-written-not-yet-run-in-game) |
| Native bot kits, tested (2026-11-07, supersedes the donor notes above) | [docs/notes/ai.md](docs/notes/ai.md#native-bot-kits-tested-2026-11-07-supersedes-the-donor-notes-above) |
| Female outfits, voices, off-limits zone (2026-11-07) | [docs/notes/looks.md](docs/notes/looks.md#female-outfits-voices-off-limits-zone-2026-11-07) |
| Play areas replace the one-box ban (2026-11-07, later) | [docs/notes/ai.md](docs/notes/ai.md#play-areas-replace-the-one-box-ban-2026-11-07-later) |
| Women's versions of every outfit, player toggle (2026-11-07, later) | [docs/notes/looks.md](docs/notes/looks.md#womens-versions-of-every-outfit-player-toggle-2026-11-07-later) |
| Launcher and saves (2026-11-07) | [docs/notes/launcher.md](docs/notes/launcher.md#launcher-and-saves-2026-11-07) |
| Key card swap (#536, 2026-11-26; tested in game) | [docs/notes/raids.md](docs/notes/raids.md#key-card-swap-536-2026-11-26-tested-in-game) |
| Space_Solo_02 stations, Rebel Base lid, key card guard (2026-11-07, later) | [docs/notes/space.md](docs/notes/space.md#space_solo_02-stations-rebel-base-lid-key-card-guard-2026-11-07-later) |
| Station guards: own gear kept, bags and pockets rolled (2026-11-07, later) | [docs/notes/ai.md](docs/notes/ai.md#station-guards-own-gear-kept-bags-and-pockets-rolled-2026-11-07-later) |
| Debug menu (F9) and spawn counts in the AI menu (2026-11-07, later) | [docs/notes/raids.md](docs/notes/raids.md#debug-menu-f9-and-spawn-counts-in-the-ai-menu-2026-11-07-later) |
| Map variety (2026-11-07, later) | [docs/notes/space.md](docs/notes/space.md#map-variety-2026-11-07-later) |
| Seamless female body (2026-11-07, later) | [docs/notes/looks.md](docs/notes/looks.md#seamless-female-body-2026-11-07-later) |
| Flying stutter and the minimap in new-map stations (2026-11-07, later) | [docs/notes/space.md](docs/notes/space.md#flying-stutter-and-the-minimap-in-new-map-stations-2026-11-07-later) |
| Rivals arrive through airlocks (2026-11-07, later) | [docs/notes/rivals.md](docs/notes/rivals.md#rivals-arrive-through-airlocks-2026-11-07-later) |
| Pods, parked ships, the Mini Mine berth (2026-11-07, evening) | [docs/notes/rivals.md](docs/notes/rivals.md#pods-parked-ships-the-mini-mine-berth-2026-11-07-evening) |
| Typed stash size, ambient ship fights (2026-11-07, evening) | [docs/notes/raids.md](docs/notes/raids.md#typed-stash-size-ambient-ship-fights-2026-11-07-evening) |
| Co-op multiplayer: first look (2026-11-07, evening) | [docs/notes/coop.md](docs/notes/coop.md#co-op-multiplayer-first-look-2026-11-07-evening) |
| Co-op host+join attempt (2026-11-07, late evening) — BLOCKED by a deeper second-instance quit | [docs/notes/coop.md](docs/notes/coop.md#co-op-hostjoin-attempt-2026-11-07-late-evening--blocked-by-a-deeper-second-instance-quit) |
| Co-op join: who drops, and what never fires (2026-11-15; tools/coop/coop_hooks.lua) | [docs/notes/coop.md](docs/notes/coop.md#co-op-join-who-drops-and-what-never-fires-2026-11-15-toolscoopcoop_hookslua) |
| Your crew: AI teammates (2026-11-07, night; mods/PvEDirector/Scripts/crew.lua) | [docs/notes/crew.md](docs/notes/crew.md#your-crew-ai-teammates-2026-11-07-night-modspvedirectorscriptscrewlua) |
| Hiring your crew, nametags (2026-11-07, late night; hire.lua, crew.lua) | [docs/notes/crew.md](docs/notes/crew.md#hiring-your-crew-nametags-2026-11-07-late-night-hirelua-crewlua) |
| Lobby crew hooks found (2026-11-07, 23:18; bridge/t_lobbychars.lua) | [docs/notes/crew.md](docs/notes/crew.md#lobby-crew-hooks-found-2026-11-07-2318-bridget_lobbycharslua) |
| Crew in the lobby: stands, slots, portraits, hiring page (2026-11-08, ~00:00; crewlobby.lua, hire.lua menu) | [docs/notes/crew.md](docs/notes/crew.md#crew-in-the-lobby-stands-slots-portraits-hiring-page-2026-11-08-0000-crewlobbylua-hirelua-menu) |
| Pod gun and ramming a rival (2026-11-08, ~13:00) | [docs/notes/rivals.md](docs/notes/rivals.md#pod-gun-and-ramming-a-rival-2026-11-08-1300) |
| Ship damage visuals / incapacitated state (2026-11-08, FIXED, see end of section) | [docs/notes/rivals.md](docs/notes/rivals.md#ship-damage-visuals--incapacitated-state-2026-11-08-fixed-see-end-of-section) |
| Manning a turret yourself; crew gunner owns the turrets (2026-11-08, gunseat.lua + crew.lua) | [docs/notes/rivals.md](docs/notes/rivals.md#manning-a-turret-yourself-crew-gunner-owns-the-turrets-2026-11-08-gunseatlua--crewlua) |
| Ship gunnery: variable rival aim, crew gunner by level (2026-11-08, rivals.lua gunAim + crew.lua gunnery) | [docs/notes/rivals.md](docs/notes/rivals.md#ship-gunnery-variable-rival-aim-crew-gunner-by-level-2026-11-08-rivalslua-gunaim--crewlua-gunnery) |
| Turret barrels: the gunner aims them, shells leave along them (2026-11-08, rivals.lua aimTurret + crew.lua) | [docs/notes/rivals.md](docs/notes/rivals.md#turret-barrels-the-gunner-aims-them-shells-leave-along-them-2026-11-08-rivalslua-aimturret--crewlua) |
| Public release build; no more hardcoded paths (2026-11-08, tools/release/) | [docs/notes/project.md](docs/notes/project.md#public-release-build-no-more-hardcoded-paths-2026-11-08-toolsrelease) |
| Bot-on-bot damage, armour, aiming walk speed, your gunner's arc (2026-11-08, pvepatch.c + main.lua + rivals.lua) | [docs/notes/weapons.md](docs/notes/weapons.md#bot-on-bot-damage-armour-aiming-walk-speed-your-gunners-arc-2026-11-08-pvepatchc--mainlua--rivalslua) |
| F3/F9 in the lobby, borderless fullscreen (2026-11-09) | [docs/notes/launcher.md](docs/notes/launcher.md#f3f9-in-the-lobby-borderless-fullscreen-2026-11-09) |
| Crew missing, boarding misses, wall spawn, stutter (2026-11-13; user report after the 11-09 runs) | [docs/notes/crew.md](docs/notes/crew.md#crew-missing-boarding-misses-wall-spawn-stutter-2026-11-13-user-report-after-the-11-09-runs) |
| Target switching, crew left behind at airlocks, stutter check (2026-11-13, evening; user report after a Navy Outpost raid) | [docs/notes/crew.md](docs/notes/crew.md#target-switching-crew-left-behind-at-airlocks-stutter-check-2026-11-13-evening-user-report-after-a-navy-outpost-raid) |
| Cover map and cover-first fighting (2026-11-13) | [docs/notes/ai.md](docs/notes/ai.md#cover-map-and-cover-first-fighting-2026-11-13) |
| Stutter found: PGOS friends refresh; mid-flight freeze: pilot names ran out (2026-11-13, ~19:30, live in the user's raid) | [docs/notes/performance.md](docs/notes/performance.md#stutter-found-pgos-friends-refresh-mid-flight-freeze-pilot-names-ran-out-2026-11-13-1930-live-in-the-users-raid) |
| Frame drops to ~50 fps: Lua heap leak + GC stalls, FIXED (2026-11-13, ~20:00-20:25) | [docs/notes/performance.md](docs/notes/performance.md#frame-drops-to-50-fps-lua-heap-leak--gc-stalls-fixed-2026-11-13-2000-2025) |
| Kill list, airlock crew, interiors from space, proportions (2026-11-13, ~20:30-20:55; user report) | [docs/notes/crew.md](docs/notes/crew.md#kill-list-airlock-crew-interiors-from-space-proportions-2026-11-13-2030-2055-user-report) |
| Crew worth their price (2026-11-13; hire.lua H.profile/H.maxHp, crew.lua, tuning.lua) | [docs/notes/crew.md](docs/notes/crew.md#crew-worth-their-price-2026-11-13-hirelua-hprofilehmaxhp-crewlua-tuninglua) |
| Gear follows your level (2026-11-13; rolls checked offline with lupa, in game 2026-11-15) | [docs/notes/raids.md](docs/notes/raids.md#gear-follows-your-level-2026-11-13-rolls-checked-offline-with-lupa-in-game-2026-11-15) |
| Share of women (2026-11-13) | [docs/notes/looks.md](docs/notes/looks.md#share-of-women-2026-11-13) |
| Plain wording (2026-11-13) | [docs/notes/project.md](docs/notes/project.md#plain-wording-2026-11-13) |
| Station NPCs spread out; live-like spawn counts (2026-11-14) | [docs/notes/ai.md](docs/notes/ai.md#station-npcs-spread-out-live-like-spawn-counts-2026-11-14) |
| Rivals scraping stations and docking inside hulls (2026-11-14; shipnav.lua, rivals.lua) | [docs/notes/rivals.md](docs/notes/rivals.md#rivals-scraping-stations-and-docking-inside-hulls-2026-11-14-shipnavlua-rivalslua) |
| Boarder corpse legs explode into spikes (seen 2026-11-14, fixed 2026-11-20, #10) | [docs/notes/looks.md](docs/notes/looks.md#boarder-corpse-legs-explode-into-spikes-seen-2026-11-14-fixed-2026-11-20-10) |
| Pod breach input lock (2026-11-14, fix untested) | [docs/notes/space.md](docs/notes/space.md#pod-breach-input-lock-2026-11-14-fix-untested) |
| Stray geometry floating in open space on Space_Solo_02 (user, 2026-11-14; airlocks of absent stations, fixed 2026-11-15) | [docs/notes/space.md](docs/notes/space.md#stray-geometry-floating-in-open-space-on-space_solo_02-user-2026-11-14-airlocks-of-absent-stations-fixed-2026-11-15) |
| Pod boarding rework (2026-11-14, tested) | [docs/notes/space.md](docs/notes/space.md#pod-boarding-rework-2026-11-14-tested) |
| Station fights end too fast; AI legs too fast (2026-11-14; arrival stagger tested 2026-11-16) | [docs/notes/ai.md](docs/notes/ai.md#station-fights-end-too-fast-ai-legs-too-fast-2026-11-14-arrival-stagger-tested-2026-11-16) |
| Crews and guards by station size (2026-11-14; guard counts tested 2026-11-16) | [docs/notes/ai.md](docs/notes/ai.md#crews-and-guards-by-station-size-2026-11-14-guard-counts-tested-2026-11-16) |
| Asleep guards at stations you haven't entered (2026-11-14) | [docs/notes/ai.md](docs/notes/ai.md#asleep-guards-at-stations-you-havent-entered-2026-11-14) |
| Ship stuck after undocking (2026-11-14) | [docs/notes/rivals.md](docs/notes/rivals.md#ship-stuck-after-undocking-2026-11-14) |
| Guards ignoring your fire while fighting through a wall (2026-11-14) | [docs/notes/ai.md](docs/notes/ai.md#guards-ignoring-your-fire-while-fighting-through-a-wall-2026-11-14) |
| Stash capped at 25 rows: the game's grid wraps past 256 cells (2026-11-14) | [docs/notes/raids.md](docs/notes/raids.md#stash-capped-at-25-rows-the-games-grid-wraps-past-256-cells-2026-11-14) |
| Rival crews dying in a heap at one airlock; rivals' edge over station guards (2026-11-14) | [docs/notes/rivals.md](docs/notes/rivals.md#rival-crews-dying-in-a-heap-at-one-airlock-rivals-edge-over-station-guards-2026-11-14) |
| Director per-frame cost: ships off the helm, calm bots, fewer engine reads (2026-11-17, tested) | [docs/notes/performance.md](docs/notes/performance.md#director-per-frame-cost-ships-off-the-helm-calm-bots-fewer-engine-reads-2026-11-17-tested) |
| Build 4 quick wins: looting stutter, far animation, hot reload (2026-11-17) | [docs/notes/performance.md](docs/notes/performance.md#build-4-quick-wins-looting-stutter-far-animation-hot-reload-2026-11-17) |
| Parking far-off guards, a cap on bodies awake, fps in the status line (2026-11-17, tested) | [docs/notes/performance.md](docs/notes/performance.md#parking-far-off-guards-a-cap-on-bodies-awake-fps-in-the-status-line-2026-11-17-tested) |
| Director frame cost: perception, garbage collector, far animation, stray sweep (2026-11-14, tested) | [docs/notes/performance.md](docs/notes/performance.md#director-frame-cost-perception-garbage-collector-far-animation-stray-sweep-2026-11-14-tested) |
| Baked cover never used inside Rebel Base; soldiers out of sight backpedal (2026-11-14; tested 2026-11-16) | [docs/notes/ai.md](docs/notes/ai.md#baked-cover-never-used-inside-rebel-base-soldiers-out-of-sight-backpedal-2026-11-14-tested-2026-11-16) |
| Fight hitches and garbage: stray sweep, turret swing hook, per-frame aim (2026-11-14; tested 2026-11-16) | [docs/notes/performance.md](docs/notes/performance.md#fight-hitches-and-garbage-stray-sweep-turret-swing-hook-per-frame-aim-2026-11-14-tested-2026-11-16) |
| Every baked cover spot "off limits": integer vs float cell keys (2026-11-14; tested 2026-11-16) | [docs/notes/ai.md](docs/notes/ai.md#every-baked-cover-spot-off-limits-integer-vs-float-cell-keys-2026-11-14-tested-2026-11-16) |
| Soldiers backpedalling instead of taking cover (2026-11-14) | [docs/notes/ai.md](docs/notes/ai.md#soldiers-backpedalling-instead-of-taking-cover-2026-11-14) |
| Cover a long walk away; melee soldiers swinging at nothing (2026-11-14) | [docs/notes/ai.md](docs/notes/ai.md#cover-a-long-walk-away-melee-soldiers-swinging-at-nothing-2026-11-14) |
| Stuck in a shaft after docking at Fortress by pod (2026-11-14) | [docs/notes/space.md](docs/notes/space.md#stuck-in-a-shaft-after-docking-at-fortress-by-pod-2026-11-14) |
| Missing prompts, salvage, objective sounds (2026-11-16) | [docs/notes/space.md](docs/notes/space.md#missing-prompts-salvage-objective-sounds-2026-11-16) |
| Crew gunner never shot stationary turrets (2026-11-16, tested; rivals.lua nodeTurretAlive) | [docs/notes/rivals.md](docs/notes/rivals.md#crew-gunner-never-shot-stationary-turrets-2026-11-16-tested-rivalslua-nodeturretalive) |
| French female voice free from the start (2026-11-16, tested; backend/nakama_standin.py) | [docs/notes/backend.md](docs/notes/backend.md#french-female-voice-free-from-the-start-2026-11-16-tested-backendnakama_standinpy) |
| A taken ship's key card (2026-11-21, #311; NOT tested in game) | [docs/notes/raids.md](docs/notes/raids.md#a-taken-ships-key-card-2026-11-21-311-not-tested-in-game) |
| No captain's key card at raid start (2026-11-16, tested; main.lua guardKeyCard) | [docs/notes/raids.md](docs/notes/raids.md#no-captains-key-card-at-raid-start-2026-11-16-tested-mainlua-guardkeycard) |
| Quit Game in the pause menu (2026-11-16, tested in a raid; mods/PvEDirector/Scripts/quit.lua) | [docs/notes/raids.md](docs/notes/raids.md#quit-game-in-the-pause-menu-2026-11-16-tested-in-a-raid-modspvedirectorscriptsquitlua) |
| Settings on the title screen and in the lobby (2026-11-21, issue #293; mods/PvEDirector/Scripts/gamesettings.lua) | [docs/notes/launcher.md](docs/notes/launcher.md#settings-on-the-title-screen-and-in-the-lobby-2026-11-21-issue-293-modspvedirectorscriptsgamesettingslua) |
| Offline guild: guild page and guild shop (2026-11-16, tested; mods/PvEDirector/Scripts/guild.lua, issue #68) | [docs/notes/backend.md](docs/notes/backend.md#offline-guild-guild-page-and-guild-shop-2026-11-16-tested-modspvedirectorscriptsguildlua-issue-68) |
| Offline guild: editing it (2026-11-16, tested; guild.lua) | [docs/notes/backend.md](docs/notes/backend.md#offline-guild-editing-it-2026-11-16-tested-guildlua) |
| Stuck in a loot window after rotating an item (2026-11-16, tested; invkeys.lua) | [docs/notes/raids.md](docs/notes/raids.md#stuck-in-a-loot-window-after-rotating-an-item-2026-11-16-tested-invkeyslua) |
| Your look and voice in raids (2026-11-16, tested; nakama_standin.py write_cosmetics, main.lua applyLoadout) | [docs/notes/looks.md](docs/notes/looks.md#your-look-and-voice-in-raids-2026-11-16-tested-nakama_standinpy-write_cosmetics-mainlua-applyloadout) |
| Pod breach into Fortress put you in a wall (2026-11-16, logic tested at the spot; rivals.lua podExitCheck) | [docs/notes/space.md](docs/notes/space.md#pod-breach-into-fortress-put-you-in-a-wall-2026-11-16-logic-tested-at-the-spot-rivalslua-podexitcheck) |
| Mouse stutter in the menu, loadout and market (2026-11-17, tested; main.lua lobby tick, patchFriendsRefresh) | [docs/notes/performance.md](docs/notes/performance.md#mouse-stutter-in-the-menu-loadout-and-market-2026-11-17-tested-mainlua-lobby-tick-patchfriendsrefresh) |
| Menu hitches after a raid and on the title screen (2026-11-17; main.lua lobby tick and menu helper, mappick.lua, lobbylabel.lua) | [docs/notes/performance.md](docs/notes/performance.md#menu-hitches-after-a-raid-and-on-the-title-screen-2026-11-17-mainlua-lobby-tick-and-menu-helper-mappicklua-lobbylabellua) |
| Player shots: no hit zones on the mod's soldiers (issue 123; pvepatch.c pve_hit_capsule, hitzones.lua, ai.lua tuneBody) | [docs/notes/weapons.md](docs/notes/weapons.md#player-shots-no-hit-zones-on-the-mods-soldiers-issue-123-pvepatchc-pve_hit_capsule-hitzoneslua-ailua-tunebody) |
| Airlock crash in UE4SS: IsValid() on a freed object (issue 53, build 6; pvepatch.c pve_alive, main.lua valid) | [docs/notes/crashes.md](docs/notes/crashes.md#airlock-crash-in-ue4ss-isvalid-on-a-freed-object-issue-53-build-6-pvepatchc-pve_alive-mainlua-valid) |
| Your shots at bots: armour, shotguns, meshes (2026-11-18; botdamage.lua, issue #123 follow up to the hit zones) | [docs/notes/weapons.md](docs/notes/weapons.md#your-shots-at-bots-armour-shotguns-meshes-2026-11-18-botdamagelua-issue-123-follow-up-to-the-hit-zones) |
| Crew gunner reach, swing and click (issue 88; rivals.lua GUNNER_*, crew.lua ORDER_CONE) | [docs/notes/crew.md](docs/notes/crew.md#crew-gunner-reach-swing-and-click-issue-88-rivalslua-gunner_-crewlua-order_cone) |
| F9 gun list: the rest of the guns (2026-11-17; debuggive.lua) | [docs/notes/raids.md](docs/notes/raids.md#f9-gun-list-the-rest-of-the-guns-2026-11-17-debuggivelua) |
| F9 bottomless mags (2026-11-18; debuggive.lua, debugactions.lua, main.lua) | [docs/notes/raids.md](docs/notes/raids.md#f9-bottomless-mags-2026-11-18-debuggivelua-debugactionslua-mainlua) |
| Bots animate at the display's rate (2026-11-17; main.lua trackTargets and animate) | [docs/notes/ai.md](docs/notes/ai.md#bots-animate-at-the-displays-rate-2026-11-17-mainlua-tracktargets-and-animate) |
| Crash on leaving a raid: the lobby world leaked through a rooted portrait (issue 133, builds 6-7; crewlobby.lua photoStep) | [docs/notes/crashes.md](docs/notes/crashes.md#crash-on-leaving-a-raid-the-lobby-world-leaked-through-a-rooted-portrait-issue-133-builds-6-7-crewlobbylua-photostep) |
| Salvage in the hold stayed behind a shut door (issue 134; main.lua relaySalvage) | [docs/notes/space.md](docs/notes/space.md#salvage-in-the-hold-stayed-behind-a-shut-door-issue-134-mainlua-relaysalvage) |
| Purging salvage while docked is refused (space.lua guardPurgeWhileDocked) | [docs/notes/space.md](docs/notes/space.md#purging-salvage-while-docked-is-refused-spacelua-guardpurgewhiledocked) |
| Linux / Steam Deck via Proton (issue 127; scripts/pvemode.py, linux/) | [docs/notes/linux.md](docs/notes/linux.md#linux--steam-deck-via-proton-issue-127-scriptspvemodepy-linux) |
| main.lua and its modules (refactor, 2026-11-17) | [docs/notes/project.md](docs/notes/project.md#mainlua-and-its-modules-refactor-2026-11-17) |
| Lua and launcher practices made into checks (2026-11-17) | [docs/notes/project.md](docs/notes/project.md#lua-and-launcher-practices-made-into-checks-2026-11-17) |
| rivals.lua and its modules (issue 149, 2026-11-17) | [docs/notes/project.md](docs/notes/project.md#rivalslua-and-its-modules-issue-149-2026-11-17) |
| Linux launcher window and Deck controls (issue 127, 2026-11-18; launcher.pyw IS_WIN, pvemode.desktop_entry) | [docs/notes/linux.md](docs/notes/linux.md#linux-launcher-window-and-deck-controls-issue-127-2026-11-18-launcherpyw-is_win-pvemodedesktop_entry) |
| Blueprint authority branches: bpbranch.py (issue 143, 2026-11-18; tools/offline-audit/bpbranch.py, kdis.py) | [docs/notes/engine.md](docs/notes/engine.md#blueprint-authority-branches-bpbranchpy-issue-143-2026-11-18-toolsoffline-auditbpbranchpy-kdispy) |
| Offline backend: coverage tally, tournaments, the gift box (issue 80, 2026-11-18; backend/nakama_standin.py) | [docs/notes/backend.md](docs/notes/backend.md#offline-backend-coverage-tally-tournaments-the-gift-box-issue-80-2026-11-18-backendnakama_standinpy) |
| Pod breach prompt (issue 77, 2026-11-18; rivalcombat.lua playerBoarding) | [docs/notes/space.md](docs/notes/space.md#pod-breach-prompt-issue-77-2026-11-18-rivalcombatlua-playerboarding) |
| Raid length from the launcher (issue 159, 2026-11-18; raidtime.lua, launcher "Raid length") | [docs/notes/launcher.md](docs/notes/launcher.md#raid-length-from-the-launcher-issue-159-2026-11-18-raidtimelua-launcher-raid-length) |
| Level props: fans, reels, ambience and sparks start offline (2026-11-18, issue #143) | [docs/notes/space.md](docs/notes/space.md#level-props-fans-reels-ambience-and-sparks-start-offline-2026-11-18-issue-143) |
| God mode: unlimited stamina (2026-11-18; debugactions.lua holdStamina, main.lua update) | [docs/notes/raids.md](docs/notes/raids.md#god-mode-unlimited-stamina-2026-11-18-debugactionslua-holdstamina-mainlua-update) |
| Blowtorch locks: the vault door could not be opened (2026-11-18; blowtorch.lua, BLOWTORCH.md; reported on Discord, no issue) | [docs/notes/weapons.md](docs/notes/weapons.md#blowtorch-locks-the-vault-door-could-not-be-opened-2026-11-18-blowtorchlua-blowtorchmd-reported-on-discord-no-issue) |
| Blowtorch: single bolt doors on the merchant ship and colony cruiser (2026-11-23; blowtorch.lua, BLOWTORCH.md) | [docs/notes/weapons.md](docs/notes/weapons.md#blowtorch-single-bolt-doors-on-the-merchant-ship-and-colony-cruiser-2026-11-23-blowtorchlua-blowtorchmd) |
| Raid conditions (issue 78, 2026-11-18; conditions.lua, config/raid_conditions.txt) | [docs/notes/raids.md](docs/notes/raids.md#raid-conditions-issue-78-2026-11-18-conditionslua-configraid_conditionstxt) |
| #143 leftovers: ship hum, pod hint, camera turrets, hold contracts (2026-11-18) | [docs/notes/space.md](docs/notes/space.md#143-leftovers-ship-hum-pod-hint-camera-turrets-hold-contracts-2026-11-18) |
| Space object explosions and sounds (2026-11-18, issue #15) | [docs/notes/space.md](docs/notes/space.md#space-object-explosions-and-sounds-2026-11-18-issue-15) |
| Civilians (issue 81, 2026-11-18; civilians.lua) | [docs/notes/ai.md](docs/notes/ai.md#civilians-issue-81-2026-11-18-civilianslua) |
| Bullet holes (2026-11-18; bulletholes.lua, docs/internals/BULLET_IMPACTS.md) | [docs/notes/weapons.md](docs/notes/weapons.md#bullet-holes-2026-11-18-bulletholeslua-docsinternalsbullet_impactsmd) |
| Co-op join: the login never creates a player (2026-11-18; native/pvetrace.dll, tools/profile/dump_image.py) | [docs/notes/coop.md](docs/notes/coop.md#co-op-join-the-login-never-creates-a-player-2026-11-18-nativepvetracedll-toolsprofiledump_imagepy) |
| Reading this exe (2026-11-18) | [docs/notes/engine.md](docs/notes/engine.md#reading-this-exe-2026-11-18) |
| Probing hazards that cost crashes (2026-11-18) | [docs/notes/engine.md](docs/notes/engine.md#probing-hazards-that-cost-crashes-2026-11-18) |
| Correction: the server DOES create a PlayerState (2026-11-18; live GameMode probe) | [docs/notes/coop.md](docs/notes/coop.md#correction-the-server-does-create-a-playerstate-2026-11-18-live-gamemode-probe) |
| Reading the bridge with the `lua` verb (2026-11-18) | [docs/notes/engine.md](docs/notes/engine.md#reading-the-bridge-with-the-lua-verb-2026-11-18) |
| Night two: the probe grew teeth, and one address fact that explains the dead ends (2026-11-18/19) | [docs/notes/coop.md](docs/notes/coop.md#night-two-the-probe-grew-teeth-and-one-address-fact-that-explains-the-dead-ends-2026-11-1819) |
| The address puzzle is solved: UE4SS's tostring() is not the UObject (2026-11-19) | [docs/notes/engine.md](docs/notes/engine.md#the-address-puzzle-is-solved-ue4sss-tostring-is-not-the-uobject-2026-11-19) |
| Bridge chunks must be one line (2026-11-19) | [docs/notes/engine.md](docs/notes/engine.md#bridge-chunks-must-be-one-line-2026-11-19) |
| Client PlayerController trace, with a real vtable this time (2026-11-19) | [docs/notes/coop.md](docs/notes/coop.md#client-playercontroller-trace-with-a-real-vtable-this-time-2026-11-19) |
| UNetDriver / PendingNetGame from Lua: reachable only while the join is live (2026-11-19) | [docs/notes/coop.md](docs/notes/coop.md#unetdriver--pendingnetgame-from-lua-reachable-only-while-the-join-is-live-2026-11-19) |
| One join window per client launch (2026-11-19) | [docs/notes/coop.md](docs/notes/coop.md#one-join-window-per-client-launch-2026-11-19) |
| Client RPC hooks fire; the connection is still unreachable from Lua (2026-11-19) | [docs/notes/coop.md](docs/notes/coop.md#client-rpc-hooks-fire-the-connection-is-still-unreachable-from-lua-2026-11-19) |
| Server side: the client goes silent, the server only cleans up (2026-11-19) | [docs/notes/coop.md](docs/notes/coop.md#server-side-the-client-goes-silent-the-server-only-cleans-up-2026-11-19) |
| Co-op join works: the host refused a PNAME that isn't Base64 (2026-11-19; native/vtprobe.c, PvEBridge `join`, #26) | [docs/notes/coop.md](docs/notes/coop.md#co-op-join-works-the-host-refused-a-pname-that-isnt-base64-2026-11-19-nativevtprobec-pvebridge-join-26) |
| Ship speed: a faster Rustbucket and a boost at the helm (#207, 2026-11-19; shipspeed.lua) | [docs/notes/rivals.md](docs/notes/rivals.md#ship-speed-a-faster-rustbucket-and-a-boost-at-the-helm-207-2026-11-19-shipspeedlua) |
| J and K in a raid (#209, 2026-11-19; invqol.lua raidHotkey) | [docs/notes/raids.md](docs/notes/raids.md#j-and-k-in-a-raid-209-2026-11-19-invqollua-raidhotkey) |
| Crew all wore the Baron Cap (#195, 2026-11-19; gear.lua helmetFor, hire.lua) | [docs/notes/crew.md](docs/notes/crew.md#crew-all-wore-the-baron-cap-195-2026-11-19-gearlua-helmetfor-hirelua) |
| Space gate time (2026-11-18; raidtime.lua, docs/internals/SPACE_GATE.md) | [docs/notes/raids.md](docs/notes/raids.md#space-gate-time-2026-11-18-raidtimelua-docsinternalsspace_gatemd) |
| Minefield raid condition (2026-11-19, no issue) | [docs/notes/raids.md](docs/notes/raids.md#minefield-raid-condition-2026-11-19-no-issue) |
| Crash after a turret dies in space (#191, 2026-11-20; rivals.lua nodeTurrets / nodeTurretAlive) | [docs/notes/crashes.md](docs/notes/crashes.md#crash-after-a-turret-dies-in-space-191-2026-11-20-rivalslua-nodeturrets--nodeturretalive) |
| Minimap: the space gate task (#223, 2026-11-20; minimap.lua stage, gateIn) | [docs/notes/space.md](docs/notes/space.md#minimap-the-space-gate-task-223-2026-11-20-minimaplua-stage-gatein) |
| Crew update failed on a hurt crewmate (#224, 2026-11-20; crew.lua, rivals.lua) | [docs/notes/crew.md](docs/notes/crew.md#crew-update-failed-on-a-hurt-crewmate-224-2026-11-20-crewlua-rivalslua) |
| The lobby flashed on every gear change (#233, 2026-11-20; lobbylabel.lua gearTick) | [docs/notes/looks.md](docs/notes/looks.md#the-lobby-flashed-on-every-gear-change-233-2026-11-20-lobbylabellua-geartick) |
| Hidden outfits: rows 57-60 (#229, 2026-11-20; outfits.lua, debugmenu.lua, stand-in FREE_COSMETICS) | [docs/notes/looks.md](docs/notes/looks.md#hidden-outfits-rows-57-60-229-2026-11-20-outfitslua-debugmenulua-stand-in-free_cosmetics) |
| Defusing station mines (#197 part 1, 2026-11-20; defuse.lua) | [docs/notes/space.md](docs/notes/space.md#defusing-station-mines-197-part-1-2026-11-20-defuselua) |
| Items stacked on top of each other in saves (#239, #240, 2026-11-20; nakama_standin.py repair_inventory) | [docs/notes/backend.md](docs/notes/backend.md#items-stacked-on-top-of-each-other-in-saves-239-240-2026-11-20-nakama_standinpy-repair_inventory) |
| Space mines defused from the helm (#197 part 2, 2026-11-20; defuse.lua) | [docs/notes/space.md](docs/notes/space.md#space-mines-defused-from-the-helm-197-part-2-2026-11-20-defuselua) |
| The mod's own pocket items landed on top of each other (#239, 2026-11-20; pockets.lua, loadout.lua, debuggive.lua) | [docs/notes/raids.md](docs/notes/raids.md#the-mods-own-pocket-items-landed-on-top-of-each-other-239-2026-11-20-pocketslua-loadoutlua-debuggivelua) |
| Rebel Base's terrain and stray pieces floating in space (#9, 2026-11-20; interiors.lua collect) | [docs/notes/space.md](docs/notes/space.md#rebel-bases-terrain-and-stray-pieces-floating-in-space-9-2026-11-20-interiorslua-collect) |
| Inventory grids keep stale cells (#249, 2026-11-20; invsync.lua, pockets.lua, stand-in repair) | [docs/notes/raids.md](docs/notes/raids.md#inventory-grids-keep-stale-cells-249-2026-11-20-invsynclua-pocketslua-stand-in-repair) |
| Places you board with a pod had no guards handling (#187, #42; 2026-11-20; rivals.lua pointsOfInterest) | [docs/notes/space.md](docs/notes/space.md#places-you-board-with-a-pod-had-no-guards-handling-187-42-2026-11-20-rivalslua-pointsofinterest) |
| Nuclear mines defused in place (#197 part 3, 2026-11-20; defuse.lua) | [docs/notes/space.md](docs/notes/space.md#nuclear-mines-defused-in-place-197-part-3-2026-11-20-defuselua) |
| Co-op joiner stuttered every 1-2 s (#254, 2026-11-20; raidtime.lua, main.lua pgos overlay) | [docs/notes/coop.md](docs/notes/coop.md#co-op-joiner-stuttered-every-1-2-s-254-2026-11-20-raidtimelua-mainlua-pgos-overlay) |
| Mine scans backed off (2026-11-20, #254 follow-up; defuse.lua) | [docs/notes/space.md](docs/notes/space.md#mine-scans-backed-off-2026-11-20-254-follow-up-defuselua) |
| A co-op joiner's minimap was an empty box (#214, 2026-11-20; main.lua space branch, minimap.lua known/homeInside) | [docs/notes/coop.md](docs/notes/coop.md#a-co-op-joiners-minimap-was-an-empty-box-214-2026-11-20-mainlua-space-branch-minimaplua-knownhomeinside) |
| The Blood Raider, and listing the pak without its key (#228, #230, #231; 2026-11-20; outfits.lua, female.lua) | [docs/notes/looks.md](docs/notes/looks.md#the-blood-raider-and-listing-the-pak-without-its-key-228-230-231-2026-11-20-outfitslua-femalelua) |
| Wrecks hold their dead, and sometimes survivors (#251, 2026-11-20; rivals.lua updateWreck, rivalbodies.lua materialize) | [docs/notes/rivals.md](docs/notes/rivals.md#wrecks-hold-their-dead-and-sometimes-survivors-251-2026-11-20-rivalslua-updatewreck-rivalbodieslua-materialize) |
| Nuclear mines towed to the hold (#197, the last part; 2026-11-20; defuse.lua tow, holdBlast) | [docs/notes/space.md](docs/notes/space.md#nuclear-mines-towed-to-the-hold-197-the-last-part-2026-11-20-defuselua-tow-holdblast) |
| A taken ship's turrets for your gunner; the interceptor walls (#70, 2026-11-20; rivalcombat.lua checkStolen, rivals.lua shipTurrets) | [docs/notes/rivals.md](docs/notes/rivals.md#a-taken-ships-turrets-for-your-gunner-the-interceptor-walls-70-2026-11-20-rivalcombatlua-checkstolen-rivalslua-shipturrets) |
| Ship repairs with the blowtorch (#70, 2026-11-20; blowtorch.lua repair, rivalcombat.lua pairInterior) | [docs/notes/rivals.md](docs/notes/rivals.md#ship-repairs-with-the-blowtorch-70-2026-11-20-blowtorchlua-repair-rivalcombatlua-pairinterior) |
| The slim installer zip (2026-11-20; tools/release/bootstrap.py, install.ps1, build_release.py write_installer) | [docs/notes/project.md](docs/notes/project.md#the-slim-installer-zip-2026-11-20-toolsreleasebootstrappy-installps1-build_releasepy-write_installer) |
| The defuse board: a safe start, one spare, a new look (#197, 2026-11-21; defuse.lua open, paint, tint, tick) | [docs/notes/space.md](docs/notes/space.md#the-defuse-board-a-safe-start-one-spare-a-new-look-197-2026-11-21-defuselua-open-paint-tint-tick) |
| Dismissed crew leave for good (#303, 2026-11-21; hire.lua dismiss) | [docs/notes/crew.md](docs/notes/crew.md#dismissed-crew-leave-for-good-303-2026-11-21-hirelua-dismiss) |
| Frame times in every tester's log (2026-11-21, #336; NOT run in game) | [docs/notes/performance.md](docs/notes/performance.md#frame-times-in-every-testers-log-2026-11-21-336-not-run-in-game) |
| Key reference (#389) | [docs/notes/project.md](docs/notes/project.md#key-reference-389) |
| Death screen (#331) | [docs/notes/raids.md](docs/notes/raids.md#death-screen-331) |
| Launcher SETTINGS page and presets (2026-11-21, #324; launcher tested headless, NOT in game) | [docs/notes/launcher.md](docs/notes/launcher.md#launcher-settings-page-and-presets-2026-11-21-324-launcher-tested-headless-not-in-game) |
| Bots beg and taunt (2026-11-21, #316 first pass; luacheck only, NOT tested in game) | [docs/notes/ai.md](docs/notes/ai.md#bots-beg-and-taunt-2026-11-21-316-first-pass-luacheck-only-not-tested-in-game) |
| Gate superstitions: Tick's two taps (#332, 2026-11-21, space gate) | [docs/notes/raids.md](docs/notes/raids.md#gate-superstitions-ticks-two-taps-332-2026-11-21-space-gate) |
| Bots reload and heal in cover, Chads push when you reload (2026-11-21, #314 first pass; luacheck only, NOT tested in game) | [docs/notes/ai.md](docs/notes/ai.md#bots-reload-and-heal-in-cover-chads-push-when-you-reload-2026-11-21-314-first-pass-luacheck-only-not-tested-in-game) |
| Build 23 report: guards frozen, lobby scans, recurring raid scans (2026-11-22; NOT run in game) | [docs/notes/performance.md](docs/notes/performance.md#build-23-report-guards-frozen-lobby-scans-recurring-raid-scans-2026-11-22-not-run-in-game) |
| Stash duplicated at a space-gate extraction (#370, 2026-11-22) | [docs/notes/backend.md](docs/notes/backend.md#stash-duplicated-at-a-space-gate-extraction-370-2026-11-22) |
| Lua hot paths: lobby scans, owner checks, one AI-start scan (2026-11-22; luacheck only, NOT tested in game) | [docs/notes/performance.md](docs/notes/performance.md#lua-hot-paths-lobby-scans-owner-checks-one-ai-start-scan-2026-11-22-luacheck-only-not-tested-in-game) |
| Stand-in robustness (2026-11-22, review of the backend) | [docs/notes/backend.md](docs/notes/backend.md#stand-in-robustness-2026-11-22-review-of-the-backend) |
| Lua structure: no module globals, lobby.lua, census.lua (2026-11-22; luacheck and greps only, NOT tested in game) | [docs/notes/project.md](docs/notes/project.md#lua-structure-no-module-globals-lobbylua-censuslua-2026-11-22-luacheck-and-greps-only-not-tested-in-game) |
| Station turret aim (#364, 2026-11-23) | [docs/notes/rivals.md](docs/notes/rivals.md#station-turret-aim-364-2026-11-23) |
| Quit from a raid keeps the raid's progress (#361, 2026-11-23) | [docs/notes/raids.md](docs/notes/raids.md#quit-from-a-raid-keeps-the-raids-progress-361-2026-11-23) |
| Forced extraction and quitting vs contract progress (#361 first pass, 2026-11-27, NOT tested in game) | [docs/notes/raids.md](docs/notes/raids.md#forced-extraction-and-quitting-vs-contract-progress-361-first-pass-2026-11-27-not-tested-in-game) |
| Crew kept per save, and Undo last raid restores it (2026-11-23, Discord report on build 24) | [docs/notes/backend.md](docs/notes/backend.md#crew-kept-per-save-and-undo-last-raid-restores-it-2026-11-23-discord-report-on-build-24) |
| Crew gear from your stash (#418, 2026-11-25; launcher Crew gear, saves.set_crew_gear, hire.lua kitOf, crew.lua) | [docs/notes/launcher.md](docs/notes/launcher.md#crew-gear-from-your-stash-418-2026-11-25-launcher-crew-gear-savesset_crew_gear-hirelua-kitof-crewlua) |
| Linux launch log, first Proton reports (#161, 2026-11-23) | [docs/notes/linux.md](docs/notes/linux.md#linux-launch-log-first-proton-reports-161-2026-11-23) |
| Mod keys off the game's voice lines (2026-11-24) | [docs/notes/project.md](docs/notes/project.md#mod-keys-off-the-games-voice-lines-2026-11-24) |
| Vendor stock (#384, 2026-11-24; vendors.lua, pvepatch.c pve_shop_add / pve_shop_price) | [docs/notes/raids.md](docs/notes/raids.md#vendor-stock-384-2026-11-24-vendorslua-pvepatchc-pve_shop_add--pve_shop_price) |
| K and J: ammo, ammo crates, equipment slots (#447, #448, #451, #452, 2026-11-24; invqol.lua) | [docs/notes/raids.md](docs/notes/raids.md#k-and-j-ammo-ammo-crates-equipment-slots-447-448-451-452-2026-11-24-invqollua) |
| Stash SORT veil (#468, 2026-11-24; invqol.lua veilOn/veilTick) | [docs/notes/raids.md](docs/notes/raids.md#stash-sort-veil-468-2026-11-24-invqollua-veilonveiltick) |
| Field of view (#328) | [docs/notes/raids.md](docs/notes/raids.md#field-of-view-328) |
| Once-a-second fight freeze: Lua garbage from the aim section (#336, 2026-11-25; NOT tested in game) | [docs/notes/performance.md](docs/notes/performance.md#once-a-second-fight-freeze-lua-garbage-from-the-aim-section-336-2026-11-25-not-tested-in-game) |
| rivalsUpdate hitch every ~5 s: step timing (#521, 2026-11-25; NOT tested in game) | [docs/notes/performance.md](docs/notes/performance.md#rivalsupdate-hitch-every-5-s-step-timing-521-2026-11-25-not-tested-in-game) |
| Co-op join to a host that doesn't answer (#532, 2026-11-26; tested in game) | [docs/notes/coop.md](docs/notes/coop.md#co-op-join-to-a-host-that-doesnt-answer-532-2026-11-26-tested-in-game) |
| Item display names (#538, 2026-11-26) | [docs/notes/raids.md](docs/notes/raids.md#item-display-names-538-2026-11-26) |
| The hitch every ~5 s was turretdamage's class lookup (#521, 2026-11-26; tested in game) | [docs/notes/performance.md](docs/notes/performance.md#the-hitch-every-5-s-was-turretdamages-class-lookup-521-2026-11-26-tested-in-game) |
| Lobby crash after a raid (#499): the raid summary's panel was owned by a widget (2026-11-26; fixed, tested in game) | [docs/notes/crashes.md](docs/notes/crashes.md#lobby-crash-after-a-raid-499-the-raid-summarys-panel-was-owned-by-a-widget-2026-11-26-fixed-tested-in-game) |
| Frame-time audit: how often things run (2026-11-25, from #521; NOT tested in game) | [docs/notes/performance.md](docs/notes/performance.md#frame-time-audit-how-often-things-run-2026-11-25-from-521-not-tested-in-game) |
| 40mm round explodes in your hands (#360, 2026-11-25; tested in game) | [docs/notes/weapons.md](docs/notes/weapons.md#40mm-round-explodes-in-your-hands-360-2026-11-25-tested-in-game) |
| 40mm launcher blast: direct hit, armour, fire (2026-11-25; tested in game, walking burst NOT understood) | [docs/notes/weapons.md](docs/notes/weapons.md#40mm-launcher-blast-direct-hit-armour-fire-2026-11-25-tested-in-game-walking-burst-not-understood) |
| Recoil as the weapon data says (2026-11-24, issue #371, redone 2026-11-25 on build 37) | [docs/notes/weapons.md](docs/notes/weapons.md#recoil-as-the-weapon-data-says-2026-11-24-issue-371-redone-2026-11-25-on-build-37) |
| Shotgun boom cut out by its own impact sounds (2026-11-24) | [docs/notes/weapons.md](docs/notes/weapons.md#shotgun-boom-cut-out-by-its-own-impact-sounds-2026-11-24) |
| Blowtorch: hits lost between bursts, and half the vanilla rate (2026-11-24) | [docs/notes/weapons.md](docs/notes/weapons.md#blowtorch-hits-lost-between-bursts-and-half-the-vanilla-rate-2026-11-24) |
| Ship turrets: damage and helm aim, 2026-11-21 and 22 (measured in game, offline, install .23) | [docs/notes/rivals.md](docs/notes/rivals.md#ship-turrets-damage-and-helm-aim-2026-11-21-and-22-measured-in-game-offline-install-23) |
| Sky seams in interiors (probed 2026-11-20, played to 2026-11-22; skyhide.lua) | [docs/notes/space.md](docs/notes/space.md#sky-seams-in-interiors-probed-2026-11-20-played-to-2026-11-22-skyhidelua) |
| Upstream ship fixes to overwrite after our work (2026-11-21) | [docs/notes/project.md](docs/notes/project.md#upstream-ship-fixes-to-overwrite-after-our-work-2026-11-21) |
| Boarders and the helm (#473, 2026-11-26, rivalbodies.lua breachSpots, bots.lua) | [docs/notes/ai.md](docs/notes/ai.md#boarders-and-the-helm-473-2026-11-26-rivalbodieslua-breachspots-botslua) |
| Raid hitches from players' frames: lines (#336, 2026-11-26; partly tested in game) | [docs/notes/performance.md](docs/notes/performance.md#raid-hitches-from-players-frames-lines-336-2026-11-26-partly-tested-in-game) |
| Stash size of an existing save (2026-11-27, #565; launcher tested headless, NOT in game) | [docs/notes/launcher.md](docs/notes/launcher.md#stash-size-of-an-existing-save-2026-11-27-565-launcher-tested-headless-not-in-game) |
| Raid summary blocked the lobby (2026-11-27, #567; NOT run in game) | [docs/notes/raids.md](docs/notes/raids.md#raid-summary-blocked-the-lobby-2026-11-27-567-not-run-in-game) |
| The game's own end screen gets the raid facts (2026-11-27, #485; first pass, NOT tested in game) | [docs/notes/raids.md](docs/notes/raids.md#the-games-own-end-screen-gets-the-raid-facts-2026-11-27-485-first-pass-not-tested-in-game) |
| Full crew: dismiss and "comes on raids" (#359, 2026-11-27; hire.lua, launcher Crew gear; NOT tested in game) | [docs/notes/launcher.md](docs/notes/launcher.md#full-crew-dismiss-and-comes-on-raids-359-2026-11-27-hirelua-launcher-crew-gear-not-tested-in-game) |
| Bots piling onto the first fight's bodies (2026-11-27, #557) | [docs/notes/ai.md](docs/notes/ai.md#bots-piling-onto-the-first-fights-bodies-2026-11-27-557) |
| Crash after a rival ship sinks (#584, 2026-11-27) | [docs/notes/crashes.md](docs/notes/crashes.md#crash-after-a-rival-ship-sinks-584-2026-11-27) |
| Location tiers (#579, 2026-11-28) | [docs/notes/raids.md](docs/notes/raids.md#location-tiers-579-2026-11-28) |
| Retake squads (#581, 2026-11-28) | [docs/notes/ai.md](docs/notes/ai.md#retake-squads-581-2026-11-28) |
| Handler briefings on the contracts page (#333 / #272 option 7, 2026-11-21) | [docs/notes/raids.md](docs/notes/raids.md#handler-briefings-on-the-contracts-page-333--272-option-7-2026-11-21) |
| Linux: the steamclient64 message box found in the exe (#161, 2026-11-29) | [docs/notes/linux.md](docs/notes/linux.md#linux-the-steamclient64-message-box-found-in-the-exe-161-2026-11-29) |
| Spawn grace for your ship in space (#559, 2026-11-29; NOT tested in game) | [docs/notes/rivals.md](docs/notes/rivals.md#spawn-grace-for-your-ship-in-space-559-2026-11-29-not-tested-in-game) |
| Bullet-hole material search made cheaper (2026-11-29; bulletholes.lua; NOT tested in game) | [docs/notes/weapons.md](docs/notes/weapons.md#bullet-hole-material-search-made-cheaper-2026-11-29-bulletholeslua-not-tested-in-game) |
| Far hits through cover, no gunshot (2026-12-01, #605, code reading only) | [docs/notes/weapons.md](docs/notes/weapons.md#far-hits-through-cover-no-gunshot-2026-12-01-605-code-reading-only) |
| MG42 sound flag and climb height switched on (2026-12-01, #509, #330) | [docs/notes/weapons.md](docs/notes/weapons.md#mg42-sound-flag-and-climb-height-switched-on-2026-12-01-509-330) |
| F9: spawn a chosen enemy type, freeze AI (2026-12-01, #609) | [docs/notes/raids.md](docs/notes/raids.md#f9-spawn-a-chosen-enemy-type-freeze-ai-2026-12-01-609) |
| Upscaling: TAAU, sharpen, render scale, motion blur (2026-12-05, #628; upscale.lua) | [docs/notes/performance.md](docs/notes/performance.md#upscaling-taau-sharpen-render-scale-motion-blur-2026-12-05-628-upscalelua) |
| Steady 30-60 ms raid hitches: kept object lists, turret classes from turrets (#336, 2026-12-05; tested in game) | [docs/notes/performance.md](docs/notes/performance.md#steady-30-60-ms-raid-hitches-kept-object-lists-turret-classes-from-turrets-336-2026-12-05-tested-in-game) |
| Loot found in a raid survives a crash (#663, 2026-12-08; tested in game) | [docs/notes/raids.md](docs/notes/raids.md#loot-found-in-a-raid-survives-a-crash-663-2026-12-08-tested-in-game) |
| Native census in Rust: skip FindAllOf when nothing changed (#664 phase 1, 2026-12-08; tested in game) | [docs/notes/performance.md](docs/notes/performance.md#native-census-in-rust-skip-findallof-when-nothing-changed-664-phase-1-2026-12-08-tested-in-game) |
| Fire extinguisher hull repair and a taken ship's key card (2026-11-25; tested in game 2026-12-09, see "Ship damage, repair and keeping a taken ship" below; all in this file) | [docs/notes/space.md](docs/notes/space.md#fire-extinguisher-hull-repair-and-a-taken-ships-key-card-2026-11-25-tested-in-game-2026-12-09-see-ship-damage-repair-and-keeping-a-taken-ship-below-all-in-this-file) |
| Taking over a wrecked ship: helm turret list, camera, extinguisher (2026-11-18, branch pod-and-breaching-fix) | [docs/notes/space.md](docs/notes/space.md#taking-over-a-wrecked-ship-helm-turret-list-camera-extinguisher-2026-11-18-branch-pod-and-breaching-fix) |
| Ship damage, repair and keeping a taken ship (2026-12-09; tested in game unless marked) | [docs/notes/space.md](docs/notes/space.md#ship-damage-repair-and-keeping-a-taken-ship-2026-12-09-tested-in-game-unless-marked) |
| Pod breach cinematic and the pod's own animation (2026-12-10; cinematic tested in game, rival pod animation not confirmed) | [docs/notes/space.md](docs/notes/space.md#pod-breach-cinematic-and-the-pods-own-animation-2026-12-10-cinematic-tested-in-game-rival-pod-animation-not-confirmed) |
