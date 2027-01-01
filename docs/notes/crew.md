# Your crew

Hired AI teammates: hiring, the lobby, gunnery, orders, gear and dismissal.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Your crew: AI teammates (2026-11-07, night; mods/PvEDirector/Scripts/crew.lua)
Co-op joining is blocked (see above), so teammates are AI stand-ins.
- Roster (CFG.SIZE, default 2, F3 menu tab "Your crew", 0-3): rival-style people (rivals.newMember) kept for the game session.
  Same names every raid, kit re-rolled each raid. The dead are replaced by new recruits at the next raid.
- Bodies: rivals.startBody/finishBody, then TeamNumber = PLAYER_TEAM (3) and faction "player", so neither side can hurt the
  other, and every other faction fights them. e.rival is cleared, so they never count as rival kills. e.follow replaces patrol/investigate in
  main.lua updateBots; e.followRun makes animate() sprint. Spawn SPAWN_DELAY s after you're on foot somewhere with
  navmesh (space: playerPlace ~= nil; land raids always); farther than REJOIN (5000: you docked/breached) -> teleported
  near you; fights farther than LEASH from you are dropped. defend(): every 0.5 s a crewmate not fighting goes for the
  nearest bot whose foe is you (boarders only ever target you). gearCatalog works without rivals' S (land raids).
- Gunner (first crewmate, CFG.GUNNER): while you fly (pc.Pawn == your hull) there's no body. Crew.frame (per frame) fires
  your hull's own turrets (rivals.shipTurrets = SpawnedTurretArray, non-camera) through fireTurrets at rivals.hostileShips():
  crews attacking you, or the ship you just fired at (inYourSights). Reaction GUN_REACT, spread x GUN_SPREAD (rolled once per gunner). Counts as you firing (playerFired).
- Verified 22:28 (bridge/cr_test.sh): 2 crewmates spawned aboard 3 s after the raid started, following. At the helm: "Teague mans 1 turret(s)",
  "engaging the Long Odds", turret shots. First run: Fennec ignored 2 boarders for 30 s+ (follow dropped the heard noise) -> defend() added.
- Second run: defend() fired, but the crewmate sat at TeamNumber 2. updateBots' re-arm calls arm(), which sets BOT_TEAM.
  It now keeps the team of any entry with a faction, which fixes rival bodies too. crew.lua also re-asserts the team every update
  and logs it. A crewmate fighting out of sight gets e.lastSeen refreshed from the foe every 2 s (combatHints closes in on it).
- Third run (22:41): crewmate on team 3 took a boarder 160 -> 33 hp in 40 s. Crew names are now their own list (a crewmate
  and a boarder were both "Grub"); that change has only been syntax-checked.
- Not yet seen: crewmates on screen, land raids, docking at a station with them, a crewmate's death, a real F at the helm
  (bridge t_helmown's second call doesn't take you out of the helm).

- Pod breach (2026-11-08): your crew comes through your hole with you. rivals.lua breachInto records S.breach (R.lastBreach:
  spot, time, ship, breachSpots of the interior) and now picks the first breach point with navmesh around it. crew.lua keys on
  that breach (not on "you were nowhere": a short pod flight can start and end between two crew updates, and then they stayed
  on your ship): bodies removed and rebuilt on the floor where you landed (breach points sit ~5 m up the hull wall; the
  navmesh nearest the hole itself was the deck above yours), first 1.5 s after you, the rest 1.2 s apart, "Your crew follows
  you into the X". Old catch-up teleport needed navmesh around you and left them 458 m away on your ship at a Capital interior.
- Verified (bridge/bp_test.sh <screens> [design]; t_bpod flies a pod in from 60 m with your body parked at 0,0,0, t_podin
  brings it to the hull, t_crewpos/t_breachpts/t_navship probe): Black Tallow, Nell and Hollis 2-3 m from you on your floor
  4 s after the breach, then both went for the defender fighting you. Facing into the ship on screen. Not seen: a real F
  pod launch, a Capital interior with the fix (prep picked scouts). Test launches pay wages: the stand-in keeps state in
  memory, so restore state.json/crew.lua with it stopped.

