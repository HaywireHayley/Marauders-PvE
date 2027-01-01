# Performance log

Every frame-time and hitch investigation, in order. Summary and rules: [../internals/PERFORMANCE.md](../internals/PERFORMANCE.md).

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Stutter found: PGOS friends refresh; mid-flight freeze: pilot names ran out (2026-11-13, ~19:30, live in the user's raid)
- First clean measurement (game in front, no WoW/Roblox, 10 GB RAM free, ~85 fps): 10-13 frame gaps of 50-100 ms per
  10 s while the director tick stayed under 5 ms on almost every frame. Not memory, not our per-frame Lua.
- Cause: a hitch every 1.00 s exactly (~70 ms). External sampling (scratch hitchcatch/walk scripts, same approach as
  tools/profile/threadsample.py plus dbghelp StackWalk64 on the suspended game thread): during each gap the game
  thread blocks in steamclient64 IPC under GAME+0x9590xx (ISteamFriends vtable +0x18/+0x20/+0x30/+0x38/+0x40 =
  GetFriendCount/ByIndex/PersonaState/PersonaName/GamePlayed, "%llu" ids) = native
  SIGISGameInstanceNakama::GetAdditionalSteamFriendsPGOS (thunk 0xa4b760), called from Blueprint
  PgosFriendsPanel_FriendsView_WBP_C:StartGetFriends -> GetSteamFriends. A hook counted StartGetFriends 8x in 8 s,
  no PGOS success/failure callbacks. Driver: native looping FTimerManager timer, rate 1.0 s (InternalSetTimer 0x348fba0,
  handle at panel+0x408, bound at 0x15aa446/0x15b40d0 to 0x15a50d0). Not a named timer (K2_IsTimerActive false).
  The overlay lives on hidden in raids (and the menu), so it hitched everywhere; cost scales with Steam friend count.
- Fix (UNTESTED in game): pvepatch.c `pve_bp_stub_return(UFunction)` turns the BP StartGetFriends stub
  (18 bytes: 46 <ExecuteUbergraph> 1d <1259> 16 04 0b 53) into an immediate Return (bytes checked first); main.lua
  `patchFriendsRefresh` applies it per world. Offline the friends panel only says "social service unavailable".
  Built as native/pvepatch.new.dll (the running game locks pvepatch.dll): rename it over pvepatch.dll with the game
  closed. Verify: profile.txt gaps over 50 ms should drop to ~0 at rest.
- Freeze at 19:38:59 (game Not Responding, one core spinning, memory flat): game thread inside the director's
  ReceiveTick hook in an endless Lua loop. rivals.lua newMember did `repeat name = pick(PILOTS) until not used[name]`;
  PILOTS has 52 names, and this raid had 11 crews + 5 skirmish pairs = 21 crews (~52 people + ship watches). The 6th
  skirmish (SKIRMISH_MAX 6) could never get a name. Fixed: pick from the free names, else a numbered name (Vex2).
- Also seen, not looked into: the director's Lua heap grew 58 MB -> 1.2 GB in 9 minutes of flying (profile.txt
  "lua heap"), ~100 MB/min, with few collections. Turret swing hook ~3500 calls/s. Worth a look before long raids.

## Frame drops to ~50 fps: Lua heap leak + GC stalls, FIXED (2026-11-13, ~20:00-20:25)
- User's raid (19:52, nothing else open, ~85 fps average): the drops were single frames of 190-430 ms, and every one
  lined up with a Lua garbage collection (7 of 9 windows with a collection had a >100 ms gap; 0 of 19 without one).
  The director's heap grew ~10 MB/s in fights to 1.7 GB, and stayed at 2.2 GB in the lobby afterwards.
- Cause: a UE4SS leak. Every UFunction call with an out-parameter (LineTraceSingle's hit result, navmesh projection,
  random reachable point, GetActorBounds, the SweepHitResult of K2_SetActorLocation...) takes a registry reference
  (luaL_ref) to the out table and never releases it: +1 registry slot per call, fresh or reused table, through a full
  collection (bridge/t_reftest3.lua). Cover baking traces thousands of times a second, so every hit result (11
  sub-tables) ever made stayed live; a census (bridge/t_census.lua) showed 484 -> 1503 of them under R/[n] in 2 min.
  Each GC cycle had to mark all of it.
- Fix: outref.lua. `Out.call(obj, "Method", ...)` notes the registry free-list head (registry[3] in Lua 5.4.4, lauxlib
  `freelist`) and length, makes the call, then releases (exactly as luaL_unref) only the new slots holding one of the
  call's table arguments. All ~30 out-param call sites go through it (main.lua uses a global `Out`: it's at the
  200-locals limit). Verified: registry stays at 58 slots, ~48k refs released in 2 min of fighting; live heap 2-3 MB flat
  (was 7 -> 75 MB in the same test, 2 GB in a long raid).
- GC is also driven from the frame now (main.lua `gc`): incremental pause 200, stepmul 400, plus up to 1 ms of
  collectgarbage("step") per frame (3 ms while the heap is over 2x live). Longest single GC step now 1-2 ms (was
  100-430 ms). bridge/gc_gen switches to generational mode (testing only, untested).
- Less garbage: cover.lua reuses its trace argument tables and looks up the engine objects once; animate() keeps each
  bot's Mesh/CharacterMovement on the entry (reapDead clears them); trackTargets reads the foe's location only when it
  sets LastKnownPlayerPosition; the turret swing hook allocates nothing past ctx:get() (UE4SS itself still makes ~1 KB
  per hook call, ~1.5 MB/s in space with ~45 turrets; now plain garbage, not a leak).
- Profiler (bridge/profile_on) now also writes: MB allocated in director ticks vs between them (hooks) and per section,
  GC cycles / live size after the last cycle / time spent stepping / longest step, registry size and refs released.
  bridge/dir_eval.lua (profiler on only): the director runs it once in its own Lua state, result in dir_eval.out.
- Tests: bridge/gc_test2.sh (Spaceport, 8 provoked, flanking), gc_test3.sh (same + census at start/end). WoW was in front
  for all of them (5-45 fps), so no frame-time numbers from these; memory/GC numbers don't depend on that.
  NOT yet seen: a clean-fps raid with the fix (profile.txt "frame gaps over 100 ms" should stay ~0).
- Save/crew restored from backend/state.before-gc-test.json / crew.before-gc-test.lua; folder left online.
- One call site was missed (found 2026-11-15): crew.lua C.tags called ProjectWorldLocationToWidgetPosition (out param
  ScreenPosition) directly, every frame per crewmate on screen. Through Out.call now. Checked in game through the
  bridge, 1,000 calls each way: direct +1,000 registry slots, Out.call +1 (1,000 released).

## Director per-frame cost: ships off the helm, calm bots, fewer engine reads (2026-11-17, tested)
- rivals.lua R.frame: on foot (S.onFoot, set in R.update: your character is the pawn, not the helm, a turret seat or a
  pod), glideShips, fireControl and swingAimed run CFG.SHIP_FRAME_HZ_FOOT (15) times a second with the real time
  since the last pass (glides go by the clock; gunnery and swing scale by dt, capped at 0.25 s). Pods and boarding
  still run every frame. At the helm: every frame, as before.
- main.lua trackTargets: bots at peace (not fighting, in cover, investigating or running) run animate() and their aim
  upkeep at CFG.ANIM_PEACE_HZ (15) instead of ANIM_HZ (30); a change of what they should be doing is still caught at
  once. The two per-frame loops after reapDead no longer re-check valid(bot) and Health (reapDead just did, and
  nothing is freed mid-frame): four engine calls per bot per frame fewer. Parked bots are skipped in both.
- updateBots reads each bot's location once per update (o.updAt) for the perception list, Aux.parked and its own
  loop; it used to read it three times (each read is a new table).
- 2026-11-25 (perf/bot-anim-rate, frame-time audit): animate() ran at 60 Hz (120 above 120 fps) for every bot. Now
  CFG.ANIM_HZ 30 within ANIM_FAR of the camera, CFG.ANIM_HZ_FAR 15 past it (e.animFar); the fps measurement that only
  chose 60/120 is gone. Fighting aim upkeep (IsTargeting, K2_SetFocus, K2_GetActorLocation) runs at CFG.AIM_HZ 20
  (peace stays ANIM_PEACE_HZ 15; a change of want is still caught at once). reapDead runs at CFG.REAP_HZ 5, not every
  frame: safe because a dead pawn is destroyed ~3 s after death, so it's reaped well before it can be freed; a dead
  bot may get up to 0.2 s more animate/aim calls on its still-valid pawn. animate() writes only rates and targets
  (GlobalAnimRateScale, already smoothed by elapsed time; MaxWalkSpeed; crouch; montage play rate), no positions.
  Verified: luacheck only. NOT tested in game: look for smooth walk/run/crouch gaits and aim tracking, and bots
  leaving the list cleanly on death.
- Test: Space_Solo_01, Fortress, 14-16 guards and 8 crews, everyone's senses off (ai.lua PROFILES sight 1, hearing 0,
  from bridge/dir_eval.lua) so both runs are at peace; master's scripts vs this branch's, 120 s in the station.
  Per 10 s: rivals frame 554 -> 134 ms, aim 276 -> 233 ms, director total ~1000 -> ~550 ms, allocated 16.6 -> 11.3 MB.
  Frame rate unchanged on this PC (~76-80, not director-bound). Runs with fights aren't comparable: fights are
  random and fighting bots keep the full rate (cover alone went 34 -> 386 ms when 4 bots fought).
