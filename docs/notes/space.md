# Space maps, stations and interiors

Space raids: matchmaking into your ship, flying and docking, the space gate, loading, pods and breaching, stations and interiors, mines, salvage, the minimap, level props.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Start Matchmaking -> space raid in your ship (WORKING, 2026-10-30)
- The lobby's START MATCHMAKING is the crew captain's launch button (Crew_LaunchToMatchBtn_SubWidget_Captain on
  SIGIS_MenuMain; you captain a crew of one). It sits on top of the solo button (MM_LaunchToMatchMain_SoloPlay,
  whose press -> SIGIS_MenuMain.LaunchGameSolo -> SIGISGameInstanceGraphQL::AwsWs_StartMatchMaking over the game's
  own AWS websocket). The captain path goes through PGOS crews. Both are dead offline: the lobby searches forever.
- Director: with bridge/offline_backend, the captain button's press (hooked from update() once the menu widget
  class is loaded) or AwsWs_StartMatchMaking starts a 4 s "search", then `open /Game/Maps/Space_Solo_0N` + the raid
  options. Second press during the search cancels. Crew/raider configurations would pick the crew/raider maps.
- Space maps (SpaceGameMode_C, RaidGame_Space, ISASpaceGameMode) need nothing extra: after the 15 s warmup the
  game mode spawns the starter frigate (FrigateInside_Starter_C inside, Ship_StarterFrigate01_Pawn_C outside, from
  /Game/Data/FrigData) and the player pawn in its cockpit; the "Space gate arrives in" timer runs. No backend calls.
  Until then you'd see open space, so the director holds the camera black (SetManualCameraFade) until pawn + ship
  + streaming levels are in, then fades in. Space maps get the loadout/checkout and extraction, no soldiers/navmesh.
- In-ship RPCs for later (RaidPlayerController): ServerDeploySpaceRaid, ServerDeployShipFromHanger, ServerLandFrigate,
  ShipDockingToStation, ShipBreaching, EvacRaid, LeaveSpaceRaidVolume.
- Hooking gotchas found on the way: hooking hundreds of Blueprint functions at once corrupts UE4SS's function map
  (FMallocBinned2 "unrecognized block" / AV at 0x70) - hook a handful. Inside a hook callback the bridge's `reply`
  isn't visible (it's only in the command's environment): log to a file or capture reply in a local first.
  Calling widget functions (GetVisibility...) on non-widget objects crashes. PostMessage clicks don't reach the
  game (UE reads the real cursor). Hovered widgets: UserWidget:IsHovered() from a menu tick hook.
- 2026-11-16 (issue #55): offline the button reads START RAID (lobbylabel.lua). The label is TextBlock_31 of
  Crew_LaunchToMatchBtn_SubWidget_C (Captain and Crewmember copies), with no variable of its own;
  UWidgetTree::FindWidget isn't callable from Lua, so it's found as StaticFindObject("<button path>.WidgetTree.TextBlock_31").
  Paths are kept, not objects, and looked up again each second. It's set again whenever it
  differs (in case the game rewrites it). Text_CoreState (CANCEL MATCHMAKING, shown for the 1 s "search") is left alone. Tested: "lobby: launch
  button relabelled START RAID (2)" at boot; a raid starts from it as before.
- Lobby QUIT tab (2026-11-16, issue #50): quit.lua adds a tab of the top bar's own kind (MM_CoreMM_TabBtns_C,
  WidthToUse/HeightToUse from SOCIAL, Which_CoreMenuState 99 so the bar never selects it) to HorizontalBox_Core_MM_Tabs
  after SOCIAL; it lays itself out. Same click-twice confirm ("SURE?"), then QuitGame. A button added to the
  overlay's MainCanvas didn't show (CanvasPanelSlot:SetAnchors with a Lua table was ignored, the position landed off
  screen), and probing that canvas crashed the game: calling a method on a null UObject wrapper (a root canvas's
  .Slot) is an access violation inside UE4SS that pcall can't catch, so check IsValid() before every call there.
- quit.lua keeps both menus' widgets as object paths now, not objects (the pause menu's were held across raids and
  checked with IsValid each frame after a map change). hire.lua H.reset() also clears the tick controller
  (H.lastPc): quit.lua and invkeys.lua ask for it before the frame's H.tick, so on a new world's first frame they got
  the old world's controller. (tickPc was declared below H.reset; moved up so the reset clears the real local.)
- Tested: lobby "QUIT tab added", one click -> SURE?, two clicks -> "Quit Game from the lobby", the game exited, no
  crash reporter; same boot through a raid: pause menu QUIT GAME -> CLICK AGAIN TO QUIT -> quit.
- Choosing the map (2026-11-16, issue #54; mappick.lua): the lobby's REGION picker (Crew_MatchmakingTypeSelect_Widget,
  WrapBox_RegionList) holds six SIGIS_MatchmakingRegion_Subwidget_C, region 1..5 and 0 (USA WEST, USA SOUTH, EU
  CENTRAL, ASIA NORTH, ASIA SOUTH, USA EAST) -> SOLO 1, SOLO 2, ALPHA, BETA, CHARLIE, DELTA, plus a RANDOM button of
  the same class (region 99) added to the WrapBox. Findings: the game re-creates the six each time the picker opens
  (the old ones stay valid, hidden), so new ones are caught with NotifyOnNewObject and dressed on the next frame;
  it disables "bad ping" regions and offline every ping is 999, so only two were clickable (Btn_MatchmakingSetting /
  widget SetIsEnabled(true)); the ping row "(999ms)" is a HorizontalBox around Txt_PingValue (collapsed); a click on
  the region already selected doesn't fire, hence the RANDOM button; the choice is stored in
  SIGISGameInstancePGOS.ActiveMMRegion, whose default 0 can't mean "untouched", so the click is read from a hook on
  the button's own BndEvt ... OnButtonPressedEvent instead. RANDOM closes the picker itself
  (Crew_MatchmakingTypeSelect_Widget_C:FORCE_CLOSE_MatchmakingAndRegionSelect: the game's buttons close it through a
  delegate their parent binds). The box (SIGIS_MenuMain Txt_PGOS_Matchmaking_WhichRegion and _CrewMember) and the
  settings widgets' copies show the pick or RANDOM MAP. onStartMatchmaking uses PveMapPick.map() before map_pin.
  Lua pitfall hit: `(a == b) and nil or c` is always c. Tested: ALPHA picked -> raid on Space_Alpha; remembered over
  a restart ([ CHARLIE ], box CHARLIE); RANDOM -> picker closed, box RANDOM MAP, config/raid_map.txt removed; BETA ->
  raid on Space_Beta.
  Details (2026-11-16, later): each button shows "solo map" / "crew map" in its ping row (its "(" and "ms)"
  emptied) and a hover tooltip, UMG's own (UserWidget:SetToolTipText, set once per button address): the map, its kind
  and the stations seen there (from the "[rivals] stations:" log lines and the NOTES survey); RANDOM's says it picks
  any of the six. Checked: tooltip shown on hover over CHARLIE, three lines.

## Flying the ship; interaction offline; per-update cost (2026-10-30)
- F at the helm did nothing and no "F" prompts showed: SIGISCharacter::InteractionDetection (sets
  LastInteractionActor/Comp, which the native Use -> 0x8fdf80 needs, and drives the prompts) runs from a timer the
  server's player setup starts; offline nothing does. The director runs it 10x/s for the on-foot PlayerPawn_C.
  Then F at the helm hands the frigate (Ship_StarterFrigate01_Pawn_C, AI-possessed until then) to the player
  controller and F exits again - all native, nothing else needed.
- PERFORMANCE RULE: FindFirstOf/FindAllOf scan every UObject: 30-45 ms each in this game. The director did two per
  0.5 s update (player controller + PGOS overlay sweep) = an ~85 ms hitch twice a second (ship flight stuttered).
  Never call them per update/tick: take the controller from the ticker, world.AuthorityGameMode, pc.MyHUD, and cache
  per raid (navMesh(), gunItem()). The overlay sweep only runs in a map's first 30 s. Verified after: worst frame
  11 ms over 270 frames of flight (was 85-92 ms every 0.5 s).
- Space look: Space_Solo_01 streams every raid location (Spaceport_01, MerchantShip_01, Navy_Outpost_01,
  Fortress_01) and AI frigate interiors (Strike_/Fast_Frigate_01_Ai_Interior) as LevelStreamingAlwaysLoaded
  sublevels at their own coordinates (raids around +15k..+63k X; the flight area is negative X). Their
  ExponentialHeightFogs and Fortress's unbound PostProcessVolume apply world-wide and UE4 draws one height fog
  (first registered): one run looked fine, the next was pale blue "underwater" (Strike frigate interior fog,
  colour 0.64,0.91,1.0). The space map itself has no fog. Director: per space raid, collect sublevel fogs +
  unbound PPVs once (when ready), all off; switch on only the nearest sublevel's within LEVEL_EFFECT_RADIUS
  (40k) of the camera. Note: a sublevel actor's GetWorld() is the sublevel's own UWorld, not the space map's.

## Docking at a station (WORKING, 2026-10-30)
- Flow: RaidDockingComponent::FrigateDocking (authority; 0x17d33c0) sets pc.DockedVolume (+0xC60) and an unnamed
  docking flag (+0xC38), then ClientStartAbility(10 = FRIGATEDOCK) -> Ability_Frigate_BoardStation (moves the
  ship, fade to black, area name, NetworkSyncPoint OnSync). Client half: ClientFrigateDockingToStation (0x18264a0,
  clears +0xC60/+0xC38). Server half: RaidPlayerController::FrigateDockingToStation (0x182e990: uses
  DockingStationForDroppod or DockedVolume -> SpaceshipInside dock, then Docked()).
- Standalone: one controller, ability takes only the client branch, and the client clear wiped the server's
  DockedVolume -> "docking animation" then nothing. Director: pre/post hook on ClientFrigateDockingToStation keeps
  DockedVolume and calls FrigateDockingToStation. Verified: dock, airlock, on-foot station level, native AI there.
- Same server/client pattern likely for undocking (Ability_Frigate_ExitStation, FRIGATEUNDOCK/FRIGATEEXIT),
  drop pods (Ability_DropPod_*) and breaching: check ClientXxx resets of server state first.
- Interesting natives: ClientStartAbility(EInteractionAbilityTypes) on RaidPlayerController starts these.

## Giant shapes in the space sky (2026-11-06)
- Cause: raid interiors are always-loaded sublevels at their real coordinates, each wrapped in a black shell of thin Cube
  meshes (M_FullyBlack, ~200 m), plus fog cubes and large light panels. Their small props cull with distance, these big
  cubes don't, so from open space they hung in the sky as flat black plates, only when you faced that way. Seen on
  Spaceport from (-30000,22800,8000) and (25000,30000,9000). The runtime NavMeshBoundsVolumes were NOT it (vis=false).
- Fix (main.lua levelShells/updateLevelShells): every Cube with scale >= 10 inside a LevelStreamingVolume's box is hidden
  unless the camera is inside that box (+1500). SetVisibility only, collision stays. 53 pieces in 7 locations, collected
  once when the map is ready (walks all ~95k static meshes, ~3 s, under the veil). Verified: plates gone in both photos;
  Spaceport 19/19 visible inside, 0/19 outside. Whether windows look right from inside was not checked by eye.
- Left alone: ForceField_Mat sheets (Plane, ~120 x 160 m scale, Z 2106 and -23002 around the Spaceport exterior at
  X -88000) and 108 spline_blocker panels: a translucent barrier, probably also the 2 pale squares seen from
  (-30000,22800,8000) (not proven: spline components all report the same origin). The black box at the map origin
  (~20 m, no volume) doesn't render at range. Node_SpacePortWhitebox_01 (-90000,0,-5700) is the real station exterior.
- Tools: bridge/t_cubes (big meshes), t_view (a CameraActor view, no player move), t_ray (which meshes project onto a
  screen rectangle), t_shellvis, t_vols. The sky differs per run: compare geometry, not colours.

## Space gate extraction (WORKING, 2026-11-06)
- Flow: at 300 s (gm.TimeTillEvacSpawn, RemainingTime 1200) the game mode spawns EscapeZoneSpaceGate_C (SpaceEvacToSpawn, a
  RaidPlanetEvac) at both EvacSpawnPoint_C; gs.EvacSpawned true, pc.ClientEvactriggered. All of that already ran offline.
  Calling it early: the stations' UA_SpaceGateTrigger01_C consoles call SIGISGenericActor::TriggerSpaceEvacReady
  (0x9a1720 -> game mode vtable +0x920); `t:TriggerSpaceEvacReady()` from Lua saves the 5 minute wait in tests.
- The gate's Blueprint, on overlap: cast to RaidCharacter, GetController, cast to RaidPlayerController,
  EnterEvacRaidVolume (impl 0x182c210). So only a character a player controls counts: an unpiloted ship does nothing.
- The bug: EnterEvacRaidVolume stops at `cmp Role,3 ; je return` (0x182c23e). Only a client went on to EvacRaid +
  Server_EnterEvacRaidVolume. pvepatch "Space gate extraction" NOPs it (20/20). The server half (0x183e160) is intact.