- You and your crew walk through each other (2026-11-16, issue #62): passThrough() in crew.lua, called when a body
  is finished, sets PrimitiveComponent:IgnoreActorWhenMoving both ways (crewmate capsule ignores your on-foot pawn,
  your capsule ignores the crewmate). Enemies still collide with both; shots are separate traces. Tested on
  Space_Solo_01 aboard the ship with bridge/t_walk.lua (sweep the player 300 units forward, Noor placed 150 ahead):
  Noor out of the way 197 (a wall), ignore turned off 62 (stopped at Noor), with the fix 197 (through Noor to the
  wall).
- e.stuckAt meant two things (2026-11-16): crew.lua kept the crewmate's stuck position in it (cutOff), main.lua's
  cover code the time a soldier's move stalled. A crewmate in a cover fight made main.lua:1480 do arithmetic on a
  position: "update failed: main.lua:1479: attempt to perform arithmetic on a table value (field 'stuckAt')", which
  ended that whole update() pass (seen 3 times in a player's log, 16 Nov, Space_Beta). crew.lua's is e.stuckPos now.

- Stop firing (2026-11-25, #518; NOT tested in game): a crew mate kept shooting where it faced after the boarders it
  fought were killed (komrade_ax3, build 38; the report zip held only a lobby session). holdFire only cleared the
  blackboard Enemy and MyEnemy, never the trigger, so a shoot task cut off mid-burst left the gun firing. holdFire now
  also calls CurrentWeapon:ServerStopFire() (the tree presses it again when it has an Enemy), and crew.lua's own
  fight exits (rejoin, the lock-bring teleport, the leash) call Bots.holdFire: they cleared inCombat, which also
  switched off bots.lua's "foe gone" cleanup, so the blackboard Enemy stayed set.

## Hiring your crew, nametags (2026-11-07, late night; hire.lua, crew.lua)
Replaces the free random crew above: crewmates are now hired, persistent and optional.
- hire.lua: pool of 8 recruits, each a set person: name (by sex), voice set (voicelines key), head + body mesh paths (gear.lua),
  personality, level 1-5, lifelong aimRoll and turret spread. Saved in backend/crew.lua (`return {...}`, delete for a fresh pool;
  one file for every save slot). Crew max 3. Hire fee 1000/2500/5000/9000/15000 and wage 300/600/1000/1600/2500 a raid by
  level, both through the controller's own GetCash/TakeCash (the game then PUTs playerstats/cash itself: verified in
  server.log). Wages are paid in launchMatch; a crewmate you can't pay stays home. Each launch records D.raid = paid ids. Back in the lobby
  (Hire.lobby, every MainMenu update) they get +1 raid (promotion at 3/7/12/20), and 2 pool recruits are swapped for new ones.
  Death in a raid (crew.lua bodyOf) -> Hire.died: removed for good, kept in D.fallen. A raid killed by quitting still counts as survived.
- Level = AI profile between ai.lua's soldier (1) and rival (4), extrapolated at 5 (miss 0.6 -> 0.35 -> 0.27), kit tier
  budget/mid/geared, +10 hp a level. Set as e.mind.profile after rivals.finishBody (which now takes m.headPath/bodyPath).
- Optional: no hires = no crew; "Crew comes on raids" ON/OFF; per crewmate Comes along / Stays home; pick the gunner.
- F6 menu (lobby and raid; changes only in the lobby). The lobby's director tick runs on the MM_CoreMissions widget: the
  controller comes from GameplayStatics.GetPlayerController (GetCash on the widget failed; the menu couldn't be created).
  A raid's controller reads 0 cash. The PGOS overlay covers viewport widgets even at Z 5000: opening the menu hides it.
  bridge/crew_cmd takes "menu", "list", "hire N|name", "dismiss", "bring", "gunner", "toggle".
- Nametags (crew.lua C.tags, every raid frame): TextBlock + health bar per crewmate in a DebugInfo_Widget host at Z -2,
  placed by WidgetLayoutLibrary.ProjectWorldLocationToWidgetPosition, fading past 15 m, hidden past 60 m.
  TextBlock:SetColorAndOpacity({SpecifiedColor=...}) left the text dark; writing ColorAndOpacity.SpecifiedColor fields works.
- Verified (bridge/hr_test.sh, 23:01-23:05): hired 2 then 1 (4th refused: full), cash 19591 -> 14491 written to the backend,
  wages paid, the saved crew came back after a game restart with their raid counted, 3 crewmates in the raid, green nametags
  on screen; lobby menu above the PGOS overlay (23:10). Test save restored and backend/crew.lua deleted afterwards. Not yet seen: a promotion or a death in game (simulated offline with lupa: scratchpad hire_sim.lua), clicking
  the menu's buttons with the real mouse.

- 2026-11-24 (#411, crew missing on the first raid after starting the game, later raids fine): no start-up ordering
  bug found (crew.lua is read in H.init; D.raid is built in payWages at launch). One way it could happen only on the
  first raid: pc:GetCash() not readable yet, so spend() failed and everyone "stayed home" (no message is seen, the
  lobby is going). Now an unreadable cash lets them come unpaid, logged "wage N not taken (your cash couldn't be
  read)". Unconfirmed: needs the reporter's first-raid log (crew: ... paid / stays home / comes along). Not tested in game.
- 2026-11-25 (#391, first part): crew health readout. One more TextBlock on the nametag host (crew.lua buildTags,
  so no new widget and it dies with the world like the tags), refilled by updateHud from C.tags every 0.25 s and only
  SetText when the text changes: "Name  87%" per crewmate (body Health / maxHp; m.hp while bodiless), "down" once dead.
  Position CFG.HUD_X/HUD_Y (24, 320). Switch features CREW_HUD (Tuning > Features). On-foot orders not done yet.
  Passes luacheck; NOT tested in game (placement may overlap game HUD).
- 2026-12-05: the minimap's step text ran out of its panel and over this readout ("48 m to go" on "Pavel 100%"): the
  small panel's text area is 84 units, a lore line plus distance, "up a level" and "Route not fully known" wraps to ~210.
  minimap.lua fitText grows the panel to the text after each writeText (`ui.step:GetDesiredSize()` works here and gives
  the wrapped size: 251x42 for two lines, 295x210 for the long one), and `M.bottom()` says where the small panel ends
  (nil when hidden or the overview is open); crew.lua's updateHud moves the readout 18 below it, never above HUD_Y.
  Verified in game (Spaceport, bridge scripts): long text grew the panel to 250 and moved the readout from 478 to 610,
  short text put both back. Not checked: other resolutions or UI scales.
- 2026-12-05: crew lines were invisible. crew.lua's say() used PlayerController ClientMessage, whose text never shows in
  this game, so "Pavel is down", "on the guns", "engaging the X", "Crew: hold here" only reached the log. say() now
  keeps the newest line for SAY_SECONDS (5) and updateHud draws it in orange under the health readout (a second
  TextBlock on the nametag host). The unpaid note ("stayed home: wages unpaid") goes to hints.note instead, since with
  nobody along there's no readout; so does hire.lua's after-raid news ("X is now <title>"), one note a line.
  Verified in game (Space_Alpha, bridge toggleHold): "Crew: on me" shown under "Pavel 100%". The hints.note path was
  verified with #631; the unpaid and promotion notes themselves weren't triggered. Other modules still use
  ClientMessage (gatetaps, rivals, rivalbodies, shipspeed, invqol, quit): their lines are invisible too.
- 2026-12-06: those six now call hints.flash(pc, text, seconds): a centred card at the top of the screen (y 24, orange
  on ink, wrapped at 70 characters, z 5012 so it's over the inventory and pause menu), shown at once, the newest
  replacing the last, hidden by hints.update when its time is up; shown with HINTS off too. y 150 covered the raid's
  LOOT KILL ESCAPE banner and oxygen timer. No ClientMessage calls are left in the mod. Verified in game (Space_Alpha):
  the quit warning wraps to two lines at the top centre, a 0.1 s flash replaced and then hidden. Not checked one by one:
  each caller's own trigger (K/J in the inventory, boost, gate taps, the quit button, rival lines, reinforcements).

## Lobby crew hooks found (2026-11-07, 23:18; bridge/t_lobbychars.lua)
- The hangar has 4 character stands, MM_PlayerChar_C: id 0 = you (isPlayer, at -328,-118,-13) and ids 1-3 inactive beside
  you (-438,-274 / -216,-399 / -172,-248). They're the live crew's stands: full rigs (SkelMesh_Head/Body/BodyArmour/Helmet/Bag,
  weapons + attachments), GetSetPlayerItem(mesh comp, item row, ...), `members` TArray<FPlayerInfo>.
- 5 MM_GuildChar_C elsewhere (-2900,-500,-397: the guild hall).
- Crew slot widgets Crew_member_MM_Widget_C Slot01-04 (two sets): Img_CrewMembAvatar, Txt_CrewMembName, Btn_InviteToCrew (the "+"),
  Btn_ViewProfile, isSlotFull; Update_CrewSlot/Clear_CrewSlot take FPlayerInfo/FClientPartyInfo structs (not tried).
- CRASH: the first probe called GetVisibility on every Crew_member_MM_Widget_C FindAllOf returned, the class default object
  included -> game crashed (UE4CC report). Skip Default__ objects; read properties only.

## Crew in the lobby: stands, slots, portraits, hiring page (2026-11-08, ~00:00; crewlobby.lua, hire.lua menu)
- Hired crew stand on the hangar's crew stands (MM_PlayerChar_C CharID 1-3) in their own look and kit; the crew slots
  (Crew_member_MM_Widget_C Slot02-04 under /Engine/Transient) show "Name  Lv N" and a portrait; "+" opens HIRE, a filled slot
  opens YOUR CREW. The hiring page is a left panel in lobby colours with the lobby's font (copied from a slot's TextBlock);
  clicking a recruit row puts them on a free stand, right-hand first. F6 still opens it.
- Each recruit has a fixed kit (hire.lua giveKit: rivals.rollKit on their level's tier, re-rolled on promotion); crew.lua uses
  the same kit in raids (fresh ammo/meds). Not yet run in a raid since this change.
- Dressing: head/body by mesh path; helmet/armour/bag/gun rows -> meshes learned once from a hidden donor raider dressed by
  pve_roll_kit, saved in config/crew_meshes.lua. Refresh_PlayerLookActor/GetSetPlayerItem can't be called with a look from Lua
  (struct with FStrings fails; names-only "succeeds" and does nothing). Cached paths can have odd object names
  (M1_Helmet_Skel_01.M1_Helmet_Skel_01_M1_Helmet_Skel_01); LoadAsset of that full path works.
- FREEZE (fixed): K2_DestroyActor on a donor raider (SpawnActor'd, no controller) hangs the game thread forever (found by a
  flushed per-call trace: capture/crewlobby_trace.txt). Donors are now hidden and kept, never destroyed. An earlier hang
  before Play was my own bridge probe (t_ufuncs.lua StaticFindObject on 24 paths while assets were loading).
- The lobby's own crew refresh after Play hides the stands, empties their gear slots and puts "+" back: crewlobby re-checks
  every 0.5 s (hidden, wearing() per part, slot border visible) and re-dresses.
- Portraits: photo booth = our own MM_PlayerChar_C 3000 under the floor, two point lights, SceneCapture2D with
  PrimitiveRenderMode show-only (ShowOnlyActorComponents) and fixed exposure, 256px RGBA8 render targets (FinalColorLDR);
  the face is on the stand's RIGHT side (mesh +Y; -forward gave profiles), camera aimed along the head bone's +Y. All 8 recruits + crew filled within ~30 s on a fresh lobby.
- Kill switch: config/crewlobby_off containing "all" (or "stands"/"slots") turns the lobby part off, read every 2 s.
- Tests: bridge/lb_test.sh (hire two, preview, tabs), lb2_test.sh (saved crew after restart).
- Slot clicks (2026-11-08): the user's real "+" clicks didn't open HIRE: polling Btn_InviteToCrew:IsPressed misses quick clicks and
  only watches the slot set findSlots kept (there are two). crewlobby now hooks the slot's own events
  (Btn_InviteToCrew ..._4_OnButtonPressedEvent, Btn_ShowHideOptions ..._6_OnButtonClickedEvent) and maps the widget's name
  (Crew_member_Slot0N) to the slot; polling stays as a fallback.
  The lobby only SHOWS Slot01-03 (Slot04 is collapsed, vis=1), and the "+" you see first is Slot01: the crew used Slot02-04, so
  the visible "+" was never watched and a 3rd crewmate landed in the hidden slot. Crew now fills Slot01-03.
  Verified by the user clicking "+" in game (2026-11-08): HIRE opens. Their first launch-offline run that night came up
  without UE4SS (stock folder, "+" opened the real social menu); the second launch was fine. Cause not looked into.

## Crew missing, boarding misses, wall spawn, stutter (2026-11-13; user report after the 11-09 runs)
- Cash read as $0 at START RAID (2026-12-05, #629; tested in game): on a save with $999,999,999, two of three quick
  launches (PLAY, then START RAID at once) logged "can't pay 1250 for Pavel's wage (cash 0)": the controller's GetCash
  reads 0 until the game has loaded the profile, so every crewmate stayed home "unpaid". payWages now treats $0 like an
  unreadable cash (nil, #411): they come along and the wage isn't taken ("comes along, wage 1250 not taken (your cash
  read 0)"); Pavel was in both raids. A player who really has $0 gets that raid's crew free. The third launch read the
  cash and paid normally. Also learned: crew.lua's say() is PlayerController:ClientMessage, whose text never shows in
  this game, so the in-raid "stayed home: wages unpaid" line above is only in the log.
- Crew "never showed up": not a bug in spawning. Save had $166, wages were 1000 + 600: payWages left both at home, and its
  ClientMessage went to the lobby controller a moment before travel, so nobody ever saw it. Now hire.lua keeps the unpaid
  list (H.unpaidNote) and crew.lua says it 6 s into the raid: "Nell and Hollis stayed home: wages of $1,600 unpaid (you
  have $166)". Seen in the log of both test raids. The rule itself (no pay, no crew) is unchanged.
- Bank at $0, crew stayed home (2026-12-01, #604, code reading only): the mod's only deduction is hire.lua spend()
  (hire fee, per-raid wages), which refuses rather than overdraw, so it can't zero the bank. The game's own spending
  (shop, insurance, repairs) only reaches the stand-in's playerstats/cash write, which logged nothing. Now: spend() logs
  the reason and refusals, the stand-in logs every cash change to server.log ("cash A -> B (+/-N)"), the hire menu's cash
  line warns when wages due exceed your cash, and the in-raid "stayed home" line is said twice, 20 s apart.
  Not tested in game.
- Boarding misses (11-09 log: three interiors loaded during one pod flight, then "That hull had no way in"):
  playerBoarding ran every 0.5 s from update and gave EVERY ship within 150 m an interior, up to PLAYER_BOARD_MAX 4 a
  raid; after that nothing was boardable, and a pod could reach a hull between two looks or before its interior was in,
  so the game's own impact left you at 0,0,0. Now: per frame (R.frame) while pc.Pawn.bADropPod; only the ship the pod flies
  at (PLAYER_BOARD_AIM 25 deg within PLAYER_BOARD_PREP 16000, or anything within PLAYER_BOARD_CLOSE 4000), one interior
  loading at a time, max 6; free interior slots listed once a raid. The pod's last nearest hull is remembered (S.podShip):
  if you end up in the void within VOID_BOARD_RECENT of that, rescueFromVoid boards THAT ship (loading its interior if
  needed, VOID_BOARD_WAIT 12 s) instead of sending you home.
- Wall spawn: breachInto put you AT the breach transform, which is in the hull wall ~5 m up. Now breachLanding: navmesh
  floor by a breach point that joins up with the inside (joined), else floor at the dock starts; with no navmesh yet and
  the pod at the hull (PLAYER_BOARD_FORCE 250) or from the void after 2 s, the ShipDockOnePlayerStart spot. The home rescue
  uses the same landing.
- Verified (bridge/bx_test.sh <screens>, t_voidhit.lua, t_onfloor.lua; t_podto now keeps its hull in _G.POD_HULL): pod
  stepped at a hull -> boarded the Crow's Due (Capital interior), standing on floor in a room, walking mode; void after an
  "impact" 2500 from the Widowmaker -> out inside it 6 s later, on navmesh, in front of the cockpit door. BOTH came in at
  the dock start ("navmesh isn't ready"): the breach fires the moment the interior is paired, before its navmesh builds, so
  the breach-point floor path (breachLanding's first branch) has NOT been seen in game. Not seen: a real F pod flight.
- Stutter: not the director (ticks over 25 ms: 0-4 per 10 s, none at rest) while frame gaps over 200 ms came 8-19 times
  per 10 s. Measured during the test: 31.6 GB RAM, 0.48 GB free, commit 57.1 of 58.2 GB, 100-1900 pages/s; the game had
  15 GB private but 7.8 GB resident, WoW 12.7 GB private. The machine was paging. Likely what "most runs, not all" was
  (WoW open or not); NOT confirmed on the user's own runs. Small director costs removed anyway: addInteriorNav's two
  scans (~90 ms per interior) are cached per raid. bridge/profile_on + profile.txt is the way to check a real run.
- release/ rebuilt with these changes: MaraudersOffline-20261113.zip (322 files, 88 MB; the 20261108 zip is still beside it). Save restored from backend/state.before-board-fix-test.json after the tests.

## Target switching, crew left behind at airlocks, stutter check (2026-11-13, evening; user report after a Navy Outpost raid)
- Ignoring the enemy beside you: main.lua updateBots only perceived while NOT fighting, so a bot locked on a far foe never
  looked again (a crewmate and a soldier side by side, each shooting someone across the room). Now, while fighting, every
  RETARGET_EVERY 1 s a bot switches to a hostile within RETARGET_NEAR 15 m and under RETARGET_RATIO 0.5 x the current
  foe's distance that is in its line of sight or fighting it ("X turns on Y at 6 m (was fighting someone 16 m off)").
  Applies to everyone (soldiers, rivals, your crew). Seen in game: a soldier turned on Sputnik at 6 m from a foe 16 m off.
- Crew stuck behind airlock doors: airlock chambers are off the navmesh, so a follower can't path through one at all;
  the old catch-up only fired past REJOIN 50 m. crew.lua cutOff: a follower more than STUCK_SLACK 4 m past their follow
  distance who hasn't moved STUCK_MOVE 1.5 m for STUCK_SECONDS 4 s is brought to you out of your sight (or after
  STUCK_SEEN_SECONDS 12 s regardless). Both catch-ups wait while YOU stand in a chamber (rivals.lua R.inAirlock, the
  chamber box turned by its yaw; lock entries now keep box), because the floor nearest you could be either side of the
  doors. Verified (bridge/st_test2.sh + t_crewto.lua + t_meaway.lua): crewmate put in Navy Outpost's chamber, you 26 m
  away -> "Tova was left behind 28 m back (4 s without getting anywhere): catching up", 4 m from you after. Not seen: a
  real docking cycle with the crew (expect them to appear behind you a few seconds after you step out).
- Crew left at the airlock door (2026-12-05, #633; tested in game by teleports): a follower close behind you (under
  LOCK_BRING 15 m) stopped at the chamber's door, since the chamber is off the navmesh, and was shut out when the door
  closed. crew.lua: once you've stood in a chamber LOCK_JOIN 1.5 s, anyone not in it with you (and not fighting) is put
  in it behind you (bringIn), once per chamber visit (e.lockJoined = S.lockSince). Verified on Space_Alpha's Spaceport
  airlock (bridge/dir_eval.lua probes): Pavel 7 m off outside the chamber, me teleported onto its floor -> "Pavel came
  through the airlock with you (was 7 m off)", in the chamber 1.3 m from its floor; me 24 m back out on the station
  side -> "Pavel was left behind 23 m back (4 s without getting anywhere): caught up". Not seen: a real door cycle
  (airlock Interact from Lua does nothing), so whether 1.5 s beats the door's close wasn't watched.
- Stutter: bridge/st_test.sh (profiler on). Director stays small in a raid (a few ticks over 10 ms per 10 s, no object
  scans after the load), but the run is NOT a clean measurement: WoW was started mid-test (17:35, foreground, ~85% GPU)
  and fps fell to 4-10. The user's own raid (17:24-17:31) had Roblox started at 17:27 and 14 GB free RAM (no paging this
  time). Lobby: PgosOverlay_BP_C + MM_PlayerChar_C FindAllOf ~20 ms each, 6-8 per 10 s (lobby only). Next: a profiled
  raid with no other game open, or have the user turn on bridge/profile_on for one of their own raids.
- Save restored from backend/state.before-stutter-test.json / crew.before-stutter-test.lua (test hires Vera and Tova
  died/were hired only in the tests). Game folder left online.
- Stutter, second look (same evening; user: it happens with no other game open, Navy Outpost was a station both times,
  worst while flying). bridge/st_test3.sh (aboard 30 s, helm 60 s, then a station). WoW still open, so most windows ran
  at 5-25 fps; the one window the game had the machine (17:51:05, 89 fps, at the helm with the gunner firing) had NO
  gaps over 100 ms (worst 64) and the director never over 10 ms (rivals.frame ~0.8 ms/frame with the gunner).
  The profiler now also writes: Lua heap range and garbage collections, per-section ms + max (aim, minimap,
  rivalsFrame, gunseat, crewFrame, tags, update, rivalsUpdate), the turret swing hook's call count, the time of each
  gap over 100 ms within the window, and where you were (pawn class = on foot / flying, rivals.where, nearest station
  + distance, fps). Seen: swing hook ~45 calls a frame (every turret of the 7 hooked AnimBP classes in the world calls
  CameraRotation each frame; only AIMED ones do work), Lua heap 90-200 MB with a collection every ~20-30 s. Neither
  showed as a hitch in the clean window. bridge/profile_on left ON for the user's next raid (profile.txt);
  the test run's output is in bridge/profile.test-17-51.txt.
- crew.lua cutOff: only for followers within REJOIN, logs "caught up" only when rejoin found a spot (it spammed the
  line with you at 0,0,0 after a test teleport), and waits the full STUCK time again after a failed try.
- Stutter, third look (same evening, "keep testing"; stopped by the user, who will report when they see it again).
  WoW held ~90% of the GPU through every run, so frame numbers are not usable. Found:
  - Game-thread sampling (tools/profile/threadsample.py, now also prints "active" samples and UE4SS hot spots;
    tools/profile/threadcpu.py = per-thread CPU over a window): under WoW the game thread waits ~85% of the time.
    Of its active samples, UE4SS is on the stack in ~40-45%, with or without the turret swing hook
    (bridge/no_swing_hook skips registering it, test only): the hook is not what costs.
  - Flying with no station visited there was only 1 bot (garrisons spawn when you walk in), so the
    distant-bot animation idea was not testable: wake() sets every bot AlwaysTickPose + URO off. main.lua
    animDistance puts bots past ANIM_FAR 60 m from the camera back on OnlyTickMontagesWhenNotRendered + URO; it is
    OFF unless bridge/anim_far_on exists (not tested with a garrison alive).
  - Test hooks added: bridge/autofly ("<station name>" or "x y z": flies your hull there by AddMovementInput, every
    frame, facing it; untested: both runs' maps had no Navy Outpost in the survey); bridge/map_pin pins the map.
    Space_Solo_01 surveyed only Merchant x2 + Spaceport in one run; Navy Outpost was found in an earlier random map.
  - profile.txt now lists wakes, animSwitch, bots count. bridge/profile_on is ON for the user's next raids.

## Kill list, airlock crew, interiors from space, proportions (2026-11-13, ~20:30-20:55; user report)
- Kill list: the end screen lists your kills from PlayerState.InMatchStats ({StatName, StatAmmount}, +0x410), named by
  BFL_UI_Functionality:Translate_K_ForKillList (kdis): K_AIRaider Raider, K_AICommando Commando, K_AISAS SAS Operative,
  K_AISASCaptain, K_AICommandoMajor, K_AISecurity, K_AIPrisoner, K_AIMiner, K_AIBaron "Red Baron", K_AIMarine, K_AIWarden,
  K_AIRaiderBoss, K_AIBandit, K_AISASMajor, K_AIUACommander; K_Human = "Marauder", the only isPlayerKill (counts for
  AddKillToLeaderBoard). Rivals wear soldier bodies, so they were filed as guards. New killstats.lua: rivals.lua calls
  rivalDied() at a rival's death, update() (end of R.update) moves each new K_* addition to K_Human (pending 3 s; a
  rival killed by your crew files nothing and expires). UE4SS can rename/recount an element but not append (arr[n+1]
  and whole-array assignment both fail): pvepatch `pve_array_grow(TArray addr, elem size)` adds a zeroed element in the
  spare room (Num < Max; first allocation is Max 4), never reallocates. Verified: rename path, increment path, grow path
  (K_AISAS=2, K_AIRaider=1, K_Human=1), and the end screen showed "#4 Marauder". Calling Translate_K_ForKillList from
  the bridge at the splash crashed the game (out params of a BP library function): read bytecode with kdis instead.
- Crew vanishing in the airlock transfer: crew.lua put bodies away whenever rivals.where() was nil, and a station's
  airlock chamber can lie outside its navmesh box (+MATERIALIZE_MARGIN), so mid-transfer they were removed and rebuilt
  3+ s later somewhere near you. Now: playerPlace counts a station's chamber as that station; crew keep their bodies for
  TRANSIT_GRACE 15 s while "nowhere" on foot; standing in a station chamber with a follower > LOCK_BRING 15 m off (still
  aboard), they're put in the chamber behind you (ship side, clamped to the turned box) and walk out with you; arriving
  back aboard your ship, anyone > 15 m off rejoins at once. NOT tested in game (needs hired crew + a real docking cycle).
- Floating geometry: hiding the black shells (2026-11-06) left the interiors themselves exposed. Each interior has a few
  hundred meshes that never cull (CachedMaxDrawDistance 0) and up to ~9000 drawn past 100 m (rest cull at <= 100 m).
  New interiors.lua replaces main.lua's levelShells: per LevelStreamingVolume, shell cubes + the interior level's
  visible meshes with draw distance 0 or > 10000 (not the space map's own level). Camera inside (+1500): all shown at
  once (~67 ms for Navy Outpost's 8.6k, covered by the transfer); outside: hidden 1000 per frame. Space_Solo_01: 53
  shell pieces + 21302 meshes. Verified: from 300 m off Navy Outpost and Fortress only asteroids; camera inside Navy
  28203 visible, back out 20077. Not looked at: the interior by eye right after an airlock transfer.
- Female proportions (user): bust 8.3 -> 7.5, waist width 0.91/0.925 -> 0.93/0.94, depth 0.885/0.915 -> 0.905/0.93,
  seat 3.8 -> 4.5. 113 meshes rebuilt. Not looked at in game.
- native/pvepatch.dll rebuilt (old one: pvepatch.before-kills.dll). Save restored from state.before-kills-test.json; the
  test stand-in stopped; folder left online.

## Crew worth their price (2026-11-13; hire.lua H.profile/H.maxHp, crew.lua, tuning.lua)
- User: even the lowest-level crewmate should fight quite a bit better than enemy AI and have a good deal more health.
  Before: level 1 = the station soldier profile (the weakest enemy), level 4 = rival, 100 + 10 hp a level.
- Now H.profile(level) starts from the LIVE rival profile (difficulty preset and tuning included, so crew stay ahead on
  Very Hard too) and applies hire CFG.EDGE, level 1 -> level 5: miss x0.65 -> x0.4, reaction x0.65 -> x0.35, spot time
  x0.75 -> x0.45, hearing error x0.75 -> x0.45, sight x1.1 -> x1.3, hearing x1.15 -> x1.4, field of view +5 -> +15 deg,
  strafe >= 0.95. Health H.maxHp = BASE_HP 200 + HP_PER_LEVEL 25 a level (300 at 5); rivals/soldiers 100.
- Normal difficulty, offline (lupa): rival miss 0.35, reaction 0.15-0.35; crew L1 miss 0.23, reaction 0.10-0.23, 200 hp;
  L5 miss 0.14, reaction 0.05-0.12, 300 hp. The profile is taken when the body spawns (a preset change mid-raid applies
  to the next body). F3 "Your crew" tab: health at level 1 / per level, and aim/reaction/spotting edge at levels 1 and 5.
- Not yet seen in game: whether Health above 100 survives the game's own healing/med use on a bot (an earlier run showed
  a crewmate at 160 hp, so values over 100 do stick).

## Crew gunner reach, swing and click (issue 88; rivals.lua GUNNER_*, crew.lua ORDER_CONE)
- Reports: a level 3 and a level 4 gunner "only kept shooting ahead and not turning the turret", clicking a target didn't
  make them attack it, nothing to answer a stationary turret with. Hayley: mainly radius/range.
- What limited them: each turret type's crew range (60-95 m), GUNNER_ARC 120 deg, and the barrels' pitch (-15..10 deg)
  with TURRET_PITCH_SLACK 6: a target a little above or below was held ("pitch"), one past the arc or range was "arc" /
  "range", and an ordered ship out of range just got "too far, close in".
- Shells don't run out of range: every ship turret's shell (ProjSmallShell, Proj25mm, Proj75mmShell, ProjSmallMissile,
  ProjTorpedo) has InitialLifeSpan 0 (probed from the CDOs). The turrets' own limits: yaw +-60, pitch 0..15.
- Now for your gunner only (gunnerFire passes them to fireTurrets; rival crews unchanged): GUNNER_RANGE 1.75 x the type's
  range, GUNNER_ARC 170, GUNNER_PITCH_SLACK 30 (past the barrel's tilt the shell keeps the true pitch instead of the
  barrel's). A click picks the ship nearest your view within ORDER_CONE 25 deg (was 15). Both new settings are on the
  F3 "Ship guns" tab.
- In a fight (Pavel, level 2, gunnery 0.46, Starter Frigate): "engaging the Lucky Strike" a second after it attacked,
  held only for range at first (57% of checks while it closed), then firing (reload 99% of held checks), and it was a
  wreck 38 s later. A click on a stationary turret 103 m off (well below the ship) got "ordered onto turret", but your
  hull was disabled a second later, so nothing fired (right: the gunner stands down with the hull).
- Then: GUNNER_PITCH_SLACK 30 -> 45 (a turret below you as you pass over is 40-60 deg down), and the gunner now says when
  height is what stops them ("can't get the guns on the ..., too far above or below us"); before, a pitch hold was silent.
- Not done: a second gunner (only one crewmate is the gunner; they already work every turret on the hull).

## Crew all wore the Baron Cap (#195, 2026-11-19; gear.lua helmetFor, hire.lua)
- Report (Discord): recruits like "Rosco, Lv 3, Trench Shotgun / Baron Cap / Medic Bag", over and over; boss gear on
  recruits with starter guns.
- Cause: `Gear.helmetFor` swapped a helmet that didn't fit the recruit's face for **the single fitting helmet nearest
  in price**. BaronCap (3250) is mid-priced and fits every face in headfit.lua, so for bulky faces (UA masks, Hunter,
  Steel Worker) it was the answer to almost every mid-grade helmet. Simulation (lupa, every mid-band helmet 1500-4500 x
  every face): BaronCap was 14.5 % of crew helmets, 19.5 % of the swaps.
- Fix: helmetFor picks at random among the 4 fitting helmets nearest in price and never offers `G.SIGNATURE` pieces
  (BaronCap, WardenRiotHelmet); with `plain` (hire.lua) a rolled boss piece is swapped too. hire.lua's load swaps a boss
  cap already on a recruit or hired crewmate. Same simulation after: BaronCap 0 %, every result fits the face.
- Rivals don't use helmetFor (rivalbodies.lua picks a face to fit the helmet), so a rival can still wear one (1 of 31).
- Verified in game: a BaronCap planted on a pool recruit (Rosco, Hunter_Head_Artic) came back as BAHeavyHelmet in
  crew.lua after the mod loaded. Not looked at by eye in the lobby or in a raid.
### Direct host and join from the launcher (2026-11-19, evening; launch.lua, launcher CO-OP, #201)

Decision (#201): direct host/join first; the game's own lobby and party flow later, if ever.

- Launcher: **CO-OP** button in the saves header (the settings column is full at 150 %, #147) opens a dialog: "Host:
  friends can join my raids" writes `config/coop_host.txt` (on/off); it lists this PC's IPv4 addresses
  (`socket.getaddrinfo(gethostname())`, LAN and virtual adapters); "Join a friend's raid" + JOIN writes the one-shot
  `config/coop_join.txt` (and `coop_last.txt` to refill the box) and starts the selected save like PLAY. A plain PLAY
  deletes a leftover join file.
- Director, launch.lua: `launchMatch` adds `?listen` to the raid URL when hosting (log "co-op: hosting this raid").
  `M.update` at the main menu: with `coop_join.txt` present for 4 s, deletes it and runs `open <addr>[:7777]?PID=
  offline-<random>?PNAME=<base64 of the stand-in's display_name>?CREW=coop-<random>...` (log "co-op: joining").
  Deleted before connecting, so a failed join or the return from the raid doesn't loop.
- Tested in game (one PC, two copies, host on a throwaway save): host clicked PLAY on the splash, closed the Guide,
  START RAID -> "co-op: hosting this raid", Space_Alpha, UDP 0.0.0.0:7777 owned by the game. Joiner started with
  `coop_join.txt` = `127.0.0.1`: "co-op: joining 127.0.0.1:7777 as Marauder2" on its splash screen, file gone, the host
  sees a remote controller at once; the joiner's pawn came ~50 s later, **aboard its own ship** about 330 m from the
  host's, veil "YOU'RE ABOARD", ping 14 ms, gate countdown on its HUD. Launcher: `test_ui.py` covers the dialog (opens
  centred with the grab), the Host box, JOIN writing the file and starting with the address, PLAY clearing a leftover.
- Not tested: the launcher's JOIN button with a real game start (the file it writes was used by hand), a second PC or
  a virtual LAN, the Windows firewall prompt on the host, a join while the host is still in its lobby (it should fail
  back to the joiner's menu), whether the two players should share one crew (each gets its own: CREW=coop-<random>),
  playing the space raid together.
- Both copies of the game on one PC read the same `config/`: start the host's raid before writing a join file, or the
  host joins itself from its menu.
### A joiner's raid ends in its own save; the gate hooks were the host's (2026-11-19, evening; loadout.lua, #200)

Setup: host on a throwaway save (stand-in started first with `--dir backend\joiners\1 --name HostTest`, env
`PVE_BACKEND` pointing there, then `launch-offline.ps1`; `Start-Standin` sees the port taken and leaves it), raid
`Spaceport_01?listen`; joiner `launch-joiner.ps1 -N 2`, `bsend.sh bridge2 join`. Every mod on in both.

- **Extraction, joiner (works):** the host called the joiner's `SIGISInventoryComponent:Client_GetOutWithLoot()` (the
  server-to-client RPC the game sends when a player gets out). The joiner's director logged "extracted with 4 item(s)",
  went to its menu, and its own stand-in wrote the 4 kit items back plus XP. The host stayed in its raid; its backend
  got no request. A client RPC called on the host for a remote controller does **not** run the host's Lua hook.
- **Death, joiner (works):** `GameplayStatics:ApplyDamage(joinerPawn, 5000)` on the host: the game's own death flow
  sent the joiner to its menu, its stand-in logged "ship lost", the kit stayed out of its stash (lost). Host unaffected.
- **Bug, fixed:** `Server_EnterEvacRaidVolume` is a server RPC, so a joiner entering a space gate runs it **on the
  host**, and the host's hook wrote `ship_gate.txt` = 1 into the **host's** backend: the host's `raid_out.ended` became
  true (state.json rewritten one second after the joiner's call). A host who then quit or crashed lost their kit
  instead of getting it back (#49); seen happen to the test host after a restart ("raid start: took []").
  Fix: the gate hooks (`Server_EnterEvacRaidVolume`, `LeaveEvacRaidVolume`) act only when `ctx:get():IsLocalController()`
  isn't false. A joiner's client never executes the server RPC, so `EnterEvacRaidVolume` (which clients run, and the
  host runs too thanks to pvepatch "Space gate extraction") is hooked as well, same filter.
- Verified after the fix (relaunch of both): joiner's `Server_EnterEvacRaidVolume` -> host state.json untouched,
  `ended` stays false; the host's own `Server_EnterEvacRaidVolume` -> host `ended` true as before.
- Lua-initiated calls of a native UFunction did not visibly fire its native hook in one test (the host calling
  `LeaveEvacRaidVolume` on the joiner's controller left no trace); the RPC that arrived over the network did.
- **Not verified:** the joiner flying or walking into a real gate (so the `EnterEvacRaidVolume` hook on the joiner is
  unexercised), a joiner's own ship (one ship, two players is undefined), the host's bots fighting the joiner, the
  joiner looting, two PCs.

### A joiner aboard the host's ship (#214, 2026-11-19; launch.lua joinPending, veilUntilAboard)
- The host's ship interior (`RaidSpaceshipInside`, FrigateInside_Starter_C) carries `ShipCrew` = the host's `CREW`
  option (`solo1`); `RaidPlayerController.Crew` is empty offline. Joining with `CREW=solo1?CPT=0` (the host's crew, not
  its captain) puts the joiner **aboard the host's ship**: spawned 8-9 m from the host, one player interior, one
  Rustbucket. With its own crew id (the #201 join) the host's game made the joiner a ship of its own 330 m away.
- launch.lua's join now sends the crew from RAID_OPTS (the same in every install) and CPT=0.
- The joiner's loading veil waited for `world.AuthorityGameMode`, which only the host has, so it timed out ("aboard
  after 90s (gave up waiting)") and ran the client at 20x time dilation meanwhile. Now a joiner (no game mode) is ready
  once its pawn exists and the level has streamed, and never touches time dilation. Tested: "aboard after 13s"; the
  joiner's screen shows the ship interior and the gate countdown.
- Seen, not looked into: the joiner's minimap panel draws as an empty dark box.
- Not tested: both players flying / manning turrets, docking and breaching together, extracting through the gate
  together (which save gets the ship), the host's hired crew with a second player aboard, rivals treating the joiner as
  the ship's crew.

## Crew update failed on a hurt crewmate (#224, 2026-11-20; crew.lua, rivals.lua)
- #42's log: `[crew] update failed: crew.lua:208: bad argument #5 to 'format' (number has no integer representation)`.
  The "is with you" line formatted m.hp with %d, and m.hp is copied from the bot's live Health (a float), so a hurt
  crewmate following you into a new place threw there and cut that crew update short. Rivals' "is in" line had the same
  %d hp. Both are %.0f now. Lua's %d refuses any float with a fraction: keep it for counts, never for game floats.
- Verified with lupa: the old format string with 212.4 throws that exact error; the new one prints "212 hp". Not run in
  game (the test save has no crew).

## Dismissed crew leave for good (#303, 2026-11-21; hire.lua dismiss)
- Report (Discord, acidbase): hire a placeholder, the recruit you want appears, dismiss someone to make room, and the
  one you wanted vanishes. Cause: hire() appends a new recruit at the END of the 8-slot pool; dismiss() put the
  crewmate back at the FRONT and cut the pool back from the end, so the newest recruit was the one dropped.
- Fix: a dismissed crewmate is gone for good, like one who dies (the reporter's choice; DISMISS already asks "SURE?").
  The pool is untouched. Message "X left the crew for good".
- Verified (lobby, throwaway save, crew file backed up and restored): recruit 1 (Rosco) moved into the crew with
  hire()'s bookkeeping from a probe (a fresh recruit, Uri, appended at the bottom), then `dismiss Rosco` through
  bridge/crew_cmd: "Rosco left the crew for good", the pool still 8 with Uri last, Rosco gone from crew.lua.
- Seen on the way, not chased: the crew_cmd `hire` test command read the cash as 0 (pc:GetCash() on the controller it's
  given) while the lobby showed 122,086, so hiring through it refused; a real click on HIRE wasn't tried.

## "Go there" order, G (#627, 2026-12-11)
- G on foot in a raid (crew.lua `C.goTo`, bound in main.lua): a line trace from the camera along your view, up to
  `GOTO_RANGE` (60 m), put on the navmesh (`K2_ProjectPointToNavigation`, 3 x 3 x 5 m box, play areas respected), then each
  living crewmate gets `holdAt` there, spread on a golden-angle spiral `SPACING` apart by place in line, and `S.holding` is
  set: the existing H hold logic walks them there and back to it after a fight. H then sends them back to follow you.
  Nothing hit in range: "Crew: too far, can't see where"; no navmesh near the hit: "Crew: can't get there".
- The trace starts 80 cm ahead of the camera: from the camera it hit the player's own `head` component at 0 cm, with the
  pawn in the ignore list (the Lua table ignore list doesn't seem to take). Also for tests: the camera's yaw follows the
  pawn, so turn the pawn (`K2_SetActorRotation`) as well as `SetControlRotation`.
- Testing hooks (bridge/crew_cmd, hire.lua): `goto`, `hold`, and `pay` (pays the wages as the lobby launch does, so a raid
  opened from the bridge brings the crew).
- Verified in game (Spaceport_01, Pavel and Vera): aimed at the floor grating 7 m off, "go there: 2 sent ... (8 m away)";
  12 s later one stood 0.5 m and the other 1.4 m from the spot; they stayed there with the player 6-7 m away; `hold` ("Crew:
  on me") brought them back to following. Not tested: the key itself (the bridge called the same function), a long send
  (30-60 m), a fight while holding at the spot, the two "can't" lines.

## crew.lua overwritten, free hires (2026-12-25)
- A crew.lua that didn't load (cut off mid-write, a typo) counted as no crew, and the next save wrote an empty roster over
  it. It is now kept as `crew.damaged-<date>.lua`, and saves are written to `crew.new.lua` and swapped in.
- payWages took $0 as "cash not read yet", so once a wage emptied the bank the rest of the crew came free. After a wage
  has been taken in this launch, $0 is believed.
- Checked outside the game only: a script that fails before the change and passes after it, plus the repo's own tests.

## New recruits button (#724, 2026-12-31)
- The HIRE tab has NEW RECRUITS $250 beside the title (hire.lua `newFaces`, `CFG.REFRESH`): it swaps all 8 recruits. It costs
  half the cheapest hire because a free one would be clicked until an Ace turned up (5 % a recruit, so about a third of
  refreshes show at least one). Greyed out in a raid or when you can't pay. `bridge/crew_cmd` line: `refresh`.
- Tested in game, 2026-12-31: eight new recruits for $250 (999,999,999 to 999,999,749), greyed out on the title screen with
  $0. The cash line beside it was narrowed in the same change so its "wages owed" text can't run under the X; that text
  itself (only shown when you can't pay your crew) was not seen in game.