- Which stations have a docking node (and so a "station" in rivals' list) differs per run of the same map: test
  scripts should retry until the station they want is there.

## Build 4 quick wins: looting stutter, far animation, hot reload (2026-11-17)
- invkeys.lua menuWidget() ran FindAllOf("SIGIS_Exit_Widget_C") every 2 s while the inventory was open, until the pause
  menu had been opened once in that raid (44-101 ms each in bridge/profile.txt): a stutter while looting. Now it only
  looks once ExitMenu_Open's hook has run in this world (menuOpened, reset when the old world's widget is gone). The
  stuck-inventory check also needs the widget in the viewport (IsInViewport), not only flagged visible.
- Far animation (animDistance, ANIM_FAR): on by default; bridge/anim_far_off turns it off for testing (it used to need
  bridge/anim_far_on, so release never had it). In game: animSwitch counts in profile.txt, no errors, 14-16 bots.
- config/UE4SS-settings.ini EnableHotReloadSystem = 0: UE4SS 3.0.x reloads every mod on Ctrl+R, which is crouch +
  reload in a fight. Developers who want hot reload can set it back locally.

## Parking far-off guards, a cap on bodies awake, fps in the status line (2026-11-17, tested)
- Build 4 testers report 10-15 fps in raids. Found: every station you enter adds its guards (own NPCs adopted, plus
  top-ups to MIN_DEFENDERS) to raid.bots, and nothing ever put them back to sleep: updateBots even wakes any bot the
  game had put to sleep. After a few stations, dozens of guards far away kept their per-update AI, sized up every other
  body within PERCEIVE_RANGE (n^2), and ticked skeleton and movement every frame. Rival crews were fine (they go back to
  simulation 20 s after you leave).