- Verified with an item in the pocket: pod into the gate -> Client_GetOutWithLoot -> "extracted with 1 item(s)", item
  written to the backend inventory. Piloted ship into the gate -> Client_GetOutWithLootAndShip, item and xp written, menu.
  (Two test bandages, pve-test-*, are in the stand-in's stash.) Gate entry was by teleport, with no jump cinematic
  checked, and whether the ship itself is kept was not checked.
- Pods: DropPodHatch_C (ARaidFrigateShuttleControl). Launching from the bridge is NOT the real path: hatch:OnUsed(pawn)
  leaves pc.DroppodLevelLauncher (+0xc58) null, and the pod starts near 0,0,0 or at garbage coordinates (seen 1.5e16, 6.6e34)
  and a second use in the same raid did nothing. SimulateInputKey F did nothing unfocused, ServerUse needs
  LastInteractionActor on the same frame. Launched by real F in play, pods reached the gate (the user did), so this
  looks like the shortcut's fault, but that isn't proven. On launch the on-foot pawn parks hidden at 0,0,0 with its gun.
- "Massive uzi on the pod" (user report): NOT reproduced. Ruled out: equipCarried (on foot only), pod weapon (none, no gun
  components, 5 skeletal comps only), held rifle (stays hidden on the parked pawn), summoned InGame_BowGun_50Cal actors
  (they stay at the player's spot, assigned to ships, and don't render there). Note the bow guns aren't moved to their
  ships at all. Test scripts: bridge/t_pod, t_podgate, t_pilot, t_shipgate, t_armme, t_gunwhere, t_evachooks(2), t_evacstate.

## Faster space raid loads (2026-11-06)
- Timeline of `open Space_Solo_01` (bridge/loadsample.ps1, t_loadstate.lua): real work (disk, CPU) done in ~20 s. WaitingToStart,
  then InProgress, then 45 game seconds with 0 MB read and no ship or pawn, then both appear at once: 65-66 s open to aboard, and
  the same on every run. Not the backend (silent in that gap), not a Blueprint delay (no float constant in the game mode or map),
  not a constant in any of the 284 SetTimer calls (0x348fba0), not gm:RestartPlayer (runs, does nothing early), not
  RaidWorldProcManager::TimedSpawning (0x18befa0, one shot). The timer itself was NOT found.
- Fix (main.lua veilUntilAboard): the wait is game-time, so SetGlobalTimeDilation(CFG.LOAD_TIME_DILATION = 10) for the whole black
  veil, back to 1 when pawn + ship + streaming are ready, and on giving up at VEIL_MAX. A new map starts at 1 anyway. Same
  simulated seconds, less real time. Rivals only start once the player exists, so they aren't ahead.
- Result: open to aboard 17-20 s (3 loads, "aboard after 8-9 s"), was ~66. Arrival vs. normal speed (2 loads each, bridge/t_arrive.lua):
  raiders 13, 13 vs 16, 13; item actors 1052, 1036 vs 1041, 1040; hull 575, hp 100, time dilation back to 1.00, no ship at bad
  coordinates. Raid clock on arrival ~1440 vs ~1448: up to 0.5 s of update lag x 10, so ~8 s more of the 1500 s gone.
  Played after a fast load: rivals launch/dock/attack, Fortress garrison, fights, gate extraction with item and xp saved. Not seen on
  screen by a person. A station's own defenders weren't checked after a fast load (the Fortress has none).
- Raid maps opened directly aren't touched: the veil only runs on space maps.
- Missing health at raid start (tester report, 2026-11-15): the pawn spawned while the load still ran at 20x, since
  veilUntilAboard only looks every UPDATE_SECONDS (10 game seconds at 20x). It arrived with Health 97 or 85 and
  totalTallyHealthBurn 3 or 15 (burned: the bar's white segments stay short), set between two frames with no
  ReceiveAnyDamage, so the landing in big physics steps. At LOAD_TIME_DILATION 1: Health 100, burn 0, but ~50 s slower.
  Fix: onTick (per frame) sets the speed back to 1 from CFG.SPAWN_SLOW_AT (40) match seconds, or as soon as a pawn
  exists. Two raids after the fix: 100 HP, burn 0, aboard after 13 s and 15 s.

## Raid loading screen (2026-11-06)
- Style from trailer/make_trailer.py: Bahnschrift, orange (255,138,36), tracked title with an orange ghost edge, rules, lower-left
  bar captions. Bahnschrift isn't in the game and Lua can't add a font, so all text is pre-rendered: trailer/make_loading.py ->
  assets/loading/ (backdrop, cap_world/match/ship/ready, travel). Runtime: KismetRenderingLibrary:ImportFileAsTexture2D(pc, path)
  + Image:SetBrushFromTexture. Re-run the script to change wording.
- loading.lua: full-screen UMG over the veil, shown from veilUntilAboard; stage and progress from what the load is really doing
  (main.lua loadProgress: streaming levels, match state, then the match clock over the 45 game second spawn wait). Fades out as
  the game fades in. Art scales to cover, so a window that isn't 16:9 crops it.
- The game's own travel screen is the AsyncLoadingScreen plugin, drawn on its own thread (Default__LoadingScreenSettings, picture
  /Game/LoadingScreens/Screen3 by soft path). Pointing Background.Images[1].AssetPathName at a runtime Transient texture works: paths
  resolve to objects in memory. Loading.arm (launchMatch only) does that, blanks LoadingText, moves the pistol away
  (TransformTranslation.X) and clears the Classic footer strip's tint; Loading.disarm restores all of it on the next world, so
  other travel (extraction, back to the menu) keeps the game's screen. Only via the lobby button: a bare `open` isn't armed.
- launchMatch waits 0.3 s before `open` so the screen draws. CRASH found by testing the real button: widgets shown in the menu die
  with that world and Loading.tick then read them on the new world's first frame (AV in UE4SS, every launch). Fix: Loading.reset right
  after `open`, and the screen stores its world's address; a tick from another world drops it untouched. Test launches through
  bridge/t_launch.lua (presses the lobby button), not `open`.
- A crash leaves the DLLs mapped briefly: launch-offline's copy can fail with "user-mapped section open"; wait and retry.

## Task minimap (2026-11-06, minimap.lua)
- Keys, all handled by UE4SS binds in main.lua: N shows or hides it (saved in config/minimap.txt), M switches small map / full overview, B follows the next task. `bridge/minimap_cmd` takes toggle, expand, next. REAL KEY PRESSES NOT TESTED: every check went through that file (the game window never had focus).
- Small map top left (the game's contract cards and gate timer fill the top right), heading-up. Overview centred, north-up (+X up), with every task listed. Widgets sit at viewport order -1, so inventory and Esc draw over them. pc.bShowMouseCursor is true during play here: useless for "a menu is open".
- Tasks: GetAllMissionsForRaid once, GetAllMissionsForChapters(gi.PrologueChapter.Chapter)[ChapterStage + 1], live progress in gi.ActiveMissions / PrologueChapter.Progress, then a "leave through a gate" task. pc:GetGameInstance() throws from Lua: use FindFirstOf("SIGIS_ExampleGameInstance_C"). GetCurrentChapterMission throws too.
- Places: contract actors (missions.lua, now with .level) and station airlocks grouped by level name. A level is present on this map if its first 5 letters match a Node_* class holding RaidDockingComponents (TAG_KEYS prison -> penal for RaidTag). Stations change per run: Node_PenalColony and Node_RebelBase sit at the same coordinates on different runs. Mini Mine and Merchant have no RaidUseableAirLockComponent.
- Stages (stage()): on foot in your ship -> helm or airlock; flying -> nearest dock of the station, with a bearing in words; in the right station -> navmesh route to the spot; wrong station -> back the way you came in (S.entry). Docked = home.CurrentDockingVolume (home.CurrentDockingVolume's owner names the node); ARaidFrigateStationDock.MyDockedShip stays null. The gate spawn time is RemainingTime - 1200.
- Routes: FindPathToLocationSynchronously, 1 ms for 18000 units. IsPartial is true for every contract object, because they stand off the navmesh: only count it if the route ends over 500 from the spot. ProjectPointToNavigation 8 us per call, and it only looks a short way up and down whatever extent you pass, so scanning from above the top floor finds nothing.
- Floor plans: flood fill over navmesh cells (100 units) from known spots, 2 ms per frame, 2-25 s per place, once. PNG only: ImportFileAsTexture2D returns nothing for BMP. Written by a small stored-deflate encoder in Lua, cached as assets/minimap/<level>.png + .txt (size). Your ship: ship_<interior class>.png, stored relative to the airlock. Floors merge, the highest wins, so a route can cross rooms on the map that are on another level ("up a level" in the text).
- Verified in game by bridge scripts (screens only): ship, flying, station, overview, gate markers, docked at the target, docked elsewhere, wrong station, hide and save, 90 FPS with the map open. Not verified: walking through a real airlock with the map (airlock Interact from Lua does nothing; stations were entered by teleport), AI frigate targets that fly around (place.hull), Destroy contracts (no marker unless a contract actor carries the tag), the first-raid overlap with the loading screen by eye.
- Minimap "doesn't show up" (2026-12-05, #631; tested in game): N hides it and saves "hidden" in config/minimap.txt for
  every raid after, with nothing on screen saying so; this PC had it hidden too, and N brought it back drawing fine. Now
  10 s into a raid with it hidden, the hints panel says "Minimap hidden: press N to show it" (hints.lua M.note: one-off
  lines for this world, not saved as seen, shown even with HINTS off; ClientMessage text never shows). Seen on screen.
  Whether the reporter's was hidden is not confirmed. Seen while testing: the crew health line under the minimap
  overlaps the guide's "N m to go" line.
- TESTING TRAP: a raid start takes the active ship out of the save (checkout) and only a gate puts it back. Closing the game mid-raid loses it. This test lost the Vanquisher; restored by putting that one inventory key back, stand-in stopped (backend/state.before-vanquisher-restore.json is the save without it). Back up backend/state.json before a raid test, and restore it after. bridge/mm_restart.sh, mm_launch.sh, mm_tour.sh do NOT do that for you.
- Land raids (the F9 test raid; 2026-11-15): locate() did `hull = valid(home) and home.SpaceshipToPairTo`, false with
  no ship, and valid(false) threw every frame ("minimap failed ... attempt to index a boolean value", ~24 lines/s in
  UE4SS.log; the minimap never drew there). Fixing only that line made survey() retry its 3 FindAllOf scans every 5 s
  all raid instead (land maps have no stations, so it finds 0 places; worst frame gap 87-94 ms vs 12-21 ms). M.tick now
  returns early off space maps.
- Extra markers (2026-11-21, #326 first pass; luacheck only, NOT tested in game): grey X where enemies you killed fell,
  a bag where you dropped an item with J, blue dots for living crewmates. On foot only, only marks made in the place
  you're in, only inside the map (no edge clamping); CFG SHOW_KILLS / SHOW_DROPS / SHOW_CREW, MAX_KILLS 40,
  MAX_DROPS 20 (oldest dropped). Copied vectors only, kept per raid.world in minimap.lua's `marks`. Sources: kills =
  main.lua's Multi_Deathevent hook (RaidBot deaths, rival bodies included) calls M.noteDeath(location); killstats.lua's
  K.update calls K.onKills(n) (= M.noteKills) when the K_ totals in InMatchStats grow, and the newest n deaths of the
  last KILL_WINDOW (3) s become kills. A guess at attribution: a crew kill at the same moment as yours can swap which
  body gets the X. Drops = the player pawn's location when invqol.lua's J runs Server_DropInHud (the game picks the
  exact spot; dropping by drag in the game's own UI is not caught). Crew = crew.lua C.positions() (K2_GetActorLocation
  of each living roster bot, the same read its nametags already do every frame). New art assets/minimap/cross.png and
  bag.png (written with stdlib zlib; the same shapes added to tools/make_minimap_art.py); missing art falls back to
  the dot instead of failing build().
- Locked doors (2026-11-25, #326; luacheck only, NOT tested in game): a red lock (assets/minimap/lock.png, shape in
  tools/make_minimap_art.py) on every RaidLockedDoor still locked, on foot, in the place you're in. blowtorch.lua
  P.lockedDoors(now) does one FindAllOf("RaidLockedDoor") per 30 s into raid.doors (new each raid) and drops a kept door
  once valid() fails or bIsUnlocked / bIsOpen reads true (pcall'd: bIsOpen is a guess, its name not checked); returns
  copied vectors + address only. minimap.lua reads it every DOORS_EVERY (2) s, places each door by the same rects/ship
  radius that place you (cached per world by address once placed), MAX_DOORS 16. Feature switch MAP_DOORS (F10 Features).
  Not verified: that key card and hack doors are RaidLockedDoor subclasses (only Door_BlowTorch_C is known to be), that a
  key card/hack door sets bIsUnlocked offline, and the cost of the 30 s FindAllOf (40-50 ms on big maps). Floors as layers
  (the rest of #326) not done.
- **Blank panel watchdog (2026-11-21, #334; NOT tested in game, not reproduced).** Reported: the small map a solid dark
  rectangle for a whole clip, no plan, marker or text. Found in the code: the backdrop (panel + map Border) went on
  screen at build(), while every piece of text and the plan is only written once `think` returns ready, so anything
  keeping think, locate or the survey from finishing left the empty box up; an error anywhere in M.tick (stepScan,
  command, think, draw) left through main.lua's "minimap failed", logged every frame, and skipped the rest of that
  frame (a throwing floor scan blocked text and draw for the whole raid); a build() that threw part-way left a half
  `ui` with no `ui.pc`, never retried; `S.failed` was permanent; `ui` survived an `S` rebuild if main's reset never
  came; `ui.pc:GetAddress()` ran on a pc without a valid() check. Now: the host is collapsed until `S.ready`; each step
  runs under `guard` (one log line per distinct message, 20 per raid); a failed floor scan marks the place noPlan; and
  `watch` (end of M.tick) sees "no successful think+writeText, or no successful draw, for CFG.STALL = 20 s" while the
  panel is on, logs the reason once (`minimap: panel stalled ...: no valid pawn / widget freed / no places / tasks
  unreadable / no task / no floor plan / plan texture failed / last error: ...`) and rebuilds the widget (`dropUi`:
  valid() first, RemoveFromParent on a live host so no stale rectangle stays under the new one; at most 3 per raid, 30 s
  apart; not for a missing pawn, which just waits). Look for `minimap: panel stalled` and `minimap: rebuilding` in
  last_game.log. Not verified: that this is the cause of the clip (the overlay of the stream was never ruled out),
  RemoveFromParent on the host in game, and the collapsed-until-ready start.

## Space_Solo_02 stations, Rebel Base lid, key card guard (2026-11-07, later)
- User report: big black cube in the sky at Rebel Base, rivals leaving/gone right at the start, poor loot at Rebel Base, locked out of own ship (captain's ID gone).
- Stations: Space_Solo_02's interiors (Rebel Base, Penal Colony, Mini Mine, Asteroid, Moon Base, Capital Ship) have no Navy/Spaceport airlock names and no anchors, so rivals.lua survey named none: "stations: none", every crew "nowhere to go" and extracted at once; with no station no garrison either, so the only enemies were the base's own native NPCs (native loot). Fix: unnamed nav volumes are named after the LevelStreamingVolume around them (CFG.VOLUME_NAMES) and matched to Node_* RaidDockingComponents by key5 (rebel, penal, minim, capit). Two nav volumes in one streaming volume: the bigger wins. No airlock (Mini Mine): entries are RaidAINodeStart spots. Verified: "Penal Colony (5 entries, 4 berths), Mini Mine (7, 1)" and on another run "Rebel Base (6 entries, 4 berths)"; crews head for them. Fights and loot there not watched.
- Docking on Solo_02: the space-side Node_RebelBase_01 / Node_PenalColony_01 sit near (-85000,0) with RaidDockingComponents; the interior's airlocks are StationAirlockDockingAreaAbility<Name>_N actors (RaidFrigateStationDock, in the persistent level) at the real interior. A docked ship shows in that dock's DockedShips (MyDockedShip stays null).
- Lid: Cube_4549 (Rebel_Base_01, scale 354x490x312, centre z 26140) sits above LevelStreamingVolume_RebelBase, so the shell pass skipped it. levelShells now falls back to matching a cube on the volume's floor plan (x, y). 24 pieces; lid hidden from the ship, verified by IsVisible only.
- Key card: row KEYCARD in container "KeyCard" (MotherItemGUID), Attachments "<captain>!<ship name>!<RaidSpaceshipInside.KeyCardUUID>!<type>". Docking and both airlock transfers keep it (tested at Rebel Base and Penal Colony by bridge: t_helmown, t_flydock, t_airuse, t_usecomp, t_stationuse). Station side: OpenBtn checks the card (dock PendingShipTransfer = your ship, door opens), InsideAirlockBtn transfers. What removed the user's card is NOT known (log shows nothing). main.lua guardKeyCard (every 2 s on space maps) remembers the card and re-adds it with Server_AddItem(KEYCARD, 1, cond, "KeyCard", 0,0, false, guid, 0, att, 0) when it's gone and the slot is empty; verified: removed by Server_RemoveItem, back 1 s later, and a re-added card opened the station side and transferred back. HangerEvent refusals (>= 3) are logged; the hook never fired in tests.
- Test crash: bridge-driven FrigateDockingToStation called again while docked, then OpenBtn twice: access violation in Blueprint code ~20 s later. Not seen in the clean sequence. Native Rebel Base guards still carry the game's own loot (adoption keeps it).
- Tools: bridge/t_rebel.lua (docks, volumes, cubes outside volumes), t_keycard*.lua, t_cardcon.lua, t_cardrestore.lua (+ _G.CARD_STEP="add"), t_cardadd.lua, t_dockstate.lua, t_hangerlog.lua. backend/state.before-rebel-test.json = save before these tests.

## Map variety (2026-11-07, later)
- Offline matchmaking always got an empty configuration, so only Space_Solo_01/02. main.lua CFG.MAP_POOL now holds both solo and all four crew maps (Space_Alpha, Beta, Charlie, Delta); bridge/map_pin (a map name) forces one for tests. bridge/maps_test.sh loads each map in $MAPS and writes bridge/maps_test.txt.
- Tested (bridge only): every crew map gets you aboard in 10-12 s with the key card, stations found, 11 crews, launches heading for stations. Seen: Alpha Rebel Base + Spaceport; Beta Asteroid Mine, Penal Colony, Capital Ship; Charlie Mini Mine, Colony Cruiser (some runs); Delta FastFrigate, Navy Outpost, Merchant. Charlie also has Planet Killer airlocks but no docking node in the runs seen.
- Charlie has two identical nav volumes in the Mini Mine: the duplicate check now keeps the first of equal ones. VOLUME_NAMES colon / plane, play-area STATIONS ColonyCruiser / PlanetKiller.
- Space_Raider_01/02 (the game's raider mode) shut the game down shortly after "match found" (no crash report): left out of the pool, not investigated.
- Crew sizes use one range for every map (Spawns tab); live crew maps had crews of 3-4.

## Flying stutter and the minimap in new-map stations (2026-11-07, later)
- Measured on Space_Beta with bridge/profile_on (profile.txt now also counts gaps between frames, the whole game's hitches): every FindAllOf costs 40-50 ms on these maps. While flying, rivals.lua ran FindAllOf(InGame_BowGun_50Cal_C) to find guns it had summoned (about every second while crews launched) and FindAllOf(RaidCharacterTurrent) per ship fitted: pairs of them = the 100-159 ms freezes. Fixed: bow guns spawned with SpawnActor (CFG.GUN_PATH, GUNS_PER_STEP 2) and handed over directly; a hull's own turrets read from ARaidFrigate.SpawnedTurretArray. The PgosOverlay sweep now stops once the loading veil lifts on space maps. The key card guard keeps its inventory component (raid.cardInv). After: director never over 10 ms after boarding, no scans during the flight; frame gaps 0 at rest. Flying was tested by teleport steps (bridge/t_step.lua), which add their own ~50 ms gaps.
- The SetSkeletalMesh hook (seamless body) ran 0-3 times per 10 s: not a cost.
- Minimap: StationAirlockDockingAreaAbility<Station> airlocks are in the space map's own level, so survey() made a place of the space map itself ("Space Beta", and "Space_Solo_01" earlier) holding every station's airlocks: once through you were "in" it, so the guide said back to your ship and drew its (empty) floor plan. Those airlocks now join the place named in them (key5 + TAG_KEYS), else the nearest within LOOSE_AIRLOCK. Old plans moved to backup/minimap-old to rebuild. Distance text falls back to the straight line when the route has length 0 (airlock chambers are off the navmesh). Verified: in Asteroid Mine Large the guide gave the task's own step, map and overview drawn.
- TEST HAZARD: RegisterHook from a bridge command mid-raid crashed the game in UE4SS's hook dispatch (13:15), and GetAttachedActors with a Lua table out-param crashed it (13:09). Don't do either. Same for DataTableFunctionLibrary:GetDataTableRowNames (an FName array out-param, through
  Out.call too): crashed in UE4SS's out-param write-back (UE4SS +0x3a1e55 / +0x3a49bb -> Lua +0x9bd9ad, AV reading 0x8;
  2026-11-20, the probe's own source was still on the crashing thread's stack). Read a table's rows another way.

## Pod breach input lock (2026-11-14, fix untested)
- After a pod breach into the Rusty Mule you could pitch and shoot but not turn or walk. ResetIgnoreInputFlags,
  EnableInput, SetInputMode_GameOnly and SetCinematicMode(false) from the bridge gave back pitch and fire only.
- breachInto now logs which flight-state fields your body still has after the pod ("breach: your body after the pod: ...")
  and clears IsFlyingShip, HelmControlUsing, TurretControlUsing and MYTurret, then resets input and walking mode.
  Check the log line on the next breach to see which one it was.
- Do NOT run bridge/t_props.lua props() on the player pawn or its CharacterMovement: reading every property crashed
  the game outright (05:13:26, no UE4SS error). Read named fields only.

## Stray geometry floating in open space on Space_Solo_02 (user, 2026-11-14; airlocks of absent stations, fixed 2026-11-15)
- Seen from the open middle of the map: long flat girder/hull-like pieces and a dark flat shape, in view from a ship.
  Possibly interior levels at the free interior slots (makeInterior) or station parts out of place; check what actors
  sit there before deciding. Keep it out of trailer shots meanwhile.
- 2026-11-15 (also "dark flat slabs near stations"), still not reproduced. On Space_Charlie the user saw none; there a
  probe found no stray visible meshes and your own ship interior (a level instance, no streaming volume) culls at
  100 m with one far-drawn Cube. Streaming volumes whose interior hiding collects 0 parts (interiors.lua): MoonBaseWhitebox
  and AsteriodWhitebox_1 on Space_Solo_02, NavyOutpost on Space_Alpha, Capital_Ai_Interior_2 on Space_Charlie.
  Those two Solo_02 stations are the likeliest source (their shell/far meshes are never hidden). Next: on Space_Solo_02,
  aim at a slab and list the largest visible meshes in view (material, level, owner, scale, draw distance).
- FOUND (2026-11-15, issue #9): the "0 parts" volumes are stations that aren't on this run's map, and their airlock
  chambers are what floats. Space_Solo_02 picks its stations per run; on a run without the Asteroid Mine its box held only
  36 meshes, all from the space map's own level: six StationAirlockDockingAreaAbility_AsteriodWhitebox2..10 actors
  (RaidFrigateStationDock), each with SM_MERGED_Airlock_01 (MI_Shuttle_Metal_Dark_01, drawn to 72 m), SM_Hangar_
  Computer_01 (100 m) and never-culled meshes. Seen on screen as a dark chamber in open space with more dark slabs
  beyond. interiors.lua leaves the space map's own meshes alone, so nothing hid them. Fix: collect counts each volume's
  meshes from other levels ("foreign"); a volume with none is a station that isn't here, and its RaidFrigateStationDock
  actors are hidden with collision off for the raid. Log: "... N airlocks of absent stations (AsteriodWhitebox_1 0, not
  here: 6 airlocks hidden, ...)". Verified: all six hidden, collision off; the spot shows empty space. Present stations
  keep their airlocks (they are the station's own exterior). Girder-like pieces from the report not separately seen.

## Pod boarding rework (2026-11-14, tested)
- Tested in game: after a pod, your body is fixed by afterPod (log "your body after the pod had yaw=false tick=false
  grav=0.0: walking again"); the old teleport breach and the void rescue both left you able to walk and look.
- PLAYER_BOARD_GAME = true: the game's own breach (F prompt near a hull, or ramming) does the boarding; the mod only
  preloads and pairs the interior as your pod heads for a ship. The old proximity teleport fired the moment a pod
  launched beside a ship pulled alongside. Not yet seen working on a rival: the one try hit a wreck (no interior) and
  the void rescue sent the user home.
- Wrecks (hull shot to 0, crew dead with it) are state "wreck" and boardable while the hull actor exists (hullThere).
  Ships whose crew is wiped out are "derelict" and boardable with or without an interior already in.
- Void wait: the camera looks at the hull you hit (or your own ship) instead of the dark, and the check runs every
  frame. Untested.
- Confirmed in game 05:50: pod + the game's breach into the Long Odds with its interior preloaded; no void, no void
  camera needed, walking and looking fine. User: "it worked perfectly".
- Fixed 2026-11-15 (issue #11): the status line said "you: in space" while the user was inside the Long Odds.
  playerPlace() returns "rival" there, and the status line only knew "ship", a station table, or else "in space". It
  now says "you: aboard the <ship name>" (S.aboard.shipName). Checked by running the expression in lupa for all five
  cases; not re-seen in game (needs a pod boarding of a rival).
- TODO: "no breach point joins up with the inside: boarders come in nearer the middle" fired for the Long Odds.
- 2026-11-24 (#365, #367, NOT tested in game): the void rescue (rivalcombat.lua rescueFromVoid) is the only mod code that
  puts you back in your own ship, which matches #365 ("teleported back to my cockpit" on a second breach). It fired
  after VOID_RESCUE 3 s on foot near 0,0,0, barely above the game's own ~2.5 s breach park there, and always when the
  hit ship had no interior (wreck not boardable, PLAYER_BOARD_MAX reached, interior slower than VOID_BOARD_WAIT). Now
  VOID_RESCUE 6, no rescue while pc.ShipBreachingTo is valid (property name from RVA 0x183da40 notes, not read live),
  and a log line with why ("void rescue after ..."). #367 (stuck in the Merchant breach tube) is not explained:
  podExitCheck only acts with no floor under you or a parked body; likely another offline-only Blueprint branch like
  Fortress's shaft. Next report: check the log for "void rescue" / "out of the pod" lines.

## Stuck in a shaft after docking at Fortress by pod (2026-11-14)

Flying a pod into Fortress's docking arm put the player at the game's Pod_Spawner_Fortress6 (57354,119225,-914), inside
a sealed vertical shaft between two decks (rounded wall pieces from -1179 up to a lid at -745; no navmesh at that level;
floors at -1532 below). The body was also still parked for the flight: CharacterMovement not ticking, so "falling"
with no velocity. afterPod only ran after a pod brought you into a rival's ship. Fixed live from the bridge: moved
to the floor below and unparked the body (afterPod's steps).

playerBoarding now runs podExitCheck POD_EXIT_CHECK (1.5 s) after any other pod exit (not in the void, which
rescueFromVoid handles): no navmesh under your feet means a search downwards (then around) for floor and a move there
("out of the pod with no floor under you at ...: moved to the floor at ..."), and a parked body gets afterPod
("your body after the pod had ...: walking again").

Crew prices halved for testing how useful crew are: hire fee 500/1250/2500/4500/7500 and wage 150/300/500/800/1250 a raid
by level (were 1000/2500/5000/9000/15000 and 300/600/1000/1600/2500). hire.lua CFG.FEE / CFG.WAGE.

Faster into the lobby and raids (user report 2026-11-16): the PGOS social overlay scan runs every 1 s for a map's first
30 s (was every 10 s; it sat over the fresh lobby up to 10 s); test found it 5.5 s in. MM_SEARCH_SECONDS 4 -> 1, LOAD_TIME_DILATION
10 -> 20 (engine cap). Start to aboard went from ~22 s to ~18 s (Space_Charlie 18 s, Space_Beta 18 s); rivals launched normally.

Shotguns (user report 2026-11-16): the player's shotgun did nothing offline. FireWeapon (0x1884b80) handles guns with a
pellet count (+0x460 > 0) apart: when MyPawn is a RaidBot or RaidNodeBot (0x188f3a0) each pellet is traced and damaged on
the server (0x1895dc0), so soldiers, rival bodies (GOAPNodeBot) and crew should be fine; every other pawn, the player
included, goes to the multi-pellet client trace 0x18a1990, which traces the pellets, spawns their impacts (0x18a1c70) and
sends ServerTraceFireProjectiles, but starts `cmp byte [rcx+0xF0],3 ; jae return` (OFFLINE_AUDIT item 6). Offline the
player's pellets were never traced. Fix: pvepatch "Shotgun pellets trace RPC" NOPs that jae (0x18a19be), like the
single-shot "FireWeapon trace RPC". Found by static disassembly of the exe. Tested in game
2026-11-16 (bridge/t_sgive.lua hands a TrenchShotgun, bridge/t_sshoot.lua aims and fires): patch applied 21/21, one
shell at 4 m took a raider from 100 HP to dead (clip 30 to 29). Impact FX not checked by eye. Bot shotgun pellets get no impact FX (0x1895dc0
never calls 0x18a1c70); not fixed.

## Missing prompts, salvage, objective sounds (2026-11-16)
User report: interaction prompts (contracts, doors) missing; objective sounds repeat before an objective is done;
space salvaging doesn't work.
- **Hidden main HUD (fixed in main.lua ensureHud, needs a play-test)**: two SIGIS_HUDOverlay_C are in the viewport:
  the director's own (made early for the loadout, then Collapsed) and the game's "In Game Overlay Match". But
  MatchHUD_C.HUD_Widget (the HUD_Main_Widget every prompt goes to: Show_Interact_Prompt, SetAbleToDockPrompt, the
  frigate panel Border_FrigateHUD) still pointed at the one inside OUR collapsed overlay, so prompts were set on an
  invisible widget. ensureHud now also sets hud.HUD_Widget = hud.InGameOverlay.HUD_Main_Widget when it collapses ours
  (retries until that widget exists). Verified live by repointing it by hand: frigate panel and "KEY: SALVAGE" showed.
  Probably also the cause of the missing door prompts (doors tested earlier "had prompts" only because the probe read
  the hidden widget's state). Probes: bridge/t_hudp.lua (border parent chain), t_hudref.lua / t_hudref2.lua.
- **Salvage (fixed, pvepatch "Salvage scan timer a/b/c")**: RaidFrigate BeginPlay (0x1824550) only starts the looping
  salvage-scan timer (0x182e430: 1500-unit trace, wreck kept at frigate+0xD08, SalvageEvent -> CheckifAbleToDock ->
  HUD SetAbleToDockPrompt) on the non-Authority branch (0x18246a1). The three Authority exits now jump there.
  Salvage key = R (InputSettings action "Salvage"; key handler 0x1838f90 -> ServerOnSalvage 0x183d4c0 -> 0x185e800,
  spawns DefaultShipInsideSalvage in the interior). Verified in Space_Solo_01: R took a wreck aboard (SalvageFull,
  Industrial_InsideSalvage_01_C spawned in the hold). Not yet tested: looting it, unloading (0x182e990).
  OnSpaceSalvageChange (from OnRep_HasSpaceSavage) has no Blueprint implementation, so nothing lost there. **Wrong for
  FrigateInside_Starter_C**: it does implement it (door, lever panel), see issue 134 below.
- **Contract inspect prompt (pvepatch "Contract inspect prompt")**: ShouldShowContractInteraction (0x8fc9c0)
  `jae` at 0x8fc9f6 NOPed so InteractionDetection offers inspect objects. Patch applies (25/25 on a fresh launch);
  the on-screen prompt is not yet seen (also depended on the HUD fix above).
- **Objective sounds (NOT fixed)**: MainPlayerController_C OnUpDateMission / OnUpDateChapterMission play the
  Completed cue when progress == max; Inspect (type 5) plays the progress cue on every +1; native IncrementMission
  (0x9ca2c0) fires the event only when it increments. Suspects: (1) with two HUD overlays alive, a widget-played cue
  plays twice (both HUD_Main_Widget copies get mission updates); (2) missions.lua re-sending Client_CheckMissionEvent
  for inspects while Use is held; (3) both bInMissionVolume and bInChapterVolume set together. Probe
  bridge/t_mis.lua logs both events. CAUTION: hooking GameplayStatics:PlaySound2D/SpawnSound2D from Lua and then
  calling pc:OnUpDateMission crashed the game (AV inside UE4SS's hook; probe t_snd.lua, don't reuse as is).
- Bridge tips: globals set in a bridge command don't reach a dofile'd script; pass args with
  `pcall(loadfile("<absolute path>"), a, b)` (relative paths fail). Read widget `.Visibility` instead of calling
  GetVisibility (errors as "function: 0x..." on some instances).

## Pod breach into Fortress put you in a wall (2026-11-16, logic tested at the spot; rivals.lua podExitCheck)
Tester report with log (build 3, Space_Alpha): "out of the pod with no floor under you at 60356,114798,-1038: moved
to the floor at 60230,114665,-1203", inside a wall.
- At that spot the pod leaves you above a round hatch. The room below has its floor at -1626 (SM_Floor_400x3278,
  navmesh at -1623 straight under you). podExitCheck searched the navmesh 300, 600, ... below with a +-200 box, so it
  found -1203 first, 180 to the side. A trace from the exit to that point hits SM_WallRoundedCorner, and the point
  itself is on SM_Wall_Hole_9.
- Now: trace straight down first (Visibility channel, your body ignored, up to 1500) and land on the navmesh at the
  hit, or on the hit point itself when no navmesh is built there yet (it's built around you as you arrive; right
  after a teleport there was none). Any other candidate must be in sight from where you came out (a trace to it, 60
  above its floor, hits nothing). The helpers are R.Ground (trace / below / inSight): rivals.lua is at Lua's 200-locals
  limit, so they're on the module table.
- Tested in a Space_Alpha raid through bridge/dir_eval.lua, at the reporter's coordinates: below = -1626, nav =
  60356,114798,-1623, in sight = true. The old pick (60230,114665,-1203) is not in sight (rejected). Not tested: a
  real pod flight into Fortress with the new code.

## Salvage in the hold stayed behind a shut door (issue 134; main.lua relaySalvage)
- Report (Taki, build .6, confirmed live 17 Nov on master, Space_Solo_01, starter frigate): after R the hold's airlock
  stays shut, the lever panel reads "LOCKED / NO SALVAGE DETECTED", yet the lever offers "F" PURGE SALVAGE.
- Read live: the wreck's inside salvage (Industrial_InsideSalvage_01_C) spawns right at the interior's SalvageSpawn
  (child of SalvageComp tagged "Salvage", which 0x17d9dd0 looks up), not hidden; the interior's SalvageFull (+0x3c8),
  HadSpaceSalvageAlready and the frigate's SalvageFull (+0xc38) are all true, CurrentSalvageActor (+0x3d0) set.
- What's missing is FrigateInside_Starter_C's Blueprint OnSpaceSalvageChange (door open, panel), which only the native
  OnRep_HasSpaceSavage calls. Replication callbacks don't run on the authority, and offline the game is it.
  Calling `inside:OnRep_HasSpaceSavage()` by hand opened the door and the salvage could be looted.
- Fix: main.lua relaySalvage watches your interior's SalvageFull in updateSpace and calls OnRep_HasSpaceSavage on each
  change (pickup and purge). Same pattern likely behind #74 (salvage gone on docking): check the other OnRep_* there.
- Careful in bridge probes: calling methods on a possibly-null object wrapper inside pcall crashed the game in UE4SS
  (null read 0x18); check `o ~= nil and o:IsValid()` first.

## Purging salvage while docked is refused (space.lua guardPurgeWhileDocked)
- The original game never let you purge the hold's salvage while docked (the space door would open into the station).
  Offline nothing stopped it. Tester report: purge worked while docked.
- Read live: F on the purge object is SIGISCharacter::ServerInteractComp with the hold's component named "SalvageComp"
  (RaidUseableDockedSalvageComponent, the prompt) or "SalvageControlLever" (same class, the lever mesh). StartInteraction,
  ProcessInteraction and ServerInteract did not carry that press. A RegisterHook pre callback that calls `comp:set(nil)`
  cancels the interaction, so the press does nothing and the prompt stays on screen as in the original.
- Fix: hook ServerInteractComp once in Space.init. While the player's hold (raid.home) has is_Currently_Docked true and the
  component belongs to that hold and is one of the two names above, the press is cancelled. Undocked, purging is untouched.
- Feedback: the same thing a full inventory gives. The HUD overlay's HUD_Main_Widget_C (instance "In Game Overlay Match") has
  Txt_NotEnoughSpace; set its text, call hud:NoSpaceForItem() (plays Anim_NotEnoughSpace and the error sound), put the
  original text back after 4.5 s. Rate limited to one per second. Reached natively as SIGISInventoryComponent
  Client_NoSpaceInInventory -> SIGISHUD BP_NoSpaceForItem -> MatchHUD_C / HUD_Main_Widget_C NoSpaceForItem.
- Tried and dropped: switching the lever's collision off (the F prompt vanished; tester wanted it kept) and
  PlayerController:ClientMessage (text did not show). HUD_Message_SubWidget_C works but sits small in the top right
  with no sound.
- Also learned while testing salvage: a destroyed actor still passes IsValid and shows in FindAllOf until garbage
  collection (about every 60 s) and reads location 0 0 0, so check the location when watching wrecks.
  K2_TeleportTo returns false without an error when the destination overlaps geometry; use
  K2_SetActorLocationAndRotation(loc, rot, false, {}, true) and verify the new position.
  Salvage survived docking for menu spawned and level wrecks (issue 74 not reproduced there).
- Tested in game: docked press shows the warning and sound and does nothing, undocked purge works.

The whole chain (pickup, purge, docking, the Blueprint findings, the HUD refusal route and how it was dumped) has its own
reference with flowcharts: [docs/internals/SALVAGE_CHAIN.md](../internals/SALVAGE_CHAIN.md).

## Pod breach prompt (issue 77, 2026-11-18; rivalcombat.lua playerBoarding)
- Cause: Ship_DropPod_Pawn_C's BeginPlay (ubergraph 10670: `if not HasAuthority() jump 7935`) starts its looping
  0.1 s timer `K2_SetTimer(self, 'Timed_BreachCheck', 0.1, true)` (at 8781) only on the non-authority branch.
  Timed_BreachCheck = BreachCheck() -> SetAbleToBreach(it) -> MatchHUD.HUD_Widget.SetUIAbleToPodBreach(bool), which shows
  HUD_Main_Widget's Border_isAbleToBreach ("... BREACH BOOST READY ..."). Offline we're the authority, so the border
  stayed Collapsed while BreachCheck was true. F (and ramming) still breached, since they call BreachCheck themselves.
  Same pattern as the salvage scan timer (#134 / pvepatch) and issue #143.
- Fix: playerBoarding (every frame while you're in a pod) starts the same timer once per pod through
  KismetSystemLibrary:K2_SetTimer(pod, "Timed_BreachCheck", 0.1, true, 0, 0); the game runs it from there.
- Tested in game (2026-11-18, Space_Solo_01, gifts-test save, pod from RaidUseableComp_DropPod01 via
  pawn:ServerInteractComp): pod parked 1200 off your own hull, nose on it: BreachCheck true, border 1 -> 4 within a
  tick, "BREACH BOOST READY" on screen (screenshot); moved to open space: false, border back to 1. No errors. NOT
  tested: a real flight onto a rival hull with a real F press, the escape pod after your ship dies.
- Bridge: pawn:ServerInteractComp(comp) (with pawn.LastInteractionComp = comp) uses a seat, pod bay etc. like F does.

## Level props: fans, reels, ambience and sparks start offline (2026-11-18, issue #143)
- Cause (decompiled with tools/offline-audit/kdis.py): `MA_RotatingParent_Simple` / `_WithAmbience` start
  `K2_SetTimer(self, "LoopThisActor", Frequency, true)` from BeginPlay only `if not IsServer()`, and `_WithAmbience` also
  `Audio.FadeIn(1, 1, 0)` there when `ShouldPlaySound`. `Base_Broken_OneShots_Parent` does `PickARandomGoalNumber()` and
  `K2_SetTimer(self, "DoAnEvent", FrequencyOfCheck, true)` (every few checks: SpawnSoundAtLocation + particle burst) on
  the same side. Offline the game is the server, so none of it ran: fans and tape reels stood still and were silent.
  (The Simple one also starts in MainMenu, which is why lobby props turned.) `LoopThisActor` only turns the mesh while
  `WasRecentlyRendered(1)`, so running timers on unseen props costs next to nothing.
- Fix: `levelprops.lua` makes the same calls once per prop, 4 s and 30 s into a raid (one class per update: each is a
  FindAllOf), tracked by address in the per-raid table. The game runs the timers from then on.
- Verified (Space_Alpha): "level props: 44 started", `K2_IsTimerActive` true on 26/26 rotating, 17/17 ambience and 1/1
  broken props, 17 ambience Audio components playing, and a rendered fan's yaw going -30 -> -45 between two reads.
  Not checked by ear or eye in normal play; land raids and station interiors not checked.

## #143 leftovers: ship hum, pod hint, camera turrets, hold contracts (2026-11-18)
- Ship interiors: FrigateInside_Starter BeginPlay `if not IsServer jump 3976`; the client side is only
  `Audio_EngineAmbience.FadeIn(2, 1, 0)`. Verified silent offline (IsPlaying false in your Starter). levelprops.lua
  now fades it in per RaidSpaceshipInside (every 15 s, for interiors spawned later); verified IsPlaying true in your
  FrigateInside_Starter_C and a rival's FrigateInside_Fast_Ai_C. Not checked by ear.
- Pod hint: Base_RaidNode / Base_RaidMovementNode PopupWarning_CantEnterAsPod @20 and their ubergraphs @288 return
  early `if HasAuthority()`. The gate is `1C <FinalFunction HasAuthority> 16 07`, not the `68 <CallMath> 17 16 07`
  pve_bp_jump knew, so the first try logged "patched" and changed nothing (kdis showed it): pvepatch.c now also accepts
  a no-argument FinalFunction on self before the JumpIfNot. main.lua CLIENT_BRANCHES patches the four, retried every
  10 s (station classes load later). Verified: both decode as `jump`; calling PopupWarning_CantEnterAsPod on a node
  with your pawn made a new Popup01_Widget_C in the viewport. Not checked: a real pod flying into a docking area, and
  what PlayerIsInPodVisuals changes on screen.
- Camera turrets (Base_CameraTurret01, ship periscopes): authority side turns the barrel anim and plays the turning
  sound; the skipped side only turns SpringArmNewOne to the controller's view, which already follows the mouse offline
  (see "Manning a turret yourself"). No change.
- Base_Contract_Hold overlaps: covered by missions.lua (flags + Client_CheckMissionEvent); opening the gate too would
  start a second Guard timer. No change.

## Space object explosions and sounds (2026-11-18, issue #15)
- Symptom: turrets (flak, rocket, triple, radar dishes) and mines (small, nuclear) died or went off with no blast and no sound.
  Their damage and removal worked.
- Cause (decompiled with tools/offline-audit/kdis.py): `SubNodeActorTurret_C`'s OnDeathEvent (ubergraph offset 591) and
  `SubNodeActorMine_C`'s ubergraph build the blast (`Exploder Class`, spawned deferred then finished) and play the sound
  (`Destroyed_Sound`, `Sound_Explode`) only behind `if GetLocalRole() != 3`, the client half. Offline our role is 3. The mine's
  radial damage comes before the gate (offset 43; the `JumpIfNot` is at 221 to 459) and ran fine, which is why mines still hurt.
  The exploder Blueprints (`/Game/Blueprints/Exploders/`) have particles and a destructible but no audio: the sound is always the
  dying object's own.
- Not fixable with `pve_bp_jump`: the gate is `NotEqual_ByteByte(GetLocalRole, 3)`, not the `CallMath(self)` or no argument
  `FinalFunction` shapes it patches. `bpbranch.py` does not list `GetLocalRole` compares either, so this one never showed in its
  output (a search of dumped bytecode for `GetLocalRole` finds them).
- Fix: `spacefx.lua` (loaded from `Space.init`) hooks the native `RaidSubNodeActor_Turret:NetOnDeathEvent` (it fires offline; native
  hooks on OnDeathEvent, HealthChanged and OnRep_Health did not) and `Actor:K2_DestroyActor` for a `*NodeMine*` whose mesh is
  already hidden. Each reads `Exploder Class` and its sound off the actor, spawns the blast at its place and plays the sound with
  `SpawnSoundAtLocation` (`PlaySoundAtLocation` and `PlaySound2D` from a probe seemed silent). Once per actor, pcall everywhere. A
  first mine hook on `ApplyRadialDamageWithFalloff` was followed by a game crash on the nuclear mine, so it is not used.
- How it was tested: the F9 spawner and Log explosions showed no effect near a killed turret; kdis read the gate; then each effect
  was made by hand from the probe runner, one at a time with a countdown, asking the tester what they saw and heard (radar dish and
  flak turret: blast and sound; small and nuclear mine: blast and sound, no crash; the rocket turret had no live instance); then
  the real hooks were registered from a probe and every turret type was killed in play: all work, naval base turrets included.
  The mine hook through a real trigger is not separately reported yet.
- The test tools are in `tools/space_test/` (F9 rows: Start a space raid, the space object, exploder and salvage spawners, Kill, Poke,
  Log explosions, Log salvage; `install.py` puts them into a test copy). The full chain, class and property table, flowcharts, the
  probe and the order of the testing: [docs/internals/SPACE_OBJECT_DEATH.md](../internals/SPACE_OBJECT_DEATH.md).
- Open: mines through a real trigger in play; the rocket and triple turret by hand; a turret's hit sparks and a mine's
  `Sound_Triggered` were not checked for the same gate.

## Minimap: the space gate task (#223, 2026-11-20; minimap.lua stage, gateIn)
- Found in #42's log (Space_Delta, 19 Nov): `minimap.lua:469: attempt to index a nil value (local 'place')`, 488 times.
  Following "Leave through a space gate" once a gate exists, on foot in your ship and not docked: the gate target has no
  place, so `docked == place` was nil == nil and the line read place.name. Now `place and docked == place`; on foot it
  says "Go to the helm and press F to fly".
- The minimap's gate countdown was `RemainingTime - 1200` (the stock HUD's rule), which only holds in a 25 minute raid
  with the stock gate; it also doesn't look for gates until that reaches 0. With config/gate_time.txt "instant" the gate
  was there 1 s in (EvacSpawned true, TimeTillEvacSpawn 1.0, 2 EscapeZoneSpaceGate_C) while the minimap counted down
  4 minutes and pointed nowhere. Now gateIn() uses the game mode as raidtime.lua does (EvacSpawned -> 0, warmup ->
  TimeTillEvacSpawn, else TimeTillEvacSpawn - (RoundTime - RemainingTime)), rounded up to whole seconds (the text
  formats it with %d); a joiner (no AuthorityGameMode) keeps the stock rule.
- Verified on Space_Beta, gate and task picked through config/gate_time.txt and bridge/minimap_cmd "next":
  - on foot in your ship with the gate there: "Go to the helm and press F to fly", 0 errors;
  - "instant": the minimap followed the gate about a minute in, with the HUD on "SPACE GATE HAS ARRIVED" (before: "Gate
    arrives in 3:50" counting down);
  - 10 minutes: the minimap read 8:43 when the HUD read 08:44.
- Not verified: the piloting text toward the gate with a custom time, a joiner's minimap.

## Defusing station mines (#197 part 1, 2026-11-20; defuse.lua)
- The Raid maps' UA_Mine_Spawner_C (00_UA_ObjectSpawner_Base: ItemToSpawn MineStaticActor_C, 0to1_ChanceForBlockerToSpawn
  0.15; Spaceport_01 has 33, so 3-5 mines a raid) place MineStaticActor_C: mesh Wpn_APmine_Pickup, a 30 cm Sphere
  trigger. Bytecode (kdis, ExecuteUbergraph_MineStaticActor): on overlap, with authority and Active, Active = false, the
  APmine_Triggered_Cue, lights off, 0.25 s, then the Explosion particles, APmine_explosion_large_07 and
  ApplyRadialDamageWithFalloff(60, 30, r 200-500), mesh hidden, collision off. MultiExpo() runs the same path. Both
  trigger paths check Active first: Active = false disarms it. They go off offline as they did live (we're the authority).
- defuse.lua: on foot within REACH (170 cm) of an armed mine, a prompt (bottom middle); with a ToolKit carried (row
  ToolKit in any container but Stash/Lobby/Shop/LootCon...), F opens a Minesweeper board (6 x 6, 6 charges, 75 s; the
  charges are laid on the first reveal, never under it or next to it). Win: Active false, lights off, the actor
  destroyed, AP_Mine x1 and Gunpowder x2 into free pocket cells (Server_AwsN_EquippedItemsReturned, like the F9 ammo
  button). Lose (a charge, or time): the board closes and mine:MultiExpo() sets it off. The ToolKit is kept either way.
  "Back away" closes the board, the mine stays armed. Built and polled like the F9 menu; flags through a Flag mode
  button. F is bound with RegisterKeyBind and only acts while the prompt is up (the game's own F carries on).
- Mines are found by FindAllOf every SCAN_EVERY (20 s) while on foot in a raid.
- UMG from Lua: CanvasPanelSlot:SetAnchors with a table didn't take (the prompt sat in the top-left corner); positions
  are worked out from WidgetLayoutLibrary GetViewportSize / GetViewportScale instead.
- Verified on Spaceport_01 (god mode on, real key presses and clicks, the layout read through Defuse.peek from
  bridge/dir_eval.lua to click every safe cell): the prompt without and with a ToolKit; F without one does nothing; a
  cleared board defused the mine (3 -> 2 mines, AP_Mine and Gunpowder x2 in the right pocket, ToolKit kept); hitting
  a charge set the mine off (blast, shrapnel, mine hidden and inactive); Back away left it armed; flag mode flags.
- Not verified: the damage on a loss without god mode (it's the mine's own, unchanged); a full pocket set; mines in
  station interiors on space maps (the same actor; the scan runs there too); a joiner (co-op).
- Still to do for #197: space mines (Small_NodeMine_C in place, Nuclear_NodeMine_C towed to the hold), from the ship.

## Space mines defused from the helm (#197 part 2, 2026-11-20; defuse.lua)
- Small_NodeMine_C is a SubNodeActorMine_C (RaidSubNodeActor): `Active?` (the name has the question mark), a trigger
  `Box` (extent 79 cm: a ship has to touch it), `DelayBeforeExplodes` 1 s, Base Damage 500, Damage Radius_Inner 400,
  Damage Radius_Maximum 1500 (nuclear: 1000 / 1000 / 2500, box 79 x 79 x 100). Space_Alpha had 14 small, 18 nuclear.
- Its event graph (kdis on ExecuteUbergraph_SubNodeActorMine): **entry 15 is the explosion**: ApplyRadialDamageWithFalloff
  from its place, the client-only blast/sound (skipped offline, spacefx.lua makes them), StaticMesh hidden,
  K2_DestroyActor. The Box overlap with a RaidSpaceship/RaidFrigate plays Sound_Triggered, TriggeredEffects and a Delay
  that re-enters at 15. `TriggeredEffects()` alone only sets Active? false and plays the warning; ApplyDamage and
  ApplyRadialDamage on the mine do nothing.
- A ship's hull is `MainHullHealth` (575 on the starter frigate); its `Health` stays 575 whatever happens. Plain
  ApplyDamage on the ship doesn't touch the hull; the mine's radial damage does.
- At the helm the controller's pawn is the ship (Ship_StarterFrigate01_Pawn_C) with `MyShipInside` set. For tests,
  `pc:Possess(home.SpaceshipToPairTo)` puts you at the helm (F by teleport didn't take, nor ServerInteractComp on
  FrigateHelm), and `pc:Possess(foot)` back.
- Fix/feature: at the helm within SPACE_REACH (30 m) of an armed small mine, the prompt "R   Defuse the mine" (R is the
  ship's salvage key; it only opens the board while the prompt is up). The same Minesweeper board. Win: Active? false,
  lights off, the mine destroyed with its mesh shown (so spacefx makes no blast); Fuse, Gunpowder x3, Chemicals into
  your pockets. Lose: Damage Radius_Maximum stretched to your ship + 5 m and entry 15 (blast, sound, the hull damage).
  Leaving the helm (or falling) with the board open now closes it and gives input back (it used to just forget it).
- **Two bugs in the build 10 station version, fixed here:** (1) the ToolKit check compared `ItemData:ToString()` with
  "ToolKit", but an FName keeps the case it was first made with in the session: in one session the row read "Toolkit"
  and the prompt said you needed a ToolKit you had. Now compared without case; itemdata.lua `get` falls back to a
  lowercase index for the same reason. (2) loot went into "free" pocket cells found from each item's top-left cell
  only, all as 1 x 1: the 2-cell AP_Mine could land on another item (stacked items break the inventory, #239). Now
  every item's real footprint (items.json size, rotation) is mapped and loot only goes where it fits.
- `bRotated` reads as a number (0) from Lua, and 0 is true to Lua: test it with `== true or == 1`.
- Verified in game (real R, F and clicks; Space_Alpha, at the helm by Possess): prompt with and without a ToolKit; a won
  board (loot Fuse at PocketLeft 0,0, Gunpowder 0,1, Chemicals 1,1 beside a ToolKit in PocketRight; no blast); a lost
  board (blast and sound, hull 575 -> 75); leaving the helm with the board open (board gone, cursor off). Spaceport_01
  station mine again after the changes: won, AP_Mine into PocketLeft's free bottom row, Gunpowder into PocketRight 1,0.
- Not verified: taking the helm by a real F (tests used Possess); a ship bigger than the starter; nuclear mines (not
  done: towing to the hold is still open in #197); co-op.

## Rebel Base's terrain and stray pieces floating in space (#9, 2026-11-20; interiors.lua collect)
- Seen on Space_Alpha: thin lit girders hanging in space, and from Rebel Base's east side a big flat slab of beige
  ground in the sky (the #9 screenshot of 16 Nov looks like the girders).
- Found with a probe that casts a ray through a screen pixel (DeprojectScreenPositionToWorld; out-params need
  pre-filled tables) and lists every recently rendered mesh whose bounds it crosses:
  - the girders: SM_RebelBase_Map_Ceiling_01, SM_Penal_Bridge_01, SM_RebelBase_Supports_01/02, RebelBase_Launch_Pipe
    of level Rebel_Base_01, never culled (CachedMaxDrawDistance 0), 1.1-1.5 km off. 202 of Rebel_Base_01's 25878 meshes
    lie outside its LevelStreamingVolume box + MARGIN: ceilings 44-60 m above it, bridges out to 220 m past its sides,
    a few shack walls ~1 km away. interiors.lua matched far-drawn meshes to a volume by the 3D box only, so these were
    never hidden.
  - the slab: Rebel Base's Landscape (Landscape_Main, Landscape2: 128 LandscapeComponents), which interiors.lua never
    collected (StaticMeshComponents only).
- Fix: in collect, each foreign level's in-box meshes vote for their volume; a far-drawn mesh of that level outside
  every box, and every LandscapeComponent of that level, joins the winning volume's parts (hidden from outside, shown
  when the camera is in, like the rest). Log: "... hidden from space (201 of them outside their volume, 128 terrain
  pieces) ...". Verified on Space_Alpha: all 202 outside meshes hidden; from 300 m east of the old slab spot, empty
  sky; with the camera inside Rebel Base's volume the 128 terrain pieces are visible again, outside hidden.
- Probe hazard (again): `owner:GetLevel()` inside a pcall on a component whose owner was null crashed the game
  (PCallStackHash 99326A2899B85B5ACD9EAF8A543913AFA3D2CCC2, AV reading 0x18, all UE4SS frames: the generic "method
  on a null wrapper" crash, same hash as #191). Read the level from GetFullName instead.
- Not checked: other maps' interiors with terrain (the code is generic), walking into Rebel Base through an airlock.

## Places you board with a pod had no guards handling (#187, #42; 2026-11-20; rivals.lua pointsOfInterest)
- A station (S.stations) needs a named interior AND docking nodes under its name, or an AI frigate. The Capital Ship on
  Space_Beta (Capital_Ai_Interior_2, boarded with a pod) has neither, so standing in it R.where() was nil: no garrison,
  no adoption of the NPCs the level spawns there (their GOAP brains don't run offline: idle, or stuck where they spawned),
  no stray sweep, no guard roaming. #187's report had "four Capital Ship defenders" spawned by the game there, then
  stuck moves; #42 is idle AI aboard a POI.
- Also measured: the Capital Ship has navmesh (floors at Z -740..460, its box centre at Z 1140), but
  K2_GetRandomReachablePointInRadius from the box centre finds nothing (0/6, every other interior 6/6): the centre is off
  the navmesh. K2_GetRandomPointInNavigableRadius from points spread over the box's height finds floor points (6/6).
- Fix: after the survey, named interiors that aren't stations, AI frigates or your own ship become S.pois, with entries
  (their own, RaidAINodeStart inside, else navigable points from K2_GetRandomPointInNavigableRadius) and no berths.
  playerPlace checks them after stations, so garrisonStation / sweepStrays / roamGuards run there; crews never dock at
  them (they aren't in S.stations). Log: "[rivals] boardable places without a dock: Scout Frigate (4k m2, 7 entries),
  Capital Ship (10k m2, 8 entries), Moon Base (107k m2, 8 entries)".
- Verified (Space_Beta, teleported into the Capital Ship): "you: in Capital Ship"; "Capital Ship: none of its own
  defenders, 3 soldiers", "garrison: 3 soldiers coming (2 at AI nodes)", spread pool seeded with 13 points; the three
  (2 BotPawn_C, 1 BotPawnGuard_C) visible, on the navmesh, controlled and patrolling.
- Not verified: them fighting you there (no fight came in a minute; the bridge's LineOfSightTo read false at every spot
  tried, so the test was inconclusive; and god mode sets bCanBeDamaged false, which they may ignore), and the game's own
  Capital crew being adopted (it didn't spawn on these runs: "0 placed NPC(s) to adopt").

## Nuclear mines defused in place (#197 part 3, 2026-11-20; defuse.lua)
- Nuclear_NodeMine_C is the same SubNodeActorMine_C as the small one (Base Damage 1000, Damage Radius_Inner 1000,
  Maximum 2500; Space_Alpha has 18). Same prompt and key (R at the helm, within 30 m; "R   Defuse the nuclear mine"),
  a bigger board: CFG.BOARDS = station 6x6/6/75 s, small 6x6/6/75 s, nuclear 8x8/12/120 s.
- Win: a Fuse (2x1) and 3 HiGunpowder (1x2, rotated into the free row) into the pocket; NuclearMaterial (3x3, too big for
  any pocket) appended to the stand-in's gifts_in.txt (require("pvebackend") .. "gifts_in.txt"); the stand-in puts it
  in the gift box within a second ("gifts: ['NuclearMaterial'] in the gift box").
- Lose: the mine's own explosion (ExecuteUbergraph entry 15) with Damage Radius_Maximum AND Damage Radius_Inner
  stretched to your ship + 5 m. With only the outer radius stretched, a nuclear mine 20 m off did 0 hull damage (its
  falloff past the 10 m inner radius); with both, hull 575 -> 0, LifeSupportDestroyed, the ship disabled and burning
  (the issue's "ship death").
- **Test hazard: god mode (bridge/god.txt) sets bCanBeDamaged false on whatever you control, which at the helm is your
  ship:** with it on, no mine blast hurt the hull (that's why a later small-mine test read 0). Test ship damage with it
  off.
- Verified in game (Space_Alpha, real R and clicks, ToolKit in a bag): nuclear board 8x8 "Cleared 0 of 52", won (loot
  and gift as above), lost (hull 0). Not done yet for #197: towing a nuclear mine home to the hold.

## Mine scans backed off (2026-11-20, #254 follow-up; defuse.lua)
- defuse.lua scanned every object for station mines (FindAllOf MineStaticActor_C, 45-77 ms) every 20 s on foot, and for
  space mines every 60 s at the helm, on every map: a small hitch everyone had (seen in the #254 profiles).
- Now each kind keeps its own list (walking to the helm and back doesn't rescan): 3 looks SCAN_EVERY apart, then every
  SCAN_LATER (90 s) to drop gone ones; a kind found nowhere after 3 looks isn't looked for again on that map ("defuse: no
  station mines on this map").
- Found on the way: Space_Alpha's station interiors have 10 station mines (MineStaticActor_C), and the on-foot prompt
  works there ("A mine. You need a ToolKit to defuse it", 2026-11-20): station mines on space maps, listed as not
  verified in the #197 part 1 section, are verified for the prompt.

## Nuclear mines towed to the hold (#197, the last part; 2026-11-20; defuse.lua tow, holdBlast)
- At the helm by a nuclear mine the prompt is now "R   Take the nuclear mine aboard" (no ToolKit needed to tow). R: the
  mine's Active? goes false, MineRotation stops (its light keeps pulsing), collision off, scale CFG.HOLD_SCALE (0.35: it
  fits the starter's hold), set down 60 cm above the interior's `SalvageSpawn` component (looked up by name among the
  interior's SceneComponents; the interior's middle if it's missing). One at a time ("Your hold already has a nuclear
  mine in it"). Small mines are still defused in place from the helm. The in-place nuclear board (#256) is gone.
- On foot within CFG.HOLD_REACH (3.5 m, 3D) of it: "F   Defuse the nuclear mine", the 8x8 nuclear board (kind "hold";
  `where(kind)` maps hold and station to on foot, space to the helm). Win: Fuse + HiGunpowder into the pocket,
  NuclearMaterial to the gift box, the mine destroyed. Lose: its own explosion with both radii set to CFG.HOLD_BLAST (30 m:
  everyone in the hold), plus ApplyDamage 100000 on your body and on your ship (inside.SpaceshipToPairTo).
- Verified (Space_Alpha, at the helm by Possess, real R and F presses, ToolKit given by a probe): prompt shown; tow logged
  "set down in the hold at -110620,-247526,3194"; the mine stood in the hold at 0.35 scale (screenshot); F opened the
  board; a won board (finish(true) through a probe) gave a Fuse and the gift ("gifts: ['NuclearMaterial']"); a second mine
  run out of time: "failed (out of time), it goes off", YOU DIED straight away.
- Not verified: the hull after the hold blast (the raid ended on the death), clicking a board to a win by hand, a ship
  other than the starter, extracting with a live mine aboard (it's left behind with the map), crew in the hold.
- Test note: an R tapped right after taking the helm can arrive before the prompt's update has picked the mine; hold it
  0.3-0.4 s.

## The defuse board: a safe start, one spare, a new look (#197, 2026-11-21; defuse.lua open, paint, tint, tick)
- Ask (user): too many deaths, and it looked ugly. A safe starting position, and a better look.
- Safe start: open() picks a cell off the edge, lays the charges around it (lay already keeps the first cell and its
  neighbours free) and reveals it before the board shows, so every board starts with a cleared area (9-12 cells on 6x6,
  30 of 52 on the 8x8 nuclear board in the tests). No more blind first click.
- One spare (CFG.SPARES = 1): the first charge you set off is caught (logged "a charge set off and caught"), shown as a
  dark red "*", and the line under the title says "No spare left: the next one blows". The next charge sets the mine
  off as before. Dense boards (12 in 64) can force a guess even from a clear start; the spare covers one.
- Look: ink panel with the launcher's orange strip and title, a time bar (ProgressBar) that turns red under 25 %,
  raised steel cells, cleared cells sunk dark, numbered cells tinted by the classic colours (1 blue, 2 green, 3 red...)
  behind a white digit, orange flags, matching buttons.
- **UE4SS pitfall:** TextBlock:SetColorAndOpacity({SpecifiedColor = ..., ColorUseRule = 0}) arrives as all zeros: the
  text went transparent. Passing the widget's own ColorAndOpacity back errors. Writing the property's fields
  (t.ColorAndOpacity.SpecifiedColor.R = ...) sticks but only shows if done before the widget is on screen. So text
  colours are set at build time only; anything that changes later is a Button:SetBackgroundColor or
  ProgressBar:SetFillColorAndOpacity (FLinearColor: those work).
- Verified (Space_Alpha, director probes, no real input): small board with 12 and then 9 cells opened at start, numbers
  coloured; a charge pressed through the board's own tick: caught, dark red "*", text updated, board still open; the
  time bar red near the end; out of time -> the mine goes off; the 8x8 nuclear board fits (30/52 opened).
- **Test hazard:** the desktop app can keep focus: SetForegroundWindow then fails silently and simulated clicks and keys
  go to whatever window is in front (here, the Claude app). The R presses that "didn't take" and some board clicks went
  there. Check GetForegroundWindow before sending input (scratchpad safeclick.ps1 pattern), or drive the board from a
  probe: swap a cell's button for one that reads as just released and call tick.
- Not verified: a win clicked by hand on the new board, a station mine (on foot) and the hold board with the new look.

## Sky seams in interiors (probed 2026-11-20, played to 2026-11-22; skyhide.lua)
- Symptom: a blue sliver of sky through seams in ship and station interiors while on foot, most visibly where the drop pod
  hatch ring meets its wall hole in the Rustbucket (`CurvedWall_Hole_9`, `SM_PodShell_DropPod01` of `FrigateInside_Starter_C`).
  The interiors are kits of wall and floor pieces, not sealed rooms, and the game never hides the sky for a player on foot.
  A line trace through the seam hit nothing within 60 m, so the blue is the sky behind the gap, not geometry.
- Measured (space map, `Node_Background_07_C` at -93028 929 -11846): 7 components, among them `SM_SkyDome` (material `MI_Sky_11`,
  scale 400, radius about 16384 m), `ExponentialHeightFog`, a `Sun` sphere (`MI_DevLight_Weak_Blue`, scale 200), a post process
  component and a directional light (intensity 5, not visible). The map has no SkyLight actor, no SkyAtmosphere and no
  VolumetricCloud; one SkyLightComponent exists, in `/Engine/Transient`; 7 post process volumes, 30 post process components,
  67 sphere reflection captures. Four height fog actors exist; the blue one has inscatter (0.64, 0.91, 1.00).
- Narrowing it down, all live probes restored after 20 to 30 s: a bisect that hid the background actor, then the pod hatch
  mesh, then the wall hole pieces, then a post process volume; a combined hide of 6 changes; hiding the sun alone and the post
  process alone; the four fog actors set to black; the dome alone (`SetHiddenInGame` plus `SetVisibility`, read back as hidden
  true, visible false). The dome alone leaves the fog's colour in the seam, the fog alone leaves the dome, so both are hidden.
- Fix: while you are on foot the dome (`SetHiddenInGame(true)`) and the fog (`SetVisibility(false)`) of the first
  `Node_Background*` actor are hidden, and shown again at a helm, in a pod, in a gun seat or when your view is any camera that
  is not your own body, so windows still show space. A map without such an actor is left alone. Nothing else on the actor
  (sun, light, post process, volume) is touched: another background actor, `Node_Background_06`, carries the world's only real light, and hiding
  that light visibly darkens a map (see "Stutter, lighting, bot aim, kit looks"). `SkyHide.reset()` undoes everything when a
  raid ends. A failed find is retried every 10 s.
- Wiring: `main.lua` requires it, calls `SkyHide.init`, `SkyHide.update(pc, Gunseat.seated() ~= nil)` from the director update
  and `SkyHide.reset()` where `ShipSpeed.reset()` runs.
- Live runs: version 1 (dome only, "aboard a ship") ran 6 minutes walking in and out of ships and sitting at the helm; version
  3 ran 30 minutes; the shipped rule is "on foot" and adds the fog.
- Result: Chandler played it 2026-11-20 to 22. The log shows `sky hidden: on foot` and `sky shown again` at each change between
  walking and the helm or a turret, no `sky change failed`, and the seams are black instead of blue.
- Reference: [docs/internals/SKY_SEAMS.md](../internals/SKY_SEAMS.md).

## Fire extinguisher hull repair and a taken ship's key card (2026-11-25; tested in game 2026-12-09, see "Ship damage, repair and keeping a taken ship" below; all in this file)
Reported by the user: the extinguisher (the real ship repair tool; the torch's hull repair from #70 was a stopgap) healed at the wrong
rate and not at all on a ship you took over, and players lost the taken ship's key card after going through an airlock.
- Where it came from: an `extinguisher.lua` had sat in the install since 2026-11-19 (and in `git stash` "pod-and-breaching-fix wip"),
  never committed, with a `R.aboardShip()` in the install's rivals.lua and three lines in main.lua. It watched the hull for a native rise and
  topped each rise up to 144 hull points a bottle (the TechRaptor ship guide: one extinguisher is about 25 percent of a Rustbucket's 575).
  Measured 2026-11-18: the native repair is about 1 hull point every 0.1 s on a 700 hull while sprayed at the engine, about 60 a bottle.
  On a taken ship the native repair never raised the hull, so there was nothing to top up.
- New `extinguisher.lua` (in the repo now): while you spray, it raises the hull itself, 24 a second (144 over a 6 s bottle) on any ship
  you are aboard (`rivals.lua R.aboardShip`: yours or one you took, or a rival's you boarded). A native rise counts toward the 24, so
  it is never doubled. Spraying is read from the tool's charge dropping: the extinguisher's BurstCounter reads 0 while it sprays
  (bridge/fire_probe.txt, 2026-11-18, hull rising with burst 0), and no RaidWeapon hook sees it. `blowtorch.lua` already stretches
  the charge of both tools (#438, 3x), so `Blowtorch.spentAt()` notes when it saw the item's StackAmount drop. Aim: the interior's
  `ShipEngineRepairInteractArea` within 80 cm of your aim line, 3 m out (the same area the torch uses), or any native rise. The hull and the
  interior's `ShipHullHealthChangeEvent` are told as the torch does. Life support (the broken pipe of a ship shot to 0) stays the torch's.
  With the 3x charge a bottle gives 432 points, not 144: `HULL_PER_SECOND` is the knob.
- Not verified: that the charge drop really shows each spray on the extinguisher's item (the torch's does), that the engine area is
  where the game's own repair is aimed, the rate by feel, a Heavy or other taken ship that borrows another interior.
  (2026-12-09: the charge drop does show each spray, the rate is about 20 percent of a 700 hull a bottle, and the engine block, not an
  area, is the target on Starter and DefaultScout interiors. Those lines are in the new section below.)
- Key card (space.lua, #311 and #410): `cardForShip` (you take the helm) used to return early when you already carried the card
  (taken off a crew body, #410), leaving the old ship's card in the KeyCard slot, which is the one the airlock reads. It now
  puts the card in the slot (removes the old one, adds the taken one's). `guardKeyCard` now marks that card as the one to keep: if the
  slot later holds a card of another ship (the game makes a card for your own ship at times), it puts the taken ship's back, five
  times at most, 2 s apart. It also logs what the slot holds whenever that changes ("key card: the KeyCard slot now holds ..."),
  because the loss after an airlock was seen only in player reports and no log shows what removed or replaced the card.
  Not verified: any of it in game; the station airlock accepting a card made this way for a rival interior is still the open question
  from #311. If the card is still lost, the slot lines in the log say whether it was removed or replaced.
- Test tool: tools/extinguisher_test/ (hurts your ship to a hull level, you spray the engine, it logs the rate: `OK` within 25 percent of 24 a second).

## Taking over a wrecked ship: helm turret list, camera, extinguisher (2026-11-18, branch pod-and-breaching-fix)
- Why the taken ship's helm did not fire: RaidFrigate::ServerFireFrigate_Implementation (0x183d160) returns when `SpawnedTurretArray` is empty, and otherwise
  fires only element 0 (when its `ControllerHere` at +0x2b0 is null, through vfunc +0x668). The bow gun actor is not used by the helm click at all.
  `fitTurrets` (rivalships.lua) destroys the hull's default turret, leaves that stale entry in the array, and spawns the plan's turrets without listing them.
  So a taken rival ship had an empty or stale list and the helm click did nothing. Camera turrets (`Base_CameraTurret01_C`) are not in the array either.
- Fix, in two places: `fitTurrets` now lists the turrets it spawns (overwriting a stale slot, else appending), and the take over block in
  rivalcombat.lua `checkStolen` does the same for ships that were fitted earlier, clears a gunner left on a turret, and logs
  "helm turrets listed N, gunners cleared M". Verified live on a scout, an interceptor and a fresh ship (shots go where the reticle is; the low shots are
  the shell arc, the reticle is left alone).
- Take over also resets the interior: `TotalShipHullHealth` to 1, the four `*Destroyed` flags cleared, `OnRep_ShipHullHealthChange`, and the alarm and
  life support flame audio stopped. The alarm stops and the gauge reads 100 percent. Not fixed yet: the engine fire and other damage effects stay lit
  (the hull emitters P_EngineDamage and so on, the `DamageEffects_*` calls and `Frigate_Damage_*` anims). (Corrected 2026-12-09: the
  engine fire, flames and gauge are driven by the interior's `ShipHullHealthChangeEvent` once the life support pipe is set, not by hull emitter
  properties; see "Ship damage, repair and keeping a taken ship" below.)
- Scout camera: `CameraFP` hangs off `CameraFPBoom` (a spring arm on the collision cylinder). On a scout the boom sits at the ship centre with arm 650,
  which put the view too far forward. `space.lua cameraFrame` moves that boom 150 units back, once per pawn, found through `CameraFP:GetAttachParent()`
  with no scan ("scout camera moved 150 units back on the hull"). Checked live, feels right.
- Fire extinguisher: this section's first version (topping up the game's own rise to 144 points) is superseded by extinguisher.lua as it is now (see the extinguisher section above: the mod raises the hull itself, 24 a second, on any ship you are aboard). The 2026-11-18 note below that nothing moved on a taken rival is resolved: DefaultScout has no repair area but has an engine block, which is now the target.
- Extinguisher test on a taken rival, 2026-11-18 (no result, kept honest here): sprayed fresh bottles at the engine of a taken Marauder Interceptor (hull and every
  state set by hand, then also the pawn owner set to the player's controller, then the full wrecked state with alarm): nothing moved, hull stayed where it was. A trace
  of the spray showed only the tool's own BurstStartFireEvent and BurstStopedFireEvent (RaidWeapon_Instant hit RPCs never run offline); the ship and its interior got
  no calls at all, so the game's own hit handling is native and invisible to hooks. GameplayStatics ApplyDamage on the ship does nothing to its hull (no error).
  The interior (FrigateInside_DefaultScout) has no engine part and no engine fire effect: only pilot seat, turret, helm gun and life support effects, and its life
  support pipe part reads Health 1.0 and MaxHealth 0.0 (same on the original Rustbucket). The one run where the spray did raise the hull (about 1 point a tenth of a
  second) was on an interceptor shot down in play, so the game's own damage code had set the state; hand set damage does not recreate it. Unknown: what exactly the
  spray looks for. extinguisher.lua only adds to a rise the game makes, so it does nothing when the game makes none; it is unverified and could be left out of the PR.
  To find the cause: shoot a rival down for real, board it and spray with the tracer on the ship, or look at what the Fast interior (the one the blue interceptor
  has, with an engine room) offers that DefaultScout lacks.
- OPEN AND HOT, keep pinned: every interior family has to be accounted for, not only FrigateInside_DefaultScout. Mod designs map to: Starter (Rustbucket);
  DefaultScout (Light Scout and all six Interceptors); Scout_Insides Cruiser, Breacher, Corvette, Assault, Raider, Marauder (one each); Capital (the six Heavies and the
  Capital Ship); Strike (Strike Frigate, Vulture); Capital/ Dreadnought, Raider Dreadnought, Capital Marauder. The game has 26, and the map's own AI ships use Fast_Ai and
  Strike_Ai. Take over, wreck damage, engine fire and extinguisher repair must be checked per family. On DefaultScout the repair parts are a helm gun part (100 of 100)
  and a life support pipe (Health 1.0, Max 0.0), and the engine is driven by the interior event PartHealthChange_Engine(Health, currMaxHealth) into
  HasEngineBecomeDamaged and the ABP_ShipEngine HealthChanged animation; calling the event by hand did not mark the engine damaged.
- Interiors: every Interceptor the mod spawns uses FrigateInside_DefaultScout (the Rustbucket and scout layout, NOTES "Rival interiors"). The take over
  ship we were chasing had a different interior (blue hull, the bridge in the middle with extra rooms). That points to the dedicated Fast interior, which
  only the map's own AI interceptor uses (FrigateInside_Fast_Ai_C), so it is probably not any of the six mod designs. The Light, Solar and Star Interceptors are not it
  (tested, all the scout style interior). Still open: find which hull and interior it was, then decide whether a rival interceptor can use that interior.
- Wrecks board with an undamaged interior (2026-11-18, read in game after breaching three busted interceptors): the hull pawn read 0 with life support and
  engine flagged destroyed, but the interior read `TotalShipHullHealth` 1.0 and all four of its `*Destroyed` flags false, so the engine shows 100 percent and there
  is no alarm or fire. The interior is not driven by the pawn's hull; nothing in the mod copies the pawn's damage to a rival's interior. The test ships were busted by
  writing the pawn, so this may be partly the test, but the 2026-11-18 Stray Dog report (a ship shot down in play, interior 100 percent) says real wrecks do the same.
  Done in rivals.lua `wreckInterior` (called from `damageFxStep` before `shipDamageFx`): for a rival with a loaded interior, the pawn's hull fraction and its four flags are copied
  to the interior, only ever adding damage, hull 0 only counted as dead once the crew's state is wreck (a ship reads 0 until it ticks), the ship you fly left alone, and a
  property only written when it reads as the right type. `shipDamageFx` then lights the alarm and the effects. The same copy was applied by hand to six busted ships in the
  running game and the mod's own fx step picked it up (hull, engine, turret, life support and helm gun all seen). Not run through the new code yet: it loads at the next launch.
  The take over reset stays as it is. Still worth doing: shoot a rival down for real and board it.
- Test method that worked: from bridge/dir_eval.lua, get the rivals state with `debug.getupvalue(require("rivalships").spawnShip, i)` (upvalue "S"),
  clear crews (destroy ships and turrets, state gone, `S.nextSkirmish = math.huge`), destroy turrets found with FindAllOf("RaidSubNodeActor_Turret")
  that are not the player's, stop the player's ship with `CharacterMovement:StopMovementImmediately()`, then spawn a fresh crew through
  `rivalcrews.newCrew` plus `rivalships.spawnShip(pc, c, at)` (hullRow picks the design), snap it to the spot, and a few seconds later
  (a ship reads hull 0 until it ticks) set hull 0 and the four `b*Destroyed` flags. Moving a docked ship does not work: the mod puts it back.
- Probe crash rules (each one crashed the game this session): never scan component classes (TextBlock, ParticleSystem, Niagara) with FindAllOf; never
  keep an object across ticks without checking it is valid; never call ServerFireProjectile on the ship pawn; never read a property that might not exist
  and then call something on the result (a ship census reading `InteriorToPairTo` did it); and never read the extinguisher actors that
  FindAllOf("Base_FireExtinguisher_C") lists (ammo, owner): that probe crashed the game on 2026-11-18, as the earlier watch on one did. Read the held weapon
  through the pawn instead, and only its class name. A probe that crashes stays in bridge/dir_eval.lua and runs at
  the next launch: move it away after any crash.
- Still to do: engine fire and damage effects after take over, the extinguisher run, a turret seat use on a taken ship (it crashed once, untested since),
  a Dreadnought (Heavy Frigate) take over, the pod breach animation (the original cutscene that slammed you into the side of the ship), pod sounds
  recheck, and the interceptor with the middle bridge interior.
## Ship damage, repair and keeping a taken ship (2026-12-09; tested in game unless marked)
Charts and tables: [docs/internals/SHIP_DAMAGE_AND_REPAIR.md](../internals/SHIP_DAMAGE_AND_REPAIR.md) and
[docs/internals/KEEPING_A_SHIP.md](../internals/KEEPING_A_SHIP.md). One session of live testing on a taken Galaxy Interceptor.
Each entry below is its own issue so it can be listed on its own.
- **Mantle and step height (own entry).** `features.lua CLIMB_HEIGHT` is back to 1, the game's own. The raised value let you walk
  onto boxes and railings. Tested.
- **Engine gauge and fire on wrecks.** The interior's `ShipHullHealthChangeEvent(OldAmount, NewAmount)` takes the hull as a share
  from 0 to 1. Given points it drew 52,500 percent. Fired with a share after the pipe is set, it drives the engine gauge, the
  animation, the life support flames and the broken part sound (bytecode, ubergraph 16596 to 13734). `R.setPipe` does the pipe and
  the event; a wreck gets 0, a take over gets 1. Not confirmed in game after the relaunch. The earlier note that the interceptor
  hull lacks the scout's `P_*` properties was wrong: the effects come from the interior, not from hull properties.
- **Extinguisher.** It heals the hull at 24 points a second while the charge is dropping and the aim is at a repair spot. One
  bottle is about 6 s and 144 points (the guides: 25 percent of a Rustbucket's 575). On a 700 hull Interceptor that is about 20.6
  percent, and the tester saw about 20. The Starter and DefaultScout interiors have no `ShipEngineRepairInteractArea` but do have
  `SkeletalMesh_Engine`, so the engine block is the target when the area is missing. The event gets whole percents, or the engine
  display shows decimals. The bottle empties in the game's own time (`EXTINGUISHER_CHARGE` 1, the torch keeps `TOOL_CHARGE` 3).
- **Tool ammo bar sawing.** The charge stretch ran every 0.1 s, so the bar fell, jumped back and fell again. It now runs every frame.
- **Key card with no id.** A rival's interior has an empty `KeyCardUUID`, so the taken ship's card read `Name!!Row` and the
  details were blank. `shipCardAtt` gives the interior an eight digit id and every card made for it uses it. Airlocks accept it.
- **Debris thrown too far.** `spacefx.lua explode` had lost its `FindFirstOf("World")` lookup, so a field read empty and the
  debris flew off. Put back as first written. Tested.
- **Pod flight stutter.** `census.lua` watches `RaidWeapon`, and the pod's gun hiding uses that list instead of scanning every
  weapon four times a flight. Not confirmed in game.
- **Bottomless mags lag.** With the F9 toggle on and a ship's turret in hand, the frame searched every inventory item once a
  second, about 60 ms a scan. After three misses it looks every 20 s. Tested by the profiler and the tester.
- **God mode left ships immune.** It sets `bCanBeDamaged` false on whatever you control and the ship kept it when you left. It
  now goes back on the pawn you leave.
- **F9 Extract now lost the ship.** It calls the plain `Client_GetOutWithLoot`, which saves no ship item, and the hook told the
  stand in the ship was lost. The hook now writes `ship_keep.txt` while F9 extract runs, and `keep_ship` puts the ship back.
- **A taken ship saved as the wrong ship.** The game saves from the interior, and Interceptors borrow the Light Scout interior, so a
  taken Galaxy Interceptor came home as a Light Scout named "The Deliverance". `settle_ship` writes the hull's row and the name the
  mod showed (line two of `ship_stolen.txt`). The hangar shows the game's own copy until the next login. Weapons: the item has no
  weapon field we know how to write, so the hangar shows the stock turret of the row. Not resolved.
- **Test lessons.** The running game uses its own launch time copy of the scripts (`RaidGame/Binaries/Win64/Mods/PvEDirector/Scripts`).
  Writes to the install apply at the next launch, and `package.searchpath` in a live probe loads that stale copy. To swap a module
  live use `dofile` on the install path, run its `init` and `setRaid` with the old module's upvalues, and replace the old function.
  A test crew with its whole crew dead and the hull at 0 is dropped as `gone`, not made a wreck: keep one member alive.


## Pod breach cinematic and the pod's own animation (2026-12-10; cinematic tested in game, rival pod animation not confirmed)
- Tool: a static reader of the cooked Blueprint bytecode in dumps/pak (names, imports, exports, then the kismet script in its disk
  form, with the in memory offsets worked out so jump targets match). It found what kdis.py could only find with the game running.
- Ability_DropPod_Breach (ServerInitiated): pod IsBreaching, Trigger_HudFade(true), then on ActivationMode. Authority (the only one
  offline): pod to the target's socket, attach sound, wait EndDelayTimeAmount (1.3 s), PC.ShipBreaching. Anything else (a client
  copy, never offline): PC.PlayBreachMovie(id, target) for a RaidFrigate (GetFrigateID), a RaidNodeActor or the colony cruiser
  (GetNodeSequenceTypeID). So the breach cinematic (level sequence DropPodBreach with a Seq_<ship> stand in, hull decal, explosion,
  sound) never played offline: the fade, then the dark with the body parked at 0,0,0. That is the "black void" the void camera hides.
- Static locations (merchant ship, colony cruiser, nodes) use the same ability and the node branch of it, so the mod's hook keys on
  the pod's own DropIsBreaching flag and asks the target for its id, not on rival ships only.
- FrigateID is the ship info row (a name). Rival hulls are shared base pawns, so every Interceptor reports FrigateFast_Ship: the
  rival design's row is passed for them (the game has Seq_GalaxyInterceptor, Seq_MarauderInterceptor ...).
- rivalcombat.lua breachMovie (CFG.BREACH_MOVIE): pod flag goes up -> PlayBreachMovie(id, target); logs "breach cinematic:
  PlayBreachMovie(id, class) from the ...". ForceStopSequnce once you are clear of the dark for 1 s or after VOID_BOARD_WAIT
  ("breach cinematic stopped"); the void camera is not set while it runs.
- Rival pods (podHit, CFG.POD_BREACH_ANIM, POD_BREACH_HOLD 1.6 s): attached to the hull, IsBreaching, then
  BreachingEffects_Part1_Movement(false). Part1_Movement(true) is the boost visuals and false is the breach animation (the 2026-11
  notes above had it the other way round). No game Blueprint calls these three pod events, only native code.
- DamageEffects_ShipHull takes a share 0 to 1 (see docs/internals/SHIP_DAMAGE_AND_REPAIR.md item 6); hullDamageFx gave 0 to 100.
  The first four hull changes log "hull read: GetHullHealth=...": compare it with MainHullHealth over the maximum.
- To check next launch: log lines "breach cinematic: ..." (what id and class, for a ship and for the merchant), whether the cinematic
  shows and the camera comes back, whether a rival pod shows its breach pose for about 1.6 s, "hull read:" and whether a damaged hull
  now darkens. If the pod pose does not show, read AnimBP_DropPod01 (not in the dump; the offline audit says it calls IsServer).
- Docs: docs/internals/POD_BREACH.md.
- TESTED (2026-12-10, Space_Solo_02 then Space_Solo_01, user report "it worked"): the cinematic played and the camera came back for a
  Light Interceptor wreck, a Light Scout wreck, your own rustbucket and the merchant ship. Log: PlayBreachMovie(FrigateFast_Ship ...),
  (FrigateScout_Ship ...) by the design row, (FrigateStarter_Ship, Ship_StarterFrigate01_Pawn_C) by the ship id, (Merchant_Ship,
  Node_MerchantWhitebox_01_C) by the node sequence type. "breach cinematic stopped" about 1 s after each. Not tried: Fortress, Spaceport,
  colony cruiser, the other rival hulls. Not confirmed: the rival pod's breach pose (not asked), the hull damage look at part damage
  (both hull reads were 0.0 on dead hulls, so the scale of GetHullHealth is still open).
- Found by this test: breaching your own ship lands you in a crevice of the hull shell (see docs/internals/POD_BREACH.md). FIX (NOT tested
  in game): rivalcombat.lua intoHome, same floor as the void rescue; look for "you breached your own ship" in the log.
- User report: bottomless mags still stutters. Read off bridge/profile.txt (profiler on, 2026-12-10 21:28): the only mags cost left after
  4ab3945 was FindAllOf(SIGISInventoryItem), 53 ms, once per weapon switch ("mags" max 55 ms in that window; before 4ab3945, 9 scans of ~65 ms
  per 10 s in a ship). debuggive.lua now looks through the player's own StashedItems (equipped guns are in it: Pockets.cells reads
  Prim/Sec from there), keeps the item by GUID, and does the world scan only the first time a gun isn't found there. NOT tested in game;
  expect no SIGISInventoryItem line in profile.txt on a weapon switch. The small stutter getting
  into a pod was the same scan (profile.txt 21:35:43, old code live: FindAllOf SIGISInventoryItem 56 ms, mags max 58 ms, worst gap 72 ms):
  the pod's gun has no item. The world scan now runs only for a gun in your hands on foot (11cc0bc). blowtorch.lua toolItem and loadout.lua itemById scan the same way,
  once per tool or gun, left as they are. The 60 ms hitches every 30 s in the same profile are RaidLockedDoor (minimap doors) and
  EscapeZoneSpaceGate_C scans, not mags.
- Hitches at the first pod flight and at a breach (profile.txt 2026-12-10 21:37:13 and 21:37:23, NOT tested in game): the first interior of a
  raid scanned RaidFrigateIntSpawn (53 ms, freeInteriorSlot), NavMeshBoundsVolume (57 ms) and NavigationSystemV1 (45 ms) (addInteriorNav) in
  the frame a pod neared a ship (116 ms gap); a breach into a station or an AI ship scanned the guard spot classes again, 3 x 50 ms
  (rivalbodies seedSpots through X.findAll, which looks again at 3 s), in the 318 ms gap. Now: rivals.lua's raid start survey keeps the
  spawn list (Census.all) and freeInteriorSlot reads it; startSpaceNav keeps the nav volume and system for addInteriorNav; seedSpots
  reads the raid's kept lists and looks fresh only when none is near the station. The rest of that 298 ms (the guard setup itself) is
  not measured: read profile.txt again after a breach.

## Fast Frigate breach test and keeping a ship taken in the level (2026-12-09 and 10)
- TESTED too (21:37, Space_Solo_01): the map's AI placed Fast Frigate (own interior and guards, not a rival crew): PlayBreachMovie(FrigateFast_Ship,
  Ship_FastFrigate01_Pawn_Ai_Child_C) by the ship id, stopped 1 s on, you landed among its guards (spotted at 5 to 8 m). The exit check moved
  you 714 units down (z -537 to -1251); whether that is the intended room is not confirmed.
- BUG (user report 2026-12-09 22:27, log UE4SS.log 02:25 to 03:24 UTC): flew out of the map's AI placed Fast Frigate (breached at 21:37,
  47 min inside; sky and level effects changed at 03:24:28 when the helm took you) and pressed F9: the ship was not kept. Measured: no "you took
  the" or "taken ship identity" line, no ship_stolen.txt, no "ship in play" in backend/server.log; keep_ship returned without a word because
  ship_out was empty (the raid went in on the starter Rustbucket, which is no stash item). Cause: checkStolen only matched S.crews hulls, and a ship
  placed in the level is nobody's crew. FIX (NOT tested in game): after two seconds at the helm of a ship pawn that is not S.playerShip,
  checkStolen writes ship_stolen.txt (the ship's FrigateID row and its name from CFG.HULLS: FrigateFast_Ship is the Light Interceptor) and
  logs "you took the helm of a ship from the level"; the stand-in then keeps it at F9 or the gate as it does a taken rival. keep_ship now logs
  "F9 extract: no ship on record" when it has nothing. Not covered: no key card is made for such a ship (needs an interior), so a station
  airlock can still refuse you, and S.playerShip stays your own ship (turrets, navmesh and the hull effects still follow that one).

## A docked ship was still a target (2026-12-10, NOT tested in game)
- Reported: the ship was docked and a rival crew breached it anyway. Bytecode and code reading: lookForFights (rivalcombat.lua) listed your
  ship as a target whenever it had hull and was in sight, and the boarding check in rivals.lua only treated another crew's docked ship as
  out of reach (`reachable`), never yours. Not confirmed: which crew it was and whether pods were already flying when you docked (the log
  of that raid only reaches the disk when the game exits).
- CHANGED, NOT tested in game: a docked ship (hull bDocked, or the interior's is_Currently_Docked: both used elsewhere in the mod) is not a
  candidate for a fight, a crew attacking it breaks off ("your ship docked"), boarders are not launched at it, and a party whose pods
  were on the way is stopped ("stopped: your ship docked"). Boarders already inside are left as they are.
- Also read, no change: the Busy start crew (features BUSY_START, on by default) is sent at you 15 s after the 30 s spawn grace, and the map's own
  stationary turrets (6 in Space_Solo_01) are not kept clear of your spawn point.
- Test: tools/test_docked_target.py (checks the function with stubs and that the call sites are in place).

## An airlock shut on you inside it (2026-12-10, NOT tested in game, cause NOT confirmed)
- Reported: the airlock closed while you were still in it. The log of that raid is not readable until the game exits, so which door and
  why is not known. The only code that shuts a station airlock door is rivalbodies.lua crewArrival (StartDoorEvent(false)), ten seconds
  after a docked crew walked out, if nobody stands within 6 m (a ball) of the chamber's floor point, or after 40 s whatever stands there.
- CHANGED, NOT tested in game: you count as inside when you are in the chamber's own box (the one crew.lua uses) as well as the ball, the
  40 s limit never shuts it on you, a chamber you stand in or within 3 m of is never picked for a crew to arrive through, and the
  shut logs "[rivals] <station>'s airlock <name> shut after the crew came in (N s)". If it shuts on you again with no such line, the game's
  own airlock cycle did it, not the mod: send the log.

## How the game's own airlock works, from its Blueprint bytecode (2026-12-10; Bytecode, native side NOT read)
- New tool tools/offline-audit/uadis.py reads the Kismet bytecode out of a cooked .uasset/.uexp pair (dumps/pak has many), so no running game
  is needed. Read: StationAirlockDockingAreaAbility, Ability_HangerFromBase, Ability_HangerFromShip, HangarDoor01, HangarDoorControl.
- Bytecode: StationAirlockDockingAreaAbility_C has DoorOpenEvent(bOpenDoor), EnableCollisionOnDoor, AirLockOpenCloseState(Old, New), the UI
  setters and BeginPlay. DoorOpenEvent calls the door's anim instance SetHangarDoorOpenClose(bOpenDoor), puts the control panels in state 2
  (busy), waits 11 s, then 7 s, then sets the panels back to state 0 (ready). That is about 18 s of cycle on the panels; the Blueprint closes
  nothing by itself.
- Bytecode: AirLockOpenCloseState (bound to OpenButton.OnState in BeginPlay): a new state of 0 turns the station side button's collision
  response back on for channel 3 (it can be used), anything else turns it off and shows panel state 2. So the station side button is dead while
  the door is cycling.
- Bytecode: both abilities (HangerFromBase from the station side, HangerFromShip from the ship side) do the same: get the last used
  interaction component, cast to RaidUseableAirLockComponent, ask CanHangerBeUsed(), then StartTransferProcess() (native), then end.
- Not read: what calls DoorOpenEvent(false), and when the transfer moves you; that is native code (RaidFrigateStationDock,
  RaidUseableAirLockComponent), which these files do not hold. The mod's crewArrival is the only Lua that closes a door (StartDoorEvent(false)).
- Hatch timeline to copy for a crew arrival: open (StartDoorEvent(true)), the door swings for about 7 to 8 s, the panels stay busy for about
  18 s; closing a door before that is over, or with someone inside, is not something the game's Blueprint does.

## Where the game's airlock timing lives (2026-12-10; Bytecode and exe strings; the native logic itself is NOT read)
- Measured: RaidGame-Win64-Shipping.exe keeps its code in an obfuscated section (.xcode, entropy 6.8, junk instructions between real ones), so the native
  airlock code (URaidUseableAirLockComponent, ARaidFrigateStationDock) cannot be read statically with capstone the way a plain build can. Its names are plain
  in the data section.
- Exe strings, class URaidUseableAirLockComponent: properties DoorOpenTime, DoorCloseTime, InAirLockTime, CurrentKeyCheck, DoorMeshTag, PCsForLevelUnload,
  StationAirLock, StationAccessButton, SisterComp; ship side bHangerInUse, Transferrring, PendingShipTransfer, DockedShips, MyDockedShip; functions
  CanHangerBeUsed, HangerDoTransfer, StartTransferProcess; enum EHangerEvent: SuccessOpening, SuccessAirlockDecompressing, KeyCardAccepted,
  KeyCardRejectedShipNotinDock, KeyCardRejectedWrongDock, KeyCardRejectedNoKeyCard, FailAirLockBusy, FailNoDockConnection, FailDoorAlreadyOpen,
  FailAlreadyDecompressing, FailTechnicalError.
- Bytecode: InAirLockTime is 9.0 in StationAirlockDockingAreaAbility and in all nine FrigateInside_* defaults, so no Blueprint overrides it; DoorOpenTime
  and DoorCloseTime are NOT set in any Blueprint, so they come from the native constructor. The ship's AirLockOpenCloseState(OldState, NewState) only
  switches the console button collision (state 0 on, 1 off) and the screen, it does not move the door; DoorOpenEvent(bOpenDoor) only plays the door animation.
- Reading: the game refuses a use while the airlock is busy (FailAirLockBusy, FailAlreadyDecompressing, FailDoorAlreadyOpen), so its own state machine times
  the door. The mod's StartDoorEvent(true/false) moves the door without telling that state machine. Not confirmed: whether the native timer then closes a door
  the mod opened (a possible cause of the airlock shutting on you).
- Next: tools/t_airlock.lua (read only, via bridge/dir_eval.lua) reads the native timers and states live. Not run yet.

## The airlock probe crashes the game; the swap itself is fine (2026-12-10 06:27 and 06:32; cause of the probe crash NOT found)
- Measured: tools/t_airlock.lua (dropped as bridge/dir_eval.lua) was followed by a game crash within a second both times: 06:27:34 UTC (as the player crossed an
  airlock; two earlier runs in the space world returned fine) and 06:32:41 UTC (standing still in Navy Outpost). Both times the file was never consumed, no Lua
  error, no crash file in the connected folders. Not run again; which property read does it (SisterComp, DockedShips, DoorMeshTag, GetOwner are the guesses) is NOT known.
- Measured: the same airlock swap at 06:32:23 UTC with the reworked census installed did NOT crash: window 01:32:25 worst frame gap 302 ms (3 gaps over 33 ms), next
  window worst 139 ms; garrison took 76 ms, adoptQueued 130 ms, one 169 ms update. Before the rework the swap gaps were 150 to 470 ms (profile 2026-12-10), so
  the swap is not clearly better yet: the 302 ms gap is not explained by a named section.
- So the earlier note about a census crash is withdrawn: the first crash also fell in the probe's second.
- Not done: reading the game's airlock timers. Without the probe the way left is the mod's own log (the "airlock ... shut after the crew came in" line) and watching a
  crew dock while someone stands in the chamber.
- Measured (crash reports in %LOCALAPPDATA%/RaidGame/Saved/Crashes, the 06:27 and 06:32 ones): both are EXCEPTION_ACCESS_VIOLATION reading address 0x18, with the
  same call stack hash. The fault is inside UE4SS.dll (UE4SS+388f37, called from UE4SS+87a0d4 and +87e809, under the director's Lua tick hook), a null object read at
  offset 0x18, not in the game's own code. That ties both crashes to the probe's Lua calls, not to the census.
- Bytecode and exe strings: DockedShips, bHangerInUse, Transferrring and PendingShipTransfer belong to ARaidFrigateStationDock (they sit next to DoorMesh,
  OpenButton, InSideComp in the exe's name table), not to RaidUseableAirLockComponent, whose properties are CurrentKeyCheck, DoorCloseTime, InAirLockTime,
  DoorOpenTime, DoorMeshTag, PCsForLevelUnload, StationAirLock, StationAccessButton, SisterComp. The probe read the first four on the component: a likely, NOT proven,
  cause. Not tried again.

## Raid condition: send every crew to one station (2026-12-10; NOT tested in game)
- New condition key `station = Navy Outpost` (conditions.lua; spaces and case ignored, matched inside the station's name). rivalships.lua chooseStation then offers only
  that station, free berth or not; a name that matches no station changes nothing. config/my_raid_conditions.txt "Airlock test" uses it, so eight crews dock
  at Navy Outpost for watching airlocks and soldiers far from you. tools/test_force_station.py runs the choice with stubs.

## Where the downed Capital Ship comes from (#612, 2026-12-11)
- Every space map has one MainWorldNodeManager_Beta_C (RaidWorldProcManager: NodeSpawnTable = MasterNodeSpawns,
  AIShipsToSpawn, MaxNumOfUniques = 3, ReplicatedSeed). It rolls each RaidWorldNode / NodePoint_C (SpawnTable,
  MajorRaidNode, bUnique, CurrentSpawnRowUsing) at load; the row names a MasterNodeSpawns row, which names the node
  actor (Node_CapitalShip_01_C, Node_PenalColony_01_C, ...) and its loot/AI tables.
- Node tables use the row struct /Script/SIGISPlugin.LootList: one int, Weighting at row +8.
- Space_Beta: Central_NodePoint3 (CentralNode_Beta_Table_01: AsteriodWhitebox only), Central_NodePoint4
  (CentralNode_Beta_Table_02: PrisonWhitebox only), 9 spots on NodePoint_Beta_Table_01 (Null 120, DecoSpace02 30,
  DecoSpace01/17/13/11 10 each, NuclearMineCluster01 10, SmallMineCluster01 10, CapitalShip 5: total 215, so 2.3 % a
  spot, 1 - (210/215)^9 = ~19 % a raid), 33 MineNodePoint_Table_01, 36 NodePoint_Deco_Table_01.
- Space_Solo_02: Central_NodePoint3 on CentralNode_Solo_02 (RebelBase 15, PrisonWhitebox 15). Its side-spot tables
  were not read. Capital_Frigate_01_Ai_Interior is streamed in always (LevelStreamingAlwaysLoaded); what's rolled is
  the node. AIShipsToSpawn on both maps: one FrigateInside_Scout_Ai_C, ChanceToSpawn 0.5.
- Raising CapitalShip's weight in the running game, then opening Space_Beta again: no effect, because the tables are
  loaded again per map (new address each load). A RegisterHook on RaidWorldProcManager:TimedSpawning never fired
  (called natively). So a knob needs a native hook that runs after the map's tables load and before the roll.
- Not found: where the Merchant's near-certainty on Navy Outpost comes from (likely that map's central table).


## Capital Ship location odds, the setting (#612, 2026-12-11)
- nodeodds.lua: NotifyOnNewObject on /Script/RaidGame.RaidWorldProcManager. When a map's node manager is created its
  node tables are already loaded and the spots haven't rolled, so the CapitalShip row's Weighting is set then: every
  LootList DataTable under /NodeSystem/NodePointTables/ with a CapitalShip row gets the game's weight (read the first
  time the table is seen) x the setting. One FindAllOf("DataTable") per map load, during the load.
- native/pvepatch.c pve_loot_weight(table, row FName index, weight or -1) -> weight before (or -1): walks
  UDataTable.RowMap (+0x30, 24-byte elements) and writes Weighting at row +8.
- Setting: F10 How many > "Downed Capital Ship location odds" (Spawns:CAPITAL_LOCATION, 1 = the game's own). The
  Capital ships condition sets 20. Conditions are applied on the map's first frame, after the roll, so nodeodds reads
  the picked condition's value directly (conditions.lua M.value).
- Space_Solo_02: NodePoint_Solo_Table_02, 9 spots: Null 120, DecoSpace02 30, MiniMine 35, CapitalShip 10, six others 10
  each = 255 (about 30 % of raids). x20: 200 of 445 a spot, ~99.5 % a raid. Space_Beta x20: 100 of 310, ~97 %.
- The Capital Ship is a unique node: with x20 several spots roll it, one Node_CapitalShip_01_C appears and the others
  stay empty, so those maps get fewer decorations, minefields and Mini Mines (one Mini Mine in 2 of the Solo_02 runs).
- Verified in game: with the condition, 3 of 3 Space_Beta and 2 of 2 Space_Solo_02 loads had one Node_CapitalShip_01_C
  and the log said `capital ship location: x20 (NodePoint_Beta_Table_01 5 -> 100)`; with no condition the weights read
  back 5 and 10 after loading. Not verified: the F10 slider itself (same CFG value the condition path sets), boarding the
  Capital Ship on a map where it rolled this way, other maps (no other table seen with a CapitalShip row).

## The new map, from Zer0ardiance's Rust mod (#741, 2026-12-31; native/pvemap, mods/PvEMap)
- What it is: `pve_map.dll` (Rust: the map alone, cut from their `crates/pve-mod` at 17b0359) and `main.dll` (their C++ UE4SS
  mod, without its frame timing and function dump), which hands it a small C interface (`loader/include/pve_abi.h`). It
  watches three functions: the raid controller's tick, a character's death, an item dropped.
- The switch: `Features:NEW_MAP` (F10 > Features, off by default). `scripts/mode.ps1` and `scripts/pvemode.py` copy `PvEMap`
  into the game only while it's 1, with `enabled.txt` and `dlls/pveproject.txt`, so it applies from the next start and off
  means none of it is loaded. Once running it writes `bridge/new_map_on`; minimap.lua stays quiet while that file is there
  and takes over again if it goes (a panic in the map, or it never started).
- Keys: N hides, M opens the full view (L in their mod; M here because it's the old map's key), B next task, wheel and + -
  zoom, right-drag or O turns. `bridge/minimap_cmd` works for both maps.
- Floors: the plans and Ahtu's drawings already in `assets/minimap`, or a scan. Their newer sheets
  (`assets/minimap/ahtu-full`) are not in this repo.
