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

## No frame rate cap (2026-12-31, #735, from Zer0ardiance's fork; upscale.lua)
- The game's Settings stop at 144 fps, and it writes t.MaxFPS back at start and whenever video settings are applied.
- Its DefaultEngine.ini ships bSmoothFrameRate on with a range of 40 to 120. The engine uses that only while t.MaxFPS is 0,
  so lifting the cap alone swaps 144 for about 120. UNLIMITED_FPS 1 (F10 > Features, off by default) turns both off and puts
  both back when it is turned off; smoothing the player switched off themselves stays off.
- Zer0ardiance saw the engine switch, set by hand in a raid, go past 120 on Linux. Here: `tools/test_no_frame_cap.py` only.
  NOT tested in game on Windows: compare the fps with it on and off in the lobby and a raid, then apply the game's video
  settings with it on.