- main.lua Aux.parked (main.lua and rivals.lua are both at Lua's 200-local limit, hence Aux / R fields): a guard or
  soldier at peace (not a rival, not your crew, not fighting, alerted or investigating) farther than CFG.PARK_RANGE
  (15000) from your on-foot character gets time dilation 0 (body and controller), movement and pose ticks off, and is
  skipped by updateBots, the perception candidate list and trackTargets' animate loop. Back within 85% of PARK_RANGE,
  or hurt, e.parked is cleared and updateBots' existing wake() branch (dilation < 1) brings it back.
- rivals.lua CFG.AWAKE_MAX (16), R.awakeCount(): a crew about to materialize in your station waits aboard (the same
  waitingRoom path as insideCap) while that many bodies are awake around you (parked and your crew don't count), and a
  station's top-ups stop at the cap ("N more guards wanted, room for M"). Both settings are in F3 > How many; 0 = off.
- The 10 s status line now has "parked N" and "fps N" (frames counted in onTick's aim step), so testers' last_game.log
  carries frame data without the profiler.
- Test (Space_Solo_01, MIN_DEFENDERS 14 and CREWS 8 set from bridge/dir_eval.lua, t.MaxFPS 0, god mode; teleport into
  Navy Outpost for 60 s, back aboard your ship for 120 s; master's scripts vs this branch's, same route):
  master 67-77 fps, director over 10 ms on 10-16 frames per 10 s; branch 89-96 fps, 0-3 frames over 10 ms, 12 of 14
  guards parked (the 2 still fighting stay awake). Back in Navy Outpost: parked 0, patrolling and fighting again, no
  Lua errors. Not measured: a slower PC, and a full raid of several stations (should gain more, as nothing piles up).
- Testing tips learned: splash PLAY doesn't always take its bound event from Lua (real click instead);
  Crew_LaunchToMatchBtn_SubWidget_C:BndEvt__Btn_Main_..._OnButtonPressedEvent__DelegateSignature() starts a raid from the
  bridge. A test raid appends to cover/<map>.txt (tracked): check it out again afterwards.

## Director frame cost: perception, garbage collector, far animation, stray sweep (2026-11-14, tested)

Follow-up to the Colony Cruiser numbers above (27 bots, ~20 fps with stutters):
- ai.lua AI.perceive: the target's velocity, facing, crouch and address are read once per body record (targetInfo), and
  the bot's own position and facing once per frame, instead of again for every check (each read is an engine call and
  garbage).
- main.lua gc.frame: incremental collection only starts once the heap is gc.START (1.25x) over the live size after the
  last cycle, instead of stepping every frame. The stepping went from ~2480 ms to ~360-500 ms per 10 s.
- main.lua trackTargets: bots that aren't fighting and are over ANIM_SLOW_FAR (4000) from the camera animate at
  ANIM_SLOW_HZ (10) instead of every frame. animate() reads crouch and targeting once.
- main.lua updateBots: the soldier's log name is built only when a line is logged.
- rivals.lua sweepStrays: one PLACED class per pass in rotation (~43 ms) instead of all of them (~100 ms).

Tested (Space_Alpha, Rebel Base, 8-11 bots, recording at the same time): 100-130 fps inside the station (88-92 at Moon
Base with 11 bots before, without recording); the user says it seemed good. Still there: a one-off hitch on entering a
station (worst frame 212 ms, the entry FindAllOf scans). Not yet tried with 20-27 bots.
- Station entry (issue #12, 2026-11-15; Space_Beta, teleported on foot into the Asteroid Mine, profiler on): the entry
  window had 9 FindAllOf (~480 ms): SIGISContractActor, SIGISLootSingleSpawner and RaidAINodeStart twice each (rivals.lua
  seedSpots and main.lua Aux.rescan scan the same classes within a second), RaidUseableAirLockComponent, and the two
  CFG.PLACED classes (placedDefenders). Worst director update 368 ms (rivals 286), interior show-all 148 ms.
  Now: Aux.findAll caches a class's FindAllOf for 3 s per world, used by Aux.scan and (as X.findAll) seedSpots; and
  placedDefenders takes the NodeBots spawn hook's list when it's on ("6 ... from the spawn hook"; the cross-check log
  had shown 6 = 6), FindAllOf only as the fallback. After: 4 scans (~195 ms), worst update 255 ms (rivals 177); same 6
  adopted, same 108 spread candidates, same marker counts. Left: the interior show-all (148-160 ms, I.frame shows
  every part at once by design: the airlock transfer covers it); when it lands in the same frame as the garrison update
  the frame is ~460 ms. Spreading the show over frames would trade that for a visible pop-in after a transfer.

## Fight hitches and garbage: stray sweep, turret swing hook, per-frame aim (2026-11-14; tested 2026-11-16)
Space_Solo_02 at Penal Colony and Moon Base, 17-21 bots. profile.txt showed a ~50 ms FindAllOf every stray sweep (a
steady hitch every few seconds). The Lua collector was stepping 0.5-2.4 s per 10 s, fed by the aim section (~31-34 MB per
10 s, 1.2-1.3 s of Lua) and by hook garbage between ticks (54-75 MB per 10 s, with ~50k turret swing hook calls).
- rivals.lua: placed NPCs come from a NotifyOnNewObject hook on /Script/RaidGame.RaidNodeBot (NodeBots, hookedPlaced).
  The stray sweep no longer calls FindAllOf; without the hook it falls back to the old one-class-per-sweep scan. The
  garrison sweep keeps its FindAllOf and logs "spawn hook knows N live placed NPC(s) in the box, FindAllOf found M
  unmanaged" as a cross-check.
- rivals.lua: the turret CameraRotation hooks come off after SWING_UNHOOK_AFTER (5) s with no turret aimed
  (swingHooksIdle, "turret swing hook(s) off"); aimTurret registers them again.
- main.lua: animate() and the aim upkeep (targeting pose, focus) run ANIM_HZ (30) times a second per bot instead of
  every frame; a change in what the bot should do applies at once. Hide/peek timing is still checked every frame.

- Tested (Space_Alpha raid, Rebel Base, god mode, 2 min fight with its guards, 2026-11-16, profile_on, 10 bots): frame gaps over 100 ms 0 in every 10 s window during the fight, worst 27-35 ms.
  GC stepping 56-82 ms per 10 s (was 0.5-2.4 s). Hook garbage 0.5 MB per 10 s (was 54-75 MB). Placed NPCs came from
  the spawn hook ("8 placed NPC(s) to adopt (from the spawn hook)"). Turret swing hook calls still ran at ~400 a
  second (was ~5000) with your own ship's turrets in the world.

## Mouse stutter in the menu, loadout and market (2026-11-17, tested; main.lua lobby tick, patchFriendsRefresh)
- bridge/profile.txt in the lobby: every 10 s window had exactly 10 frame gaps of 150 to 180 ms, one a second, while the
  frame rate between them was 120+. Raids had none. patchFriendsRefresh (the PGOS overlay's 1 s friends timer walking the
  Steam friends list, ~70 ms and up) was only applied from updateSpace, i.e. inside raids.
- Now the lobby tick applies it too, every 5 s while there is no raid (the stub is idempotent: the DLL checks the
  bytes), and logs "lobby: friends refresh stubbed" once. The overlay appears a few seconds after the menu, so the
  first seconds can still hitch.
- Tested by the reporter in the menu, loadout and market: no stutter.

## Menu hitches after a raid and on the title screen (2026-11-17; main.lua lobby tick and menu helper, mappick.lua, lobbylabel.lua)
- After a raid the menu hitched once a second again (150 ms). mappick.lua kept the widget paths of the old lobby
  (the START RAID label boxes, the map picker buttons) and looked each one up every check: a StaticFindObject of a path
  that no longer exists walks every object, ~15 ms apiece, ~10 paths. The list was not empty, so the new lobby's own
  widgets were never looked for either. Now lobbylabel.lua resets mappick's lists while a raid is on, and mappick's checks
  drop any path that has gone.
- The friends refresh stub keyed on `not raid.world`, which is only true until update() first runs in the menu; after a
  raid it never ran again. It now keys on the world: PveTickMenu is set once per world (its name has /Maps/MainMenu) and
  the stub is repeated every 5 s there, logged once per world, with a line if the function is not found.
- The title screen stuttered while the mouse moved: the voice lines (3 a frame) and other menu loads are 15 to 50 ms
  hitches. Voice.step now runs one a frame, and for the first 25 s of the menu only while the mouse is still for half a
  second (PveMenuBusy, APlayerController:GetMousePosition gives its numbers as out parameters that don't come back to Lua
  here, so it reads WidgetLayoutLibrary:GetMousePositionOnViewport, 5 microseconds). If the position can't be read nothing
  is held back, and a line says so. A raid started inside the 25 s still gets its voices.
- Log lines: "menu: mouse position read (x, y); ..." once per game start, "lobby: friends refresh stubbed" once per
  world.
- Checked: the title screen stutter was gone about 25 s in, when the startup loads finish. Not yet confirmed in game:
  the post raid hitch with the new mappick lists, and the mouse gating on the title screen.

## Frame times in every tester's log (2026-11-21, #336; NOT run in game)
Players report stutter that grows over a raid, but the status line only had an average fps (72-87 in a report where the
player felt stutter). main.lua's profiler wrapper now always runs a light mode (`light(tick)`): in a raid, every 10 s
one `frames:` line with the worst gap between frames, frames over 50/100/200 ms, the director's worst and average tick,
the four slowest `ppcall` sections (total and max ms), FindAllOf/FindFirstOf calls (count, ms, the two costliest
classes) and the Lua heap / gc cycles. FindAllOf and FindFirstOf are wrapped once at load for the counts (one
`os.clock` pair each); `bridge/profile_on` still swaps in the full profiler on top. `ppcall` now always times sections.
- raidtime.lua: the gate countdown searched every TextBlock every 3 s until it found its text, with no limit, so a raid
  without that text (no HUD countdown) searched all raid long. Now at most 20 searches, then a log line.
- Not verified: the cost of the light mode itself (expected well under 0.1 ms a frame), and the log line's format in game.

## Build 23 report: guards frozen, lobby scans, recurring raid scans (2026-11-22; NOT run in game)
From Taki's report (`MaraudersOffline-report-20261121-2335`, build 23: soldiers and guards stop moving, rival crews ignore them).
- `rivalbodies.lua:922` (garrison) and `:1180` (stray sweep) threw "attempt to compare number with UObject": a placed NPC's
  `Health` read back as an object (a stale or reused address from the spawn hook, most likely). One bad entry killed the
  whole pass, so the station's own guards were never taken over and stood still. Fix: `hpOf(b)`, a number or 0.
- The new `frames:` lines showed the lobby calling `FindFirstOf("MenuPlayerController_C")` every frame (x587 per 10 s,
  ~6.9 s of 10 s) and raids calling `FindFirstOf("World")` twice a second (~17 ms each, minefield.lua and spacefx.lua).
  New `cache.lua` keeps both while `valid()` and waits 2 s after a miss; guild, invqol, mappick and outfits use it.
- levelprops `hum` scanned every RaidSpaceshipInside (~70 ms) every 15 s for the whole raid: now backs off to 120 s.
- main.lua's mouse-position log line used %d on a float ("number has no integer representation").
- Seen but not changed: a MineStaticActor_C scan (~70 ms) about once a minute in `defuse`; the game itself ran at a
  steady 30 fps late in the raid with the director at ~3 ms a frame.

## Lua hot paths: lobby scans, owner checks, one AI-start scan (2026-11-22; luacheck only, NOT tested in game)
- main.lua lobby stash grid: the `FindAllOf("InventoryContainerWidget")` (30-45 ms) ran every 2 s while the stash
  menu wasn't built. Now a miss doubles the wait (2 s up to 10 s; `raid.stashGridAt`/`stashGridWait`), and
  `GetFullName` is read once per candidate. No cheap "stash menu open" signal was used: the grid can be resized up to
  10 s late after opening the stash for the first time in a lobby.
- main.lua lobby stand: `FindAllOf("MM_PlayerChar_C")` every 3 s while `Female.playerDue()`; the stand is now kept in
  `raid.lobbyStand` and looked for again only once `valid()` fails (it dressed every matching stand before; there is one).
- invqol.lua `Q.tick`: `valid(ticker)` instead of `IsValid()`, and the class/world lookup is done once per ticker address.
- minimap.lua (home airlocks/helms) and rivals.lua (station airlock owner name, docking node class): the component's
  owner is checked with `valid()` before `GetAddress`/`GetFName`/`GetClass`.
- rivals.lua: `FindAllOf("RaidAINodeStart")` ran once per interior in the station survey and in `pointsOfInterest`;
  now one scan (`aiStarts()`) per call, filtered per interior.
- gamesettings/guild/invqol/lobbylabel/invkeys path lookups use the director's `valid()` (lobbylabel's ctx now gets it).
- Skipped: main.lua's `Default__GameplayStatics` at the time-dilation and controller lookups. `lib()` is not cached
  (it is `StaticFindObject` itself) and is defined below those lines, so it would change nothing.
- To check in game: the lobby `frames:` lines in last_game.log (no 30-45 ms spikes every 2 s), the stash grid's rows
  after opening the stash, the lobby character's outfit, the minimap's home ship, rival crews on space maps.

## Once-a-second fight freeze: Lua garbage from the aim section (#336, 2026-11-25; NOT tested in game)
- Player report 2026-11-24: 47 of 145 ten-second windows in raids had a 100-230 ms frame gap about once a second
  ("over 50/100/200 ms: 10/10/0"), with "director worst" matching it and no timed section over 12 ms. The gc cycle count
  in those windows (7-9 per 10 s, heap 14-18 MB) matches the freezes: the collector's atomic phase walks every
  finalizable UE4SS wrapper (see the GC notes above). Calm windows (lobby, 5 MB) had none.
- The aim section (bots.lua animate, ~30 times a second per bot) made most of it: GetVelocity and K2_GetActorLocation
  tables and a GetAnimInstance wrapper every call, and GetCurrentActiveMontage while moving.
- Now pvepatch.c pve_bot_read(bot, mesh, offsets) returns velocity, location and the anim instance address as
  integers. Offsets come from reflection once (ForEachProperty + GetOffset_Internal: Actor.RootComponent,
  SceneComponent.ComponentVelocity / RelativeLocation, SkeletalMeshComponent.AnimScriptInstance). The anim wrapper is
  kept per bot until its address changes; the montage is asked for only when the rate moved or every 0.25 s. Log:
  "aim: native bot reads on" (off: the old UE4SS reads). To check in game: the frames line's gc count and 100 ms gaps in
  a fight with 10+ bots, before and after.

## rivalsUpdate hitch every ~5 s: step timing (#521, 2026-11-25; NOT tested in game)
- Player report 20261125-2320 (build 38, merchant/fortress space map): from 02:52 to the end of the raid nearly every
  10 s line had "over 200 ms: 2" with rivalsUpdate max 230-270 ms, often with "scans 0", so not a timed FindAllOf.
  Same in a station, on your ship or in space; crews docked 1-2, travel 1-2, wreck 8. gc 5-9 per 10 s.
- R.update now times each step (mark() in rivals.lua) and a frame over 100 ms logs "[rivals] slow update N ms: <top 5
  steps>" at most every 30 s; crews are grouped by state ("crew:wreck"). A GC pause lands in whichever step runs, so the
  same step every time = that step; a different one each time = the collector (see the #336 aim section above).
- R.update runs every CFG.UPDATE_SECONDS (0.5 s, main.lua), not per frame, so the 5 s hitch is 1 call in 10. Audit of
  its steps: only femaleShare (a small file read) is on an exact 5 s timer; sweepStrays (8 s) is the only timed
  FindAllOf. Now on 1 s via due(): simClashes (dt since its own last run), roamGuards, routGuards, keepDefendersArmed,
  keepShipMoving (it already waits 2 s itself) and damageFxStep (turretdamage.update was already 1 s). Left at 0.5 s:
  playerPlace, checkStolen, rescueFromVoid (boarding) and the crews. Kills.update stays: it reads the game's
  InMatchStats diff right after the crews' deaths, and allocates a table per entry (worth a cheaper read later).

## The hitch every ~5 s was turretdamage's class lookup (#521, 2026-11-26; tested in game)
- Build 39's step timing named damageFx (98 % of every slow rivals update, 146-320 ms). Timed from the bridge on
  Space_Delta: StaticFindObject of the 10 turret classes took 140 ms with 5 of them unloaded. A missing object's
  lookup falls back to a search of every object (~28 ms each), and turretdamage.update's CDO check did all 10 every
  5 s (since #513, build 38).
- Now a found class is kept (checked with valid()), and at most one missing class is looked up per pass, in turn.
  Tested, same save and map, before -> after: frames over 100 ms per 10 s 1-2 -> 0, worst gap 155-161 -> 38-66 ms,
  rivalsUpdate max ~150 -> ~30 ms. The first update of a raid still takes ~190 ms (under the raid start).
- Rule: never StaticFindObject something that may not be loaded on a timer; keep what you found.

## Frame-time audit: how often things run (2026-11-25, from #521; NOT tested in game)
- onTick runs every frame (MainPlayerController_C / MM_CoreMissions_C ReceiveTick); update() every 0.5 s; interaction
  checks every 0.1 s. Read-only audit of every per-frame, per-tick and per-shot path, by what a player could notice.
- Fixed in perf/polling-throttles: minimap gates() FindAllOf (the ~75 ms every ~20 s) backs off to 2 min after 3
  empty looks; debug menu buttons share one FindFirstOf("PlayerController") per second (was ~11 per menu refresh,
  ~800 ms); bullet-hole material FindAllOf stops after 5 scans; hire's bridge/crew_cmd file every 2 s (was 0.5 s);
  key card inventory FindAllOf backs off to 20 s after 3 misses (cardForShip still looks at once). Launchers per-shot
  hook: PR #525. Rivals update steps: #521.
- Left, ranked (bigger, or they change what players see): bot animate at ANIM_HZ 60-120 per bot (main.lua:32) and aim
  upkeep while fighting; bullet holes poll ~500 pool flags every 0.1 s (could follow the shot hooks); two per-shot
  hooks on ServerMultiSimulateWeaponFire (main.lua, recoil.lua) to merge, gunshot radius per weapon cached, bot noise
  per shooter capped; valid()/pve_bot_read do a VirtualQuery per object (cache the region in C); InvQol widget reads
  every lobby frame; invsync's full check on every lobby left-click release; cover baking 2 ms a frame; BotDamage.frame
  gun class string every frame; female.lua's SetSkeletalMesh hook builds a class string per mesh; minimap/census
  survey every 5 s until found; bridge polling (0.25 s Lua, 0.2 s native thread).

## Raid hitches from players' frames: lines (#336, 2026-11-26; partly tested in game)
- Read the `frames:` lines in nine player report zips (builds 38-40) and profiled a Space_Delta raid. Ranked by what a
  player feels: (1) rivals `newMap` 0.3-6.8 s once a raid, ~2 s AFTER the loading screen lifted (the looks catalog loads
  every head/body the lobby preload hadn't reached: a quick START RAID; then the station survey); (2) rivals `roamGuards`
  150-220 ms every few seconds inside a station (growSpots ran from roamGuards and every spreadPoint, navmesh queries
  with no budget, forever when a pool couldn't fill); (3) FindFirstOf MainPlayerController_C / the game instance,
  30-60 ms each, several a minute.
- Fixes: launch.lua's veil also waits for `raid.rivalsUp` (set in space.lua after the first Rivals.update; joiners don't
  wait; VEIL_MAX still caps it). growSpots runs at most every 0.25 s per station and stops after 24 misses in a row once
  seeded. cache.lua `raidPc()` / `gameInstance()` replace the direct finds (defuse F/R key, invqol K/J in raids,
  key-card captain name, debuggive, missions).
- Tested in game: quick START RAID, `newMap 6526` ran and "aboard after 28s" was logged right after it (the freeze is
  under the loading screen now); frames afterwards worst gap 36 ms. NOT tested: the roamGuards budget inside a station
  (no walk into a station this run), the cached controller in co-op.
- Left: invsync up to ~1 s per check in the lobby (players' logs), blowtorch's RaidLockedDoor FindAllOf every 30 s
  (~80 ms), mine and ship-interior FindAllOfs (bounded, but each ~50-70 ms), garrisonStation ~120 ms on entering a station.
- 2026-11-27, invsync (PR after #550): the stale-cell check walked every cell of every shown grid in one frame (424
  cells in the lobby, each read through UE4SS): up to ~1 s (invsync max 987 ms in players' logs). It now walks a 2 ms
  slice a frame (`InventorySlots[i]` returns the slot itself: no `:get()`), and since the inventory may change between
  slices, it re-reads the truth once before clearing a cell that looks stale. Tested in the lobby: invsync max 2-4 ms a
  frame over several minutes, no errors. NOT tested: an actual stale cell being cleared (the test save had no items).
- 2026-11-29, stutter pass before the release (perf/stutter-pass, refs #514 #369; NOT tested in game): read the
  director's FindAllOf/FindFirstOf call sites. Almost all are already throttled, backed off or cached. Changed: invqol's
  raid K/J (`raidInventory`) tried a `FindAllOf("MainPlayerController_C")` (30-60 ms) on every press; it now asks
  `cache.raidPc()` first and scans only if that isn't the local controller (co-op). Left alone: bulletholes'
  MaterialInstanceConstant scan (up to 5 tries, 30 s apart, ~300 ms each: the 327 ms in #514's log), cover baking at
  1 ms a frame, endscreen polling two class names once a second for up to 8 s, rivalsUpdate spikes. Nothing found in
  the Lua that explains #514's 54 s gap (the director's worst section was under 1 s) or #369's loot-menu freeze.

## Upscaling: TAAU, sharpen, render scale, motion blur (2026-12-05, #628; upscale.lua)
- Game defaults read live (UE 4.26, lobby): r.ScreenPercentage 100 (sg.ResolutionQuality 100), r.DefaultFeature.AntiAliasing 2
  (TAA), r.PostProcessAAQuality 4, r.TemporalAA.Upsampling 0, r.TemporalAA.Algorithm 0, r.Tonemapper.Sharpen 0,
  r.TemporalAACurrentFrameWeight 0.04, r.TemporalAASamples 8, r.Upscale.Quality 3, r.MotionBlurQuality 4.
  `KismetSystemLibrary:GetConsoleVariableFloatValue(name)` reads any cvar from Lua.
- Compared in game (Space_Alpha ship interior, 1600x900, screenshots): 67 % with the game's spatial upscale left speckles
  on thin highlights; 67 % + TAAU was clean; Sharpen 0.8 visibly crisped native 100 %. FPS ~88 either way on this PC
  (frame-limited), so the 67 % gain wasn't measured.
- upscale.lua sets them from features.lua (TAAU 1, SHARPEN 0.5, RENDER_SCALE 0 = the game's slider, MOTION_BLUR 1) once
  a second, changes only, from the director's onTick (title screen, lobby and raids). Console-set values outrank the
  game's own settings and survive map travel (verified). Setting one back to the game's own sends the value read before
  the first change (verified for all four). RENDER_SCALE > 0 overrides the game's slider until a restart.
- Testing hook: bridge/menu_toggle "set Features:<KEY> <value>" (ids are "<tab>:<key>").
- The game renders with D3D11 (d3d11.dll loaded, no D3D12) and ships no DLSS, FSR or XeSS plugin.
- OptiScaler 0.9.5 (2026-12-05, installed as dxgi.dll beside UE4SS's dwmapi.dll, offline folder): it loads and its menu
  (Insert) opens, but it says to pick DLSS or XeSS in the game's options first: it only swaps an upscaler the game
  already feeds, and there is none (nvngx_dlss missing, no FSR hooks). Frame generation needs DX12 or an upscaler input.
  All it adds here is an FPS limit, mipmap bias and forced anisotropic filtering. Not useful; no FSR/XeSS for this game.
- ReShade 6.8.0 + SweetFX CAS.fx (same day, dxgi.dll): loads alongside UE4SS, compiles CAS, works in raids. CAS 1.0 is
  a subtler sharpen than r.Tonemapper.Sharpen 0.8 (screenshot comparison, ship interior); nothing it does for sharpness
  that the built-in setting doesn't. Fine for players who want ReShade's other filters; it takes the dxgi.dll slot, so
  it can't share it with OptiScaler.
- DirectX 12 (same day): the exe has D3D12RHI; `-dx12` (launch-offline.ps1 forwards args) loads d3d12.dll + D3D12Core.dll
  and renders title, lobby and raid. stat unit, same spot in the ship: DX11 frame/GPU 11.17/11.20 ms, draw 5.04, RHIT
  3.02; DX12 11.15/11.16, draw 4.14, RHIT 2.51 (GPU-bound PC, same FPS). Long-play stutter (PSO compiles) untested;
  launcher option tracked in #648. OptiScaler on DX12: same "select DLSS or XeSS" message, FG inputs need the game's
  upscaler, so nothing gained.
- Launcher "DirectX 12 (experimental)" box (#648, Windows only): config/renderer.txt "dx12" -> launch-offline.ps1 adds
  -dx12. Verified: dx12 -> "Started: -nosplash -dx12", D3D12Core.dll loaded, menu up; dx11 -> no -dx12.
- Frame hitches, DX11 vs DX12 vs Special K (2026-12-05, Space_Alpha ship interior, idle 120 s after a 15 s settle,
  FRAME_LOG lines): DX11 worst gaps 33-61 ms, 1 over 50 ms in most 10 s windows, one 1.7 s engine stall; DX12 the same
  pattern (50-114 ms, one 0.9 s stall; its first window had a 3.9 s director stall in rivalsUpdate as the raid
  settled); Special K 26.10.10 (local dxgi.dll, 80 fps limiter: held 800 frames/10 s) the same (52-114 ms, one 1.4 s
  stall). None of the three changes them. Almost every 40-60 ms gap is the director's own worst tick: one FindAllOf
  scan (RaidSpaceshipInside, MineStaticActor_C, Base_Broken_OneShots_Parent_C, MA_RotatingParent_Simple_C: 43-50 ms
  each, about every 10-20 s) or rivalsUpdate (26-32 ms). That is the #336 micro-stutter: fix it in Lua (cache or
  NotifyOnNewObject instead of re-scanning), not with an injector. Special K not recommended for this.
- Not tried: r.TemporalAA.Algorithm 1 (Gen5 TAA).

## Steady 30-60 ms raid hitches: kept object lists, turret classes from turrets (#336, 2026-12-05; tested in game)
- Found with the FRAME_LOG lines while testing #628 (same on DX11, DX12 and Special K, so not rendering): almost every
  10 s window had one 40-60 ms frame, the director's worst tick. Two causes:
  (1) object scans: FindAllOf RaidSpaceshipInside (levelprops hum, space homeInterior, rivalcombat, launch, and
  census.lua's FRESH rescans from minimap/rivals), MineStaticActor_C and Small_/Nuclear_NodeMine_C (defuse, missions):
  43-50 ms each, every 10-20 s;
  (2) rivals `damageFx` 22-28 ms every 5 s: turretdamage.lua's reload check looked one turret class up by name with
  StaticFindObject, which searches every object when the class isn't loaded (and unused classes stay unloaded).
- Fix (1): census.lua WATCH: RaidSpaceshipInside, RaidSubNodeActor (space mines + turrets) and RaidRepActor (station
  mines) are scanned once per world, then kept current by NotifyOnNewObject; all() never rescans them. Callers moved to
  Census.all / Census.of(parent, cls) (class name filter, cached per object).
  NotifyOnNewObject needs the class loaded when it's registered: a Blueprint path for a class not loaded yet
  (SubNodeActorMine_C) registered fine but never fired (0 of 30); native classes always work and catch Blueprint
  subclasses (verified across two map loads: notified = FindAllOf counts, 1/1 interiors, 31/31 sub-nodes, 5/5 rep actors).
- Fix (2): the reload check takes each class from the turrets on your ship and the rivals' ships (GetClass, every 5 s)
  and checks its default there; no lookups by name after the first-seconds LoadAsset pass.
- Measured (Space_Alpha ship interior, idle 120 s after a 15 s settle): before, worst gaps 33-61 ms, 7 of 12 windows
  over 50 ms, director worst 45-60 ms; after both fixes, worst gaps 17-22 ms, 1 of 12 windows over 50 ms (51 ms, not the
  director), director worst 10-14 ms. Turret damage still set all 10 kinds ("class set again after a reload" seen),
  engine hum and level props started, no Lua errors.
- Not tested: a mine actually defused or a Destroy contract on a mine after this change (lists come from the new path),
  boarding a rival's interior (should be appended by the notify), co-op joiners. Left as is: levelprops' two one-time
  passes (three ~45 ms scans at 4 s and 30 s into a raid) and rivals newMap at raid start.

## Native census in Rust: skip FindAllOf when nothing changed (#664 phase 1, 2026-12-08; tested in game)
- native/pvefast (Rust, cdylib, x86_64-pc-windows-gnu; `native/build.sh pvefast`) exports pve_count(class FName
  comparison index) -> count, fingerprint: walks GUObjectArray directly (same RVA/layout as pvepatch.c), class chain
  through UStruct.SuperStruct @0x40, leaving out pending-kill/unreachable objects, class defaults and templates
  (RF_ClassDefaultObject|RF_ArchetypeObject, and anything whose outer chain is one). Lua stack poked directly as
  pvepatch.c does (UE4SS exports no Lua API; Lua can't make an object from an address, so only counts come back).
- Parity (menu, 10 classes incl. Actor 4413, UserWidget 3612, StaticMeshComponent 4390, SceneComponent 4849): native
  = FindAllOf for all. StaticMeshComponent was 4595 before templates were left out. Native ~3-5 ms, FindAllOf 20-26 ms.
- census.lua: refresh() skips the scan when the count is 0 or the fingerprint equals the kept list's; any(cls) is false
  only for a native 0. The first non-empty scan of each class is checked against FindAllOf (mismatch: native off for it,
  logged). levelprops uses Census.refresh; the PgosOverlay lookups (main.lua x2, hire.lua) are guarded with any().
- In game: Space_Alpha level props scanned once per class instead of twice (pass 2 skipped, ~120 ms saved at raid
  start, 44 props started as before, no mismatch logged); lobby scans per 10 s 330-640 ms -> ~50 ms once settled
  (PgosOverlay lookup x5-x10 per 10 s -> found once and kept). Not tested: combat, co-op, Linux/Proton.

## Raid load: where the wait goes, and what changed (2026-12-10; NOT tested in game)
- Measured (bridge/profile.txt, the 21:12:31 and 21:26:34 windows, the two raid starts of that session): worst frame gaps 3975 and 5089 ms,
  fps 16 and 27 in those windows, every other raid window 100 fps or more (413 of 418 raid windows at 130 or more, against the 144 cap in
  GameUserSettings.ini; vsync off). The time is not the frame loop: sections ms in the two windows were rivalsUpdate 3394 and 5134 (max 3329
  and 5080, the first Rivals.update of the map), invsync 1137 and 978 (max 1133 and 974), interiors 281 and 275, defuse 57 and 55, gatetext
  108 and 110. These run under the black loading screen (launch.lua waits for raid.rivalsUp), so they lengthen the load and freeze its bar,
  they are not stutter in play.
- Measured: the same windows hold about 25 FindAllOf scans of 40 to 150 ms each (about 2.2 s). Eleven of them repeat a class another module
  had just scanned: LevelStreamingVolume x3, RaidAINodeStart x2, SIGISContractActor x2, RaidUseableAirLockComponent x2,
  SIGISLootSingleSpawner x2, RaidFrigateStationDock x2, SIGISInventoryComponent x2, RecastNavMesh x2, NavMeshBoundsVolume x2.
- Measured: invsync max was also 943 ms at 22:24:46, the first time the inventory was opened, and 316 ms at 21:24:00. Cause, from the
  code and the numbers together (the per object cost is NOT measured): invsync's find() listed every SIGISInventoryComponent (every loot
  container and every character has one) and called GetOwner on each, and the lobby's mouse cursor stays up under the raid's loading
  screen, so the search ran there too.
- CHANGED, all NOT tested in game:
  - invsync.lua: does nothing while the raid's loading screen is up (main.lua passes `loading`), and takes your inventory from the
    controller (K2_GetComponentsByClass, as player.lua does) instead of listing every inventory component; the old scan stays as the
    fallback for the lobby's widget ticker. Expect no 900 ms invsync max at raid start or at the first inventory open.
  - Direct FindAllOf calls for classes the census already keeps now go through Census.refresh (a scan only when the native count says the
    set changed): interiors.lua (LevelStreamingVolume, RaidFrigateStationDock), playareas.lua (LevelStreamingVolume), bots.lua and
    civilians.lua (RaidAINodeStart), missions.lua (SIGISContractActor), loadout.lua (SIGISLootSingleSpawner), space.lua (SIGISInventoryComponent,
    RecastNavMesh, NavMeshBoundsVolume), main.lua navMesh (RecastNavMesh). Expect fewer FindAllOf lines in the raid start windows of
    profile.txt; without the native DLL they scan as before.
  - fastload.lua, feature FAST_LOAD (1 = on, F10 > Features): raises s.AsyncLoadingTimeLimit, s.LevelStreamingActorsUpdateTimeLimit and
    s.PriorityLevelStreamingActorsUpdateExtraTime to 50 ms and the two registration granularities to 100, from the moment the raid is launched
    until the loading screen lifts, then puts the game's values back (main.lua's update restores them in the lobby too if a raid ends any other way).
    Not confirmed: the variable names are from UE 4.26 source, not read from this game; each is read first and any that reads 0 is left alone and
    logged ("fast load: ... reads 0 here"). Not confirmed: whether it shortens the load at all.
  - launch.lua logs "load: ready at X s, crews up at Y s, fast load on/off; object scans ..." after "aboard after N s". To compare: two
    raids on the same map with FAST_LOAD 1 and 0; look at "ready at".
- Left as it is: rivals newMap (the first Rivals.update, 3.3 to 5 s). Its steps are timed already: the log line "[rivals] slow update N ms:
  <top steps>" at that moment names the slow ones (newMap:catalog, newMap:survey, newMap:pois, newMap). NOT read yet: that log is rewritten on each launch.
  Also left: single use scans of the veil that nothing else repeats (StaticMeshComponent 116 ms in interiors.lua, Actor 113 ms in skyhide.lua,
  TextBlock 56 ms in raidtime.lua, MaterialInstanceConstant 53 ms in bulletholes.lua).
- Test: tools/test_load_perf.py (fastload raise, skip and restore; invsync nothing while loading and no component scan after).

## Minimap: the periodic scan hitches (2026-12-10; NOT tested in game)
- Measured (bridge/profile.txt, sessions of 2026-12-09 and 2026-12-10, 144 fps cap, about 142 fps in the raid): the minimap's slow windows are
  object scans billed to its section, not its drawing. RaidLockedDoor 52 to 63 ms every 30 s (blowtorch.lua lockedDoors, for the door marks)
  and EscapeZoneSpaceGate_C 42 to 70 ms every 2 minutes (minimap.lua gates()), for the whole raid, also after the gates had been found.
  In the fresh Normal raid of 00:10 local the door scan landed at 00:14:18, 00:14:48 and on, each with a frame gap of about 60 ms
  (window 00:14:18: FindAllOf RaidLockedDoor x1 54 ms, worst frame gap 60 ms).
- CHANGED, NOT tested in game:
  - census.lua: RaidLockedDoor is a watched class (NotifyOnNewObject, like RaidSpaceshipInside): one scan per world, then kept current. The module
    is NOT confirmed, so /Script/RaidGame.RaidLockedDoor is tried first and /Script/SIGISPlugin.RaidLockedDoor second; when neither resolves the
    log says "census: can't watch RaidLockedDoor: ..." and the old scan stays. New: Census.watching(cls).
  - blowtorch.lua lockedDoors: takes the doors from the census when the class is watched (list rebuilt every 5 s from kept objects, no scan;
    Default__ objects skipped), else the old FindAllOf every 30 s. space.lua takes the first look as the raid starts (raid.doorsWarm), behind
    the loading screen, so the one scan is not a hitch in play.
  - minimap.lua gates(gs): a host does not look for gates while the game state's EvacSpawned is false, and once any gate is found the list is
    kept for the raid (both gates spawn together; seen: 2 gates 1 s into an instant gate raid). A joiner keeps the old look (EvacSpawned for a
    joiner is NOT confirmed). Not confirmed: that a gate can never spawn after the first one is found.
  - Expect: no RaidLockedDoor lines after the first look, one EscapeZoneSpaceGate_C line per raid, and the 40 ms or more minimap windows gone.
- Left as it is (NOT measured as a problem): the 30 Hz redraw, the 1 s think and the floor plan scan budget (SCAN_BUDGET 0.002 s per frame).
- Test: tools/test_minimap_scans.py (door list watched, late doors, Default__ skipped, new world, fallback when the class is not found,
  second module path, gates for host and joiner).
- Measured in the same fresh raid (Normal condition, 1 rival crew): "aboard after 13 s", "load: ready at 3.6 s, crews up at 12.4 s, fast load on",
  and "[rivals] slow update 4340 ms: newMap 4204, damageFx 132, arm 3, kills 1". So rivals newMap alone is about a third of the wait. The
  budgets read in this build before fast load raised them: AsyncLoadingTimeLimit 1.0, LevelStreamingActorsUpdateTimeLimit 2.0,
  PriorityLevelStreamingActorsUpdateExtraTime 5.0, LevelStreamingComponentsRegistrationGranularity 25.0; LevelStreamingAddPrimitiveGranularity
  reads 0 (left alone). The game's values were put back 22 s after launch.

## Airlock swap, far soldiers and bottomless mags: what the 2026-12-10 profile says (NOT tested in game)
- Measured (bridge/profile.txt, two raids on 2026-12-10 local 00:10 to 00:35, 7800X3D, game capped at 144): going through an airlock is a
  new world (main.lua's raid.world changes, the census lists restart). The windows around it (00:13:08 and 00:13:18, 00:26:33 and 00:26:43)
  hold frame gaps of 150 to 294 ms and these lookups: FindAllOf PlayerController 51 to 57 ms, FindFirstOf PlayerController x3 to x4 (163 to
  216 ms), FindFirstOf MainPlayerController_C x1 to x5 and MenuPlayerController_C x1 to x2 (40 to 50 ms each), and one scan each of
  RaidAINodeStart, SIGISContractActor, SIGISLootSingleSpawner and RaidUseableAirLockComponent (51 to 58 ms each). About 0.5 s of scans a swap.
- Measured: the same windows show magsMax 51 and 57 ms and debugMax 236 and 58 ms: the bottomless mags code asked player.lua for your
  inventory, which found no controller (the old one was freed) and scanned for one. Between airlocks mags costs 27 ms per 10 s window on
  average (0.02 ms a frame, 0.3 percent of a 144 fps frame), single calls 3 to 7 ms. In the windows where it shoots the cost is the same
  size and the fps is the same (139 to 142 against 140 to 142). So the profile shows no per frame cost for bottomless mags; its hitches were
  the scans (weapon switch, pod flight: fixed before) and this one at a world change. Not measured: what the game itself does when the stack
  and clip are written back each shot (engine side, outside the Lua timers); an A/B with the toggle off in the same fight would show it.
- Measured: while soldiers were alive (Navy Outpost, 00:26 to 00:36) the window's worst update was 77 to 82 ms about every 10 to 60 s, 213 ms
  once (00:27:33), with no named section accounting for it (rivalsUpdateMax 75, 99, 130, 162 in some). Those are the hitches you feel with
  soldiers far away. Bots.updateBots (every soldier's AI each frame), Crew.update, Missions.update and Civilians.update were in no section.
  Not confirmed what the 80 ms is: see the new log lines below.
- CHANGED, NOT tested in game:
  - census.lua: the watched classes are collected by their hook in every world (not only after the first scan of a world), checked once per
    session against one FindAllOf (same objects: no scan of that class again in any world; different: logged with the numbers and an example
    name, and that class goes back to one scan per world). New watched classes (module paths are guesses, tried in turn, a miss is logged
    "census: can't watch X"): RaidAINodeStart, RaidUseableAirLockComponent, RaidFrigateStationDock, SIGISContractActor,
    SIGISLootSingleSpawner, LevelStreamingVolume, NavMeshBoundsVolume, RecastNavMesh and PlayerController, besides the five already
    watched. Each watched class costs one FindAllOf when the mod starts and one at its first use. New: Census.trusted(cls).
    Not confirmed: that NotifyOnNewObject sees every instance of these classes (it did for the first four, 2026-12-05); the check says.
  - player.lua controller() and cache.lua raidPc()/menuPc() take the controllers from the census (PlayerController hook, by class name), so
    a world change is no FindAllOf or FindFirstOf for them. debugactions.lua onFootIn looks once a second whether or not it found one.
  - main.lua profiler: a lookup of 20 ms or more says who asked ("FindAllOf X x1 54 ms [asked by file.lua:line x1]" in profile.txt); a frame
    whose update took 30 ms or more logs "slow update N ms: sections over 3 ms | in no section M" (at most one in 5 s); Bots.updateBots,
    Crew.update, Missions.update and Civilians.update are now sections (bots, crew, missions, civilians). rivalbodies.lua garrisonStation
    logs "garrison took N ms (placed defenders, civilians, the rest)" at 40 ms or more (132 ms entering the Spaceport; civilians.station
    scans RaidAINodeStart and spawns the workers, which the watch should take the scan out of).
  - Expect: no PlayerController, RaidAINodeStart, SIGISContractActor, SIGISLootSingleSpawner or RaidUseableAirLockComponent lines in the
    windows after an airlock (only one check each in the first world of the session); log lines "census: X watch matches a scan (N objects)".
- Left, NOT diagnosed: the 77 to 82 ms updates with soldiers (read the new "slow update" and "bots" lines), the 4.2 s rivals newMap step
  at raid start, invsync 942 ms at 00:25:02 and 108 ms at 00:33:33 (the first inventory open of a raid; invsync was not given the
  controller shortcut for the lobby widget path).
- Test: tools/test_census_watch.py (hook list across worlds, Default__ skipped, seen twice once, mismatch both ways, class that can't be
  hooked, controllers across an airlock), tools/test_minimap_scans.py updated for the new door counts.

## Raids start slower, rivals spread out (2026-12-10; NOT tested in game)
- Measured: a 2026-12-10 raid log (aboard 05:52:27): all five crews launched in 05:52:31 to 05:52:39 (12 s), the first ship fight started at 05:53:04 (37 s in, the
  moment the 30 s grace ended), and the busy start crew attacked you at 05:53:12 (45 s in). Everything in the first minute.
- Changed defaults (rivals.lua CFG, features.lua): BUSY_START 1 to 0 (it stays a Features row for those who want the old pace); ARRIVAL_SPREAD {5,60} to {15,150};
  SPAWN_GRACE 30 to 60; SKIRMISH_FIRST {20,45} to {90,180}; SKIRMISH_EVERY {70,150} to {120,240}. With BUSY_START on: BUSY_ARRIVAL {0,15} to {5,50},
  BUSY_SKIRMISH_FIRST {5,15} to {30,75}, BUSY_HUNT_AFTER 15 to 90 (counted after the grace).
- Launches no longer roll alone: makeCrews gives crew k of n the k-th slice of the window in a random order, with at least ARRIVAL_GAP (12 s, 6 s busy) between two
  launches. Tested: tools/test_arrival_spread.py (500 draws each, normal and busy).
- F10 rows added (How many tab): ARRIVAL_SPREAD, SPAWN_GRACE, SKIRMISH_FIRST. Nobody saved a value for these, so the new defaults apply on every install.
- Not confirmed: how this feels in play, and what vanilla's own pace is (the game's AI ships are not read here); the numbers are a guess at "a few minutes to fill up".

## Far enemies you can see keep their animation (2026-12-10; NOT tested in game)
- Measured (code): bots past ANIM_FAR (6000 uu, 60 m) got URO on and AnimationTick "only montages when not drawn" (animDistance), and animate() for them ran at
  ANIM_HZ_FAR 15 instead of 30. URO skips animation frames, so a soldier 60 m or more away that you could see moved choppily and turned late: the long range
  gunfight complaint (2026-12-10 08:48). Not measured: how choppy it looks, or what it costs.
- Changed: past ANIM_FAR a bot only takes the cheap way when it is not drawn (WasRecentlyRendered(0.6), asked twice a second per bot). Drawn ones stay on full animation
  and 30 Hz. Cost: a skeleton evaluated per far bot on screen. tools/test_anim_far.py runs the rule with stubs. Not confirmed: that WasRecentlyRendered is callable from
  Lua on these bots (a failed call counts as not drawn, so the old behaviour); that a far bot in a gunfight counts as drawn.

## Far soldiers stutter: the game ticks them 10 times a second (2026-12-10; found live, fix NOT tested in game)
- Measured (bridge/dir_eval.lua read only, 09:43 local, Navy Outpost): of the ten soldiers nearest the camera (17 to 80 m), the five at 42, 44, 53, 68 and 80 m had
  CharacterMovement and Mesh PrimaryComponentTick.TickInterval 0.1 s; the five others (17, 23, 28, 47, 68 m) 0. Actor tick interval 0 for all. So the same distance band
  ticked 10 times a second: movement and pose in 10 Hz steps, the "stutter over a certain distance". The mod never sets 0.1 (its only SetComponentTickInterval calls
  write 0, bots.lua wake()); so the game sets it. Not found: which game code does it, or whether it sets it again after the mod writes 0.
- Also measured the same minute: a.URO.Enable was 1 (set to 0 live), a.Budget.Enabled was 0 (animation budget not in use); with URO off and the mod's far mode off
  (bridge/anim_far_off) the stutter stayed, which is what pointed here.
- Changed (not installed while the game ran): bots.lua fullTick, called for every awake soldier in updateBots, once a second per soldier: if movement or mesh tick interval is
  above 0, write 0 to both. PVE_PROF.tickFixes counts the writes (the profile's "tickFixes"). tools/test_full_tick.py runs it with stubs. Open: if the game rewrites 0.1
  faster than once a second the soldier is smooth only part of the time; then check every update or find who sets it.

## Far civilians had the same 10 Hz tick; a third probe crash (2026-12-10)
- Measured: with the soldier fix installed and the game running 11:31 local, a far unarmed character still stuttered. Station civilians are raider bodies kept out of
  raid.bots (civilians.lua), so bots.lua fullTick never saw them (87 civilians were placed at Navy Outpost in that raid). Changed: civilians.lua calls the same fullTick
  once a second per civilian (main.lua passes Bots.fullTick in). NOT tested in game. Not confirmed that the unarmed one was a civilian: the probe that would tell crashed.
- Measured: the game crashed at 16:32:29 UTC, within seconds of a read only dir_eval probe that listed every Character from 60 to 1200 m. Crash report: EXCEPTION_ACCESS_VIOLATION reading 0x10
  in UE4SS.dll (+388fb7, same callers +87a0d4 and +87e809), PCallStackHash 99326A28... which is the hash of both airlock probe crashes. So that is three crashes with one stack.
- Not confirmed, leading guess: the probes called methods on a property result that can be a null object (b.Controller:GetClass(), an unchecked Mesh, other components), and a
  pcall cannot catch a native null read. The tick probes that worked only touched characters that had all of those set. Rule for any later probe: IsValid() on every
  object property before calling a method on it, and never FindAllOf("Character") (includes civilians, the player, bodies and half built actors).

## Anything in view is ticked every frame (2026-12-10; NOT tested in game)
- Asked for: whatever you can see is refreshed every frame at your frame rate. bots.lua keeps the camera position and direction each update (M.view) and inView(at) says whether
  a place is within about 72 degrees of where you look (or within 3 m). fullTick now writes tick interval 0 back on every update for soldiers and civilians in view, twice a
  second for the rest. animDistance also keeps full animation for a far soldier inside that cone (before: only ones the actor reported as rendered).
- Not confirmed: that the game's 0.1 s is put back more slowly than once per update (the profile's tickFixes says how often it needed mending); what puts it back.
  Looked for the source in the exe and dumps: the game has the SIGIS significance optimizer (on PlayerPawn, doors, ships, the game modes) and the engine animation budget
  allocator (a.Budget.Enabled read 0 live), but the bot pawns (BotPawn, BotPawnMilitary, masterNodeBot) carry neither, so neither is proven to be it.
- Also not confirmed: whether the actor level WasRecentlyRendered works for these bodies (a probe on the Mesh component alone read false for near soldiers: the head and body are separate meshes).

## Hitches in the 11:30 to 11:31 raid (2026-12-10; the first fix NOT tested in game)
- Measured (bridge/profile.txt, last_game.log, Navy Outpost Airlock test, bottomless mags possibly on, not logged): every frame gap over 100 ms that session lined up with the rivals update,
  none with the mags code (mags section 8 to 34 ms per 10 s window, max 1 to 6 ms in one frame). Gaps: 275 ms with "adoptQueued 165, garrison 90" (garrison placed 87 civilians in one update),
  207 ms with "finishBuilding 190" (a crew's soldiers finishing at once when it boarded), and about 150 ms every 5 to 10 s logged "none over 3 ms | in no section 145".
- Changed: rivals.lua finishBuilding works for at most 30 ms an update (BUILD_BUDGET), the rest next update (tools/test_build_budget.py).
- Measured raid start: "slow update 5105 ms: newMap:entries 4924" (16:29:13). That step only calls offLimits on about 6 entry points a station, so the time is not the
  loop itself. New timers per station (newMap:entries:<station>) are in, to see which call it is. Not confirmed what it is.
- Not found: what puts the 0.1 s tick interval back. Looked at: the exe (the SIGIS significance optimizer and the engine animation budget allocator exist, but the bot Blueprints carry
  neither; no bot Blueprint calls SetComponentTickInterval, only PlayerPawn and Base_Frigate_Ship do), so it is native or the engine. A live check (does a hook on
  ActorComponent SetComponentTickInterval fire when it flips; which component class is the bot's Mesh) is the next step and needs a game run.

## Raid at 12:04 to 12:11: what the hitches were (2026-12-10; the fixes NOT tested in game)
- Correction: the garrison line "placed defenders 1, civilians 101, the rest 2" is milliseconds, not counts: three civilians were made in one frame for 101 ms.
- Measured raid start: "slow update 5459 ms: newMap:entries:Fortress 5267" (the earlier raid: 4924 ms in the same step). The loop calls offLimits for 8 points. Not confirmed why it takes seconds;
  a Lua garbage collection catching up after the load is one guess (the load grows the heap with the gear catalog; the director steps the collector only from its frame tick). A log line
  now names a single check over 50 ms with the heap size before and after.
- Measured: "finishBuilding 183" with one body at a time (the 30 ms budget cannot split one body). rivalbodies.lua finishBody is now three steps over three updates (head, then body mesh and female, then arming).
- Changed: civilians.lua M.station queues a job; M.update makes one try per 0.3 s (a civilian is about 35 ms).
- Still unexplained: "slow update 110 to 159 ms, none over 3 ms | in no section" at 17:06:57 and 17:11:17 UTC, and 128 ms at 17:06:45 (garrison).
  tools/t_hitch_trace.lua is ready to find them in a run with the profiler on.

## Next raid diagnostics (2026-12-10)

- Tested: the 12:04 raid looked smooth to the player with the view cone tick fix (the far soldiers and civilians). Not confirmed: why the game sets the 0.1 s interval, and what the unexplained 110 to 160 ms steps in no section are.
- Tested: `Bots.onTickFix` is a nil hook the tick fix calls when it finds a body back at 0.1 s. `tools/t_tickfix_log.lua` sets it and files up to 400 lines to `bridge/tickfix.txt` (distance, in view or not, drawn lately, both intervals, seconds since this body was last fixed).
- `tools/t_raid_diag.lua` runs the long step finder, the tick fix log and the tick interval hook together; copied to `bridge/dir_eval.lua` before the game starts (with `bridge/profile_on`), it runs on the first director tick. Output: `bridge/hitch_trace.txt`, `bridge/tickfix.txt`, `bridge/tick_hook.txt`. Not confirmed in the game yet.
- Reading the results: a steady "since last fix" means a timer puts it back; "rendered false" with "in" means the view cone fix is working on something the game thinks is unseen; an empty `tick_hook.txt` with fixes in `tickfix.txt` means the interval is written natively, not through the Blueprint function.

### Raid start step at Spaceport (2026-12-10 12:17)

- Measured: `slow update 4433 ms: newMap:entries:Spaceport 4204, damageFx 164, newMap:spawns 60` in the first update of the raid (Fortress 5267 ms the raid before). The loop times each `offLimits` call and none reached 50 ms, so the 4.2 s was not in the checks. Not confirmed what it is; guesses: a collector catching up inside an allocation, or the engine blocking.
- The next run times the pieces apart (`newMap:entries:before`, `:setup`, `newMap:entryCheck`, the rest under `newMap:entries:<station>`, `damageFx:turrets`) and the long step finder (`tools/t_raid_diag.lua`) files the exact line.
- Measured: `finishBuilding` was still 117 ms (12:19:25) and 142 ms (12:23:28) with a body built in three steps. Each stage is now timed as `finishBody:stage0/1/2`.

### The 12:29 raid at Spaceport: what the diagnostics showed (2026-12-10)

- Measured (`bridge/tickfix.txt`, 95 fixes, 16 soldiers, 29 to 126 m away): the tick interval the game gives a soldier depends on distance. 0.1 s from about 30 m out to about 90 m (65 fixes, median 32 m, so it applies close up too), 0.3 s from about 88 to 120 m (33 fixes), 0.5 s from about 121 m (7 fixes). The same soldier flips between bands as the distance crosses them, and gets mended again each time (0.5 s to 140 s between fixes). Not confirmed: what applies it. The strings in the exe name a significance system (`ESignificanceLevel`, distance ranges per level, `ApplySignificanceOptimization`) and the game modes carry a `SIGISSignificanceOptimizer` component; the bot Blueprints do not.
- Measured: 38 of 95 fixes were for a soldier in the view cone that the game said it had not drawn lately (`rendered false`), which fits the actor level `WasRecentlyRendered` not matching what you see on the soldier's body meshes.
- Measured (`bridge/tick_hook.txt`): the first 60 calls to the Blueprint `SetComponentTickInterval` with an interval above 0 were the ships' and the player's own components at load, so the cap filled before any soldier. The hook now files only owners with Bot or Raider in the class name, and only intervals of 0.001 or more.
- Measured: `bridge/hitch_trace.txt` stopped filing at the end of the menu: a Lua count hook belongs to one coroutine and a tick can run on another. `tools/t_hitch_trace.lua` now leaves the hook in `_G.PVE_TICKHOOK` and main.lua sets it again every tick (only with the profiler on).
- Measured (`UE4SS.log`): the raid start step was 3518 ms, `newMap:entries:before 3326`. That mark is the time from the `newMap:pois` mark to the start of the first entries loop, and no Lua runs between them except the `mark` call itself, which puts a new key in a table. So the time is not in any check: a collector step or the engine. Not confirmed.
- Measured: `adoptQueued 131 ms` at 17:32:06 (3 workers placed at Navy Outpost); a steady 71 to 77 ms update in no section every 8 to 27 s from 17:32:12.

### The 12:48 raid (2026-12-10): breaching, bodies, what the step finder could not see

- Measured (`UE4SS.log`): `finishBody:stage1 187 ms` (17:51:24), so the old stage 1 (body mesh and the women's parts) is the heavy one, not the head. A woman's parts are loaded the first time each is needed (30 to 90 ms apiece in `bridge/hitch_trace.txt`, `female.lua` to `main.lua:208 to 214`, the mesh load and the rooting). `female.dress` now takes a state table and dresses about 20 ms of parts a call; `finishBody` has a fourth stage for that (a man skips it). Tested with stubs; not tested in the game.
- Measured: the raid start step was 5191 ms (`newMap:entries:before 4995`), the third raid in a row (4204, 3326, 4995). The step finder filed no step that long, though it wraps `rivals.update` (checked in the running game: the wrappers are in place; the code runs on a coroutine, so a hook belongs to that coroutine only). Not confirmed what it is. `os.clock` moves with wall time (14.13 s against 14 s of `os.time`), so it is not a CPU clock inflated by other threads.
- Measured: a repeating 55 to 61 ms update in no section; the step finder places 57 ms steps at `launchers.lua:208`, a `FindAllOf("00_UA_GrenadeFire_DamageArea_C")` the frame after a launcher blast, twice at most (`bridge/hitch_trace.txt`). It follows blasts, so it is not periodic in a quiet raid.
- Measured: `adoptQueued 145 ms` and `topUp 159 ms` at 17:49:57 and 17:53:58 (a station's guards spawned: the spawn is the cost). The breach cinematic itself logged nothing slow.
- Measured: the soldiers' tick intervals are set in bands: first fixes come at 30 to 31 m (0.1 s), 88 to 92 m (0.3 s), about 121 m (0.5 s), so the bands are about 30, 90 and 120 m. `bridge/tick_hook.txt` was never created in this raid: the Blueprint function was not called for a soldier, so the game writes the interval natively.

## The 13:20 raid: what the step finder found (2026-12-10)
- Measured: the raid start freeze fell from 3.3 to 5.2 s (every earlier raid) to 1.2 s (`newMap:catalog 943, damageFx:turrets 128, newMap:survey 100, newMap:spawns 44`). The install had been behind the repo on the load time work (kept body catalog, kept map geometry, lobby preload from 2 s); syncing it is the change. Not confirmed: whether the old 5 s was those costs alone or a collector step inside an allocation (the count hook cannot see inside one).
- Measured: two long steps of 692 and 515 ms in `collectgarbage("step", 32)` (main.lua:390) with 40 MB freed. Two scans in `skyhide.lua find()` (`FindAllOf("Actor")`, 110 to 120 ms each) allocated 22.5 and 23.6 MB of wrappers just before. Not confirmed: that the two are the same event (the finder has no clock time per row).
- Fixed (Tested on stubs only): `skyhide.find()` looks up `Node_Background_NN_C` for NN 01 to 30 through the native census and `FindAllOf` of that class; the `FindAllOf("Actor")` walk stays as the fallback.
- Measured, not fixed: a woman's outfit part still costs 30 to 70 ms in one call (`female.lua:21` to `main.lua:214`), the resumable dress can only split between parts; preloading vest, rig and bag female meshes in the lobby would take it away. `StaticFindObject` in `missions.live()` (called from the minimap survey, `missions.lua:55`) took 115 to 130 ms in three rows. Not confirmed why.

## Live changes at 13:30 (2026-12-10)
- Women's outfit preload: `female.OUTFIT_PATHS` (29 vests, rigs and bags in AccessorieF, 2 soldier outfits in MesheF) are queued after the heads and bodies in `rivalbodies.preload`, so the lobby loads them. Measured live: 31 loads, 1743 ms in all, 50 to 80 ms each; 23 loaded, 8 returned no mesh (Barrel_Bag, Full_Plate, Half_Plate, Leather_Jerkin, M1_Flak_Vest, M2_Flak_Vest, Medium_Bag, Sack_Pack). Not confirmed why those 8 are missing: the files are in assets/female/pak; the installed pak may be older. A miss is remembered (`known[path] = false`), so each costs its 60 to 80 ms once, now in the preload and not on a soldier.
- Minimap Destroy targets: `missions.actors()` looks entries up by name at most every 5 s and stops after 4 ms a call (it was every entry, every call: 115 to 130 ms in three rows). Tested: live in the running game only, by joining the new function to the old one's `S` and `live`. Not confirmed how many looks that saves.

## No frame rate cap (2026-12-31, #735, from Zer0ardiance's fork; upscale.lua)
- The game's Settings stop at 144 fps, and it writes t.MaxFPS back at start and whenever video settings are applied.
- Its DefaultEngine.ini ships bSmoothFrameRate on with a range of 40 to 120. The engine uses that only while t.MaxFPS is 0,
  so lifting the cap alone swaps 144 for about 120. UNLIMITED_FPS 1 (F10 > Features, off by default) turns both off and puts
  both back when it is turned off; smoothing the player switched off themselves stays off.
- Zer0ardiance saw the engine switch, set by hand in a raid, go past 120 on Linux. Here: `tools/test_no_frame_cap.py` only.
- In game on Windows, 2026-12-31: both switches applied ("upscale: t.MaxFPS 0", sent again each time the game put its cap
  back), four raids with no errors. This PC ran 65 to 110 fps, so going past 120 or 144 was NOT shown. Still to do, on a
  faster PC: compare on and off, then apply the game's video settings with it on.

## Lists kept across worlds held other objects (#742, 2026-12-31)
- `census.lua` keeps watched objects across worlds (#695) and dropped the freed ones with `valid()`, which only says something lives at the address. In a second raid 8 of 65 "contract actors" were static mesh components in reused memory; `K2_GetActorLocation` on one threw in every update and the raid never left its loading screen.
- Fix: `still()` in census.lua also asks `o:IsA(class)`. Measured live: 57 yes, 8 no, no errors, 0.8 us a call. The native call is safe on a reused address because `valid()` has passed first.
- Anything else that keeps a wrapper past a world change needs the same class check; `valid()` is not enough there.
