# Rival crews and ships

Rival crews (rivals.lua and its modules): ship combat, docking, boarding, stealing and keeping ships, turrets and gunnery, ship speed and repair.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Player-like rival bots — survey (2026-10-31)
Goal (user): "player" bots with random realistic loadouts, their own ship AI, who board you and enter stations
through airlocks like players, and are much more dangerous than the normal bots.
- Space_Solo_01 already runs, offline: 2 crewed AI frigates (Ship_FastFrigate01_Pawn_Ai_Child_C with
  AiFrigateController_Interceptor_C, Ship_RedBaron_StrikeFrigate01_Pawn_Ai_Child_C with AiFrigateController_RedBaron_C,
  ARaidAIShipController, tree /Game/Blueprints/Pawns/BotBehaviorShip = BotSearchEnemyLOS + BotShootEnemy + waits).
  They fly patrols (v 800/1200) on their own. Their interiors (FrigateInside_Fast_Ai_C / Strike_Ai_C) sit at the
  station coordinates with a captain (GOAPNodeBot_Boss_C). RaidFrigate.PlayerVersionOfAIFrig names the player class.
- 25 GOAP bots (GOAPNodeBot_Raider_C 100-250 hp, GOAPNodeBot_Boss_C 200-250) on stations and in AI ships, ASLEEP
  (dilation 0, unpossessed; GOAP_Controller_C kept in bot.CachedPlayerController). Loadouts are already random
  (Sten, M1 Para, PPSH, Bren MkII, Mat49, AC14, Johnson, GreaseGun, Liberator shotgun, China Lake, Webley/1911...).
  Controller AIActionsRowname = brain row (AverageRaiderSemi, EliteRaider ...); brains DefaultBrain_{Average, Elite,
  Rusher, Camper, Suppressor, Semi, Melee, Warden, Baron...}. Team 1 (= the player's team!).
- GOAP brain does NOT run offline: woken + possessed + StartActiveEvent + StartGOAPEvent + SetTargetEnemy(player)
  -> CurrentAction stays "", no movement. (A SpawnAIFromClass'd GOAPNodeBot_Raider_C gets a GOAP controller and
  200 hp but no gun and AIActionsRowname None: the proc manager applies MasterAILoadouts rows.)
- Navmesh: the space map has a baked static RecastNavMesh-Common (RuntimeGeneration 0) with 8 NavMeshBoundsVolumes
  covering the stations / AI ship interiors: bots there project onto navigation. The player's ship interior is
  spawned at runtime (~-110657,-244583) and has NO navmesh -> needs a runtime bounds volume (borrow an existing
  NavMeshBoundsVolume's brush, scale to FrigateInside.InSideComp extent 2550x3600x1250).
- Player ship interior: FrigateInside_Starter_C, 7 BreachTransforms (relative to the interior, e.g. -1444,-393,700),
  ShipDock*PlayerStart components. Breach API seen: RaidSpaceshipInside Breached/StartBreachedEvent/SealAirLock,
  RaidPlayerController ShipBreaching/ClientBeenBreached/NotifiyBreached, Ability_HumanBreachedIn.
- Stations: 11 StationAirlockDockingAreaAbility_C (ARaidFrigateStationDock) at Navy Outpost 1-6 / Spaceport 1-5;
  URaidUseableAirLockComponent StartTransferProcess/HangerDoTransfer.
- Waking a bot without the director's full wake() gives the floating helmet (gear master pose) and arms out of sync
  with the gun (user saw both). Always use the full wake.
- CRASH: a bridge script reusing an actor kept in a Lua global from an earlier command (_G.TBOT, probably dead or
  destroyed by then) crashed the game inside UE4SS (AV 0x18). Never keep actor references across commands/frames
  without re-finding them.

## Rivals module (mods/PvEDirector/Scripts/rivals.lua) — first build, 2026-10-31
- Population = the map's FrigInteriorSpawn slots - 1 (Space_Solo_01: 12 slots -> 11 crews; solo maps 1 per ship,
  crew maps 2-4). Ships: Ship_FastFrigate01_Pawn_Ai_Child_C / RedBaron Strike Ai_Child via SpawnAIFromClass at
  ShipSpawn points; flown with direct MoveToLocation (no pathfinding). The frigate's own AI keeps issuing patrol
  moves, so ours is re-issued whenever GetImmediateMoveDestination isn't ours (before that fix nothing docked).
- Stations found by survey: navmesh volumes named by station airlocks (Navy/Spaceport), anchors (Fortress, Merchant)
  and AI frigate interiors; space targets = Node_* RaidDockingComponents / the AI frigate pawn. Which stations and
  AI frigates exist varies per run.
- Bodies: GOAPNodeBot_Raider_C with AIControllerClass swapped to the soldier's RaidAIController (CDO write), gun from a
  BotPawnMilitary_C donor whose CDO WeaponTable picks the tier (AI/Security/Commando). Gun re-attached to
  CharacterBody0 (raider CharacterMesh0 is the head). Struct row-handle writes (WeaponToSpawn etc.) fail in UE4SS.
- Space maps: director now rebuilds the navmesh at runtime (fresh dynamic RecastNavMesh + a volume around your
  ship's interior), ~3-18 s; then Rivals.update + the soldier AI run.
- Verified in game: 11 crews launch, dock (Merchant), attack your ship, pull alongside and board (bodies at your
  breach points, StartBreachedEvent alarm, boarders engage). First build was far too aggressive (rolled every 0.5 s):
  now one decision per sighting, ~20% attack, max 2 attackers at once.
- Breaching pods (WORKING, verified 08:33): Ship_DropPod_Pawn_C spawned with an AI controller crashes ~0.5 s later:
  a timer (pod delayforLocalSPawnAbility, default 0.5; fn RVA 0xa0ae0a0) casts Controller (+0x258) to a player
  controller and calls vtable +0x6c0 on the result with no null check; with no controller it returns early. Writing
  the CDO's delay did NOT reach spawned pods (crashed again). Fix: SpawnAIFromClass, then UnPossess + destroy the
  controller in the same Lua call. Pods spawn hidden (show them) and are flown frame by frame from the director tick
  (Rivals.frame), aimed each frame at ship.Mesh:GetClosestPointOnCollision (frigate exteriors are small, ~1200 long).
  On contact: K2_AttachToComponent(ship.Mesh, KeepWorld), pod BP events DropPodisBreaching(true) /
  BreachingEffects_Part1_Movement(true) / ForceDropBoostingEffectForBreach(), ServerSetFrigateBreaching(ship,
  "DockAim") (impl RVA 0x183da40: stores ShipBreachingTo/socket, starts ability 9 only for a RaidPlayerController),
  then SpaceshipInside:StartBreachedEvent + pc:ClientBeenBreached (both safe). 2.5 s later the rider's body appears
  at a breach point. BreachCheck (RVA 0x18252c0) = trace from the pod's own "BreachAim" socket BreachingDistance
  (1250) forward hitting a RaidFrigate / breachable node; target ships only have a "DockAim" socket.
- Testing: touch bridge/rivals_provoke (or F4) = nearest crew attacks now (12000 out, pods after ~10 s).
- Tools: scratchpad dis.py / fn.py / ufn.py pattern = procmem.read + capstone; UFunction Func at +0xD8; *_Implementation
  via the object's vtable (thunk shows the offset).
- Boarders "friendly, gun lowered" (fixed): the donor's gun only went into the raider's Inventory; arm() equips
  CurrentWeapon, which was empty, so they never fired. rivals.lua holdGun() equips it (ServerEquipWeapon) and keeps it
  attached to CharacterBody0 (equipping attaches it to CharacterMesh0 = the head, where it's invisible); re-checked
  every update. Verified: MG42 boarder armed on arrival, shooting once in sight (counted via a hook on
  RaidWeapon:ServerMultiSimulateWeaponFire). A ship spawned this frame reads MainHullHealth 0 until it ticks.

## Rival ships dock into berths (2026-10-31, user-confirmed)
- Bug: docked rival ships just stopped within 2500 of a dock volume and floated outside the station (random
  heading, several crews piled on one dock).
- Berths: station nodes answer `ReturnAreaEntranceMoveToLocation(ship, dockComp, out FTransform, out cam, out boom)`
  (out FTransform DOES marshal from Lua). Navy Outpost / Spaceport return the berth the docking ability flies your
  ship to (inside the hangar bay, nose-in; ignore the pitch/roll, they belong to a marker mesh: yaw = quat yaw).
  Merchant and Fortress return zeros: there the berth is the docking volume itself along its long axis, nose toward
  the node. Fortress' two volumes overlap (one bay) -> deduped. AI-frigate "stations" get two berths alongside
  (ALONGSIDE 3000, follow the frigate). Survey found: Spaceport 6, Merchant 2, Fortress 1, AI frigate 2.
- rivals.lua: a crew reserves a free berth (stations with free berths preferred; all taken -> wait off the station
  BERTH_WAIT 45 s, then go elsewhere), flies to the approach point 3500 out, glides in (DOCK_GLIDE 7 s, smoothstep,
  in R.frame), is held there (actor AND controller rotation: the ship's AI controller keeps turning it otherwise),
  and glides back out (UNDOCK_GLIDE 5 s) before flying off. flyTo is ignored while gliding.
- Calling RaidDockingComponent:FrigateDocking(ship) / sweeping the player ship into a volume from the bridge did
  nothing (the real flow needs the helm/ability); not needed.
- Screenshots: an always-on-top window masks the game for computer-use; use the console `shot` (bridge) ->
  %LOCALAPPDATA%/RaidGame/Saved/Screenshots/WindowsNoEditor/. bridge/t_view.lua / t_view2.lua aim the player's ship
  (possessed via pc:Possess) as a camera.
- 2026-11-29 (#592, Busy sky: few boardable ships, ships vanishing up close, all blown up or past the red barrier).
  Read from the code, NOT tested in game: (1) a leaving ship was destroyed ("extracted") wherever it reached or stalled
  near its exit, even right beside you; now it holds while within EXTRACT_HIDDEN (25000) of you or your ship (logs
  "holds off extracting"). (2) Nothing knew the play area: dogfight runs, break-aways and skirmish spawns (14-26 km
  behind you) could lie past the barrier. Now a play box (station boxes + ship spawn points + PLAY_MARGIN 15000, logged
  "[rivals] play box") clamps every flyTo target and rejects skirmish spots outside it. The red barrier actor itself
  isn't read (unknown class): if the box is too big/small, the barrier's class is the next thing to find.
  (3) Skirmish survivors extracted at once ("won their fight"); with Busy sky's 8 skirmishes that is most ships made
  and gone. SKIRMISH_WINNERS_STAY = 1 keeps them as ordinary crews (one station, then home). Not added: a minimum
  count of crewed ships (respawning). Suspected, unconfirmed: ships "disappearing" may also be ambient skirmish
  ships dying fast (diehard, 4v4) - a Busy sky last_game.log's [rivals] lines would tell.

## Rival ship combat (2026-10-31, rivals.lua)
- Why ships never fired: every frigate's DefaultInventoryClasses = InGame_BowGun_50Cal_C, never spawned offline
  (CurrentWeapon nil, also YOUR ship). And ARaidAIShipController::ShootEnemy (thunk 0x18dabc0 -> 0x17ed260) only fires
  if the pawn is a RaidFrigate with MyShipInside (+0xC90, a crewed interior: 0x1867230), hull > 0, BB Enemy a
  RaidCharacter with bShipAttackable (+0x54D), LoS, and the pawn's CurrentWeapon can fire. Rival ships have no
  interior, so their own ShootEnemy can never fire.
- Fix: `summon InGame_BowGun_50Cal_C` (console cheat, works) + SetOwner/Instigator/MyPawn/OnRep_MyPawn, append to
  ship.Inventory, ship:ServerEquipWeapon (armShips; your ship gets one too). Fired with gun:ServerStartFire/
  ServerStopFire from R.frame (fireControl): bursts while the target is within GUN_RANGE and GUN_CONE of the nose;
  the gun aims along the AI controller's view (K2_SetFocus target). Verified: rival vs rival 20-43 bursts per fight,
  ships sunk; your hull took hits (575 -> 540). Long range = many misses (GUN_RANGE now 6500).
- Swarming: the frigates' own behaviour tree (FindShipToAttack -> nearest ship, usually yours) steered every ship
  at you. Rival ships now get Controller.BrainComponent:StopLogic at spawn; rivals.lua alone decides targets/moves.
- Combat model: travelling crews size up every ship in sight (yours or another crew's) once per ATTACK_COOLDOWN,
  attack with aggression^2 x ATTACK_CHANCE (0.45), max MAX_ON_SHIP (2) attackers per target; shot at -> fight back
  (c.shotBy from fireControl, else you if close). Attack runs: fly at the target firing (nose slewed onto it at
  NOSE_TURN deg/s), overshoot 2500 past, swing out 5-7 km, repeat; break off after ENGAGE_MAX or when the target is
  gone; flee + extract below FLEE_HULL.
- Boarding (your ship only): decided per fight: BOARD_ONE 0.35 (crews of 2+, one member boards, ship keeps fighting),
  BOARD_ALL 0.08 (whole crew; solo crews' only chance). Boarders are a "party" (members flagged m.boarding, own
  materialize/dematerialize via a party table); pods take only them. Station visits leave boarders out. NOT yet
  seen in game (solo map = crews of 1 = 8% chance).
- Simulated clashes: two simulated crews docked at one station: SIM_CLASH_PER_MIN 0.25 that one loses a member.
- End of raid: GameState.RemainingTime (seconds; round 1500). Each crew heads out at EXTRACT_REMAINING (150-420 s
  left): flying crews extract, docked crews walk back to the airlock, undock and extract, boarders go back.
  Verified by setting RemainingTime from the bridge (300 -> flying crews left; 140 -> docked crew left and extracted).
- Stations: materialized rivals roam areas; hunters (0.25 + 0.5 x aggression per re-home) pick your area (logged
  "is hunting through your part of"). Not yet watched; rival bodies in one station don't fight each other (same team,
  director AI targets only you).
- Probe rule (crashed once): never touch an actor from FindAllOf without IsValid (destroyed ships are still listed).

## Event: the Red Baron in every raid (2026-11-16, #78; rivals.lua R.baron, F3 > Rival ships)
- Hayley on #78: event presets are welcome, guaranteed bosses first, reachable from the lobby, more loot when a preset
  makes raids harder. This is the first slice: one setting, BARON (0/1, off by default), in the F3 Rival ships tab. F3
  works in the lobby, and the value is saved with the other tuning (config/ai_tuning.txt, id Crews:BARON).
- The map's own Red Baron (Ship_RedBaron_StrikeFrigate01_Pawn_Ai_Child_C with AiFrigateController_RedBaron_C and a
  GOAPNodeBot_Boss_C captain) is rolled by the game per run and its GOAP brain doesn't run offline, so the guarantee is
  one of our crews: makeCrews turns crew 1 into the Baron's (at least one crew even with CREWS 0 / no slots).
  R.baron.make: the Strike Frigate design (no turret refit), a full crew (CREW_SIZE max), diehard, never a rusher,
  aggression 1, gunnery = GUN_SKILL max; captain "Red Baron" with the game's Baron_Head_Skel_01 / Baron_Body_Skel_01
  (headPath/bodyPath, as hired crew use), GearScale.spec(1) gear, helmet/chest/bag worn, 2x BASE_HP. He keeps the
  "rival" AI profile: ai.lua "boss" is weaker than "rival" (typeMod .75, miss .4).
- rivals.lua's main chunk is at exactly Lua's 200-local limit (adding even one top-level local fails scripts/luacheck.py),
  so the helpers are fields of R.baron. Check with luacheck before adding any local there.
- Tested in game (2026-11-16, Space_Solo_01, BARON set to 1 from bridge/dir_eval.lua, mod scripts from the branch laid
  over the offline copy): "solo map, 12 player slots: 5 rival crews"; "Red Baron's Strike Frigate (4) launched in a
  Strike Frigate (RocketArtillery): heading for Navy Outpost"; a Ship_RedBaron_StrikeFrigate01_Pawn_C in the world
  (bridge find); docked at Navy Outpost a minute later; no Lua errors. Not seen yet: the captain's Baron look in
  person, and a fight with him.
- Red Baron impostors (2026-11-21, #319 first pass, NOT tested in game): lore "three men have been brought in as the Red
  Baron. None of them was." makeCrews (rivalcrews.lua) rolls CFG.IMPOSTOR_CHANCE (rivals.lua, default 0.25; F3 Rival
  ships "Chance a crew's captain poses as the Red Baron", 0 = off) once per raid, never when BARON >= 1 (the Baron
  hunt condition sets Crews:BARON = 1). One crew with no condition hull and not the Baron's is picked; R.baron.impostor
  puts its captain in the Baron's head and coat (headPath/bodyPath, male, male voice) and sets c.captain to
  `"Red Baron" <his name>`. Crew, ship, health, gear roll, helmet and AI profile stay the crew's own (normal "rival"
  profile), so his cap is whatever he rolled, "not quite right". Shown only in the log: a launch-time line "a man calling
  himself the Red Baron (an impostor)" and the kill line "(a man calling himself the Red Baron: not the Baron)"; the
  game's kill list (killstats.lua) has no names, so nothing there. The Baron has no unique drop (BaronCap is an ordinary
  priced item in gear.lua), so nothing to withhold. Not done: other named bosses of #319, a nameplate.
- Progressive Baron chance (2026-11-21, #322 first pass, NOT tested in game): SPT's ABPS. makeCrews asks R.baron.roll():
  chance = BARON + BARON_RISE x (raids since he last flew), capped at BARON_MAX (never below BARON; BARON >= 1 or the
  Baron hunt condition = always). BARON_RISE defaults to 0 (off, so nothing changes until it is set; 0.05 suggested),
  BARON_MAX 0.6. BARON itself may now be a fraction (F3 step 0.05) = his base chance per raid. Log at raid start:
  `[rivals] Baron: base chance 0.00, +0.15 after 3 raids without him = 0.15: not this raid`. The count lives in a file the
  mod writes (R.baron.streak): backend/saves/<active save id>/baron_streak.txt, the id from backend/active_save.txt (only
  when that save's meta.json exists); without the launcher, or for a co-op joiner (PVE_BACKEND), baron_streak.txt in the
  backend folder. Chosen over the stand-in / state.json because the launcher only copies state.json between saves, so a
  file in the save's own folder follows the save (copy copies it, delete deletes it) and Lua never touches state.json.
  Caveat: the count moves in makeCrews, so a raid that never builds rival crews doesn't count. F3 Rival ships: BARON_RISE
  (0 = off), BARON_MAX. Not checked in game: the file is written, switching saves in the launcher, the F3 rows.
- Next (#78): event presets (config/event.txt or a lobby picker) bundling map + overrides, loot scaling for harder
  presets, other bosses.

## Rival hulls and turrets (2026-11-01, rivals.lua)
- The player ship designs live in DT_ShipInfo (26 rows: name, hull mesh, Turret01/02Type), DT_FrigateStats (speed,
  turn, armour, hull) and FrigData (interior prefab). The 26 designs are 6 base pawns (/Game/Blueprints/Ships/
  Ship_{Scout,Fast,,VIP,CapitalShip,RedBaron_Strike}Frigate01_Pawn) plus hull meshes in the same folders (same
  skeleton: SetSkeletalMesh keeps Soc_Turret01/02). All 6 fly under SpawnAIFromClass's plain AIController
  (MoveToLocation works) but have NO blackboard: setShipEnemy only sets focus for them.
- Turrets are separate actors (ARaidCharacterTurrent) attached to the hull mesh's Soc_Turret01/02 (scale 1.25). The
  hull blueprints spawn their own default turret (and 2 camera turrets); fitTurrets replaces the default one.
  Classes in this build (Ships_Extras/Turrets): SingleTurret01, Dual25mm01, 75mm_Turret01, RocketArtillery01 (12
  barrels), TorpedoLauncher (3). Triple/Flak/Howitzer/Nuclear/DualRockets have no class: mapped to the nearest.
- Firing without a gunner: turret:ServerFireProjectile(origin, dir, socketIndex) spawns its ProjectileConfig shell
  with its effects and explosion damage (verified: 75mm 120 + torpedo 300 took a Scout 650 -> 230). Projectile
  speeds (InitialSpeed): 25mm 18500, small shell 15500, missile 17500, 75mm 10000, torpedo 3500 (CFG.TURRET_TYPES;
  reading the CDO's ProjectileMovement from the director returned a UObject, not the number). FireRate/ReloadTime/
  TotalAmmo come from the turret. Turrets swing +-60 deg yaw, 0..15 pitch.
- Rivals: CFG.HULLS (weighted: scouts/interceptors common, heavies less, capital ships rare), 25% chance per turret
  slot of a refit with another type. Turrets fitted one ship per armShips pass; removed with the ship.
  Verified: 11 crews in 11 different designs, 58 turret shots in the first fights, crews extracting with hull damage.
- Lua checks: scripts/luacheck.py (the old lupa `load(...)` check never failed: load returns nil + message).
- Trailer capture: the lag was 30 fps CPU-encoded capture. rec.sh now records 60 fps with the AMD encoder at native
  size: the game holds 90 fps while recording. Never call FindFirstOf in a per-frame camera target function (19 fps).

## Player boarding and stealing rival ships (2026-11-06, rivals.lua; first build)
- Spawning FrigateInside_Starter_C at a free RaidFrigateIntSpawn slot with World:SpawnActor brings its own streamed level AND spawns + pairs its own hull
  (plain AIController, hull.MyShipInside set). Space_Solo_01 has 12 slots; yours takes one. RaidUseableFrigateHelmComponent:Interact(pawn) on that interior
  possesses whatever SpaceshipToPairTo points at, a rival's hull included: pc.Pawn becomes it. OnUsed is a delegate, not callable.
- Flow: your pod (pawn.bADropPod) within PLAYER_BOARD_PREP of a flying rival -> makeInterior; next crew update pairInterior swaps the auto hull for the rival's
  and adds a nav volume (addInteriorNav); within PLAYER_BOARD_RANGE of its centre -> breachInto: Possess the on-foot pawn at the first breach point, destroy
  the pod. Inside (place "rival", S.aboard) the crew materializes as "boarding" bodies. Crew dead: state "derelict", ship stops. Helm: checkStolen sees
  pc.Pawn == c.ship and makes it S.playerShip / S.homeInside; the crew goes to "gone". Your old ship stays where it was. Max PLAYER_BOARD_MAX interiors a raid.
- Interiors by design: see "Rival interiors" below.
- Verified end to end (bridge/bd_test.sh, Lucky Strike): interior ready, breached, 2 armed bodies in the ship, helm, "you took". NOT verified: a pod launched by real F
  (the dock's Interact does nothing from the bridge; test pods are spawned beside the hull and possessed), a fight with those bodies, helm by real F (bridge
  calls Interact), extraction with a stolen ship, leftovers of the destroyed auto hull (its turrets), the SetControlRotation facing line (added after the last run).
- Crew still alive when you take the helm: they stay as bodies, but their kills no longer count (crew is "gone").
- FPS: 90 dropped to 5-15 about 40 s into a map, BEFORE any interior was spawned, and not tied to nav building (90 while building, 7 idle). Wow.exe was the foreground
  window and Roblox open, game window in the background, 4.9 GB RAM free. Likely that, not proven: measure with the game focused.

## Rival interiors (2026-11-06, rivals.lua CFG designs `inside`)
- /Game/Data/FrigData column 0x18 (tools/offline-audit/frigdata.py) gives each design its FrigateInside_* class. All 26 load and spawn, and each pairs its exact hull variant.
- LoadAsset on a cooked Blueprint needs "Path/Name.Name": the bare package path does nothing, silently (no "Asset loaded" line), and the class then appears as Name_C. loadClass uses that form.
  LoadClassAsset_Blocking with a soft path table crashed in Lua marshalling; don't use it. tools/offline-audit/fnames.py searches the whole FName pool, cooked asset names included.
- Real levels: Starter, Scout (all scout classes), Capital (all capital classes), Strike, plus Merchant and the _Ai ones. Every Interceptor, every Heavy and the VIP point at /Game/Maps/Main/ShipBlockOut:
  a grey roofless box open to space, seen on screen. So Interceptors use DefaultScout, Heavies use Capital, the Vulture uses Strike. LevelPath is what the level really is here (checked in StreamingLevels).
- Strike and VIP interiors have 0 BreachTransforms: entryPoints falls back to the ShipDock*PlayerStart components, solid floor at Z 2430 on Strike. Helm spots are NOT safe to stand at: on Fast and Strike the spot next to
  the helm has no floor and you fall into space. Whether the helm can be walked to on each interior by a real player is unchecked.
- Verified with full runs: Heavy Raider -> Capital interior, Strike Frigate -> Strike interior: breach, 3 armed bodies, helm, stolen. Scout family spawned and floor checked, not boarded. Fast_Frigate_01_Ai_Interior is a real level
  that only the map's own AI ship uses; it could serve Interceptors better if a way to stream it for a second ship turns up.
- Pods vanish on impact: 3 hits in the last session with riders aboard after, no crash. Not watched on screen.
- Parent first (2026-11-19, #192): a player crash was the fatal `Could not find SuperStruct FrigateInside_DefaultScout_C
  to create FrigateInside_AssaultScout_C` (hash 5EB5779D...). Probed with GetSuperStruct: every Scout_Insides/* interior
  is a child of FrigateInside_DefaultScout_C, every Capital/* one of FrigateInside_Capital_C; DefaultScout, Starter,
  Capital and Strike derive from native RaidSpaceshipInside, and every hull pawn from Base_Frigate_Ship_C (your own
  ship's, always loaded). A plain LoadAsset of AssaultScout with DefaultScout not loaded worked (the engine loaded the
  parent), so the crash needs the parent part-way through the game's async loader at that moment; then a sync load of
  the child doesn't flush it but a sync load of the parent package does. makeInterior now loads CFG.INSIDE_PARENTS'
  entry first (and falls back to your interior class if the parent won't load). Tested: fresh game, Space_Alpha,
  bridge/rivals_prep -> "interior for the Rusty Mule (Assault Scout) loading" and "ready", no crash. The race itself
  was not reproduced, so this is the fix by reasoning, not a before/after.
- Strike pair (2026-11-25, #522): a player crash, same hash 5EB5779D..., read "Could not find SuperStruct
  FrigateInside_Strike_C to create FrigateInside_Strike_Ai_C". The mod never loads Strike_Ai (the map's Red Baron AI
  frigate brings it), so the per-interior fix above couldn't cover it. Now rivalbodies.preload loads and roots every
  parent interior (CFG.INSIDE_BASES: DefaultScout, Capital, Strike) in the lobby before the looks, so no raid map's
  async loader can find a parent half loaded. Rooting a class is safe (its outer is its package, not a world).
  The crash session's log wasn't in the zip, so what loaded the child that time is unknown; not tested in game.

## Keeping a stolen ship (2026-11-06)
- Works, by the game's own path: extracting at the gate while piloting a stolen hull goes through Client_GetOutWithLootAndShip, and the lobby (after the return to the menu) PUTs an inventory item:
  "47943293-StrikeFrigate_Ship-1-Vanquisher-0!0!0!0!0" equip true. The row is right for the hull stolen; the name is rolled by the game.
- The hangar lists it: MY SHIPS shows Vanquisher / Strike Frigate with the hull in the bay, its stats, and the green active bar with no click. Rustbucket is the "BACKUP SHIP". Slots 1/3. Reached with bridge/t_play.lua (splash Play) and
  t_tab2.lua (overlay Btn_TEMP_SubBtn_Hangar). PgosOverlay covers half the lobby after the 30 s sweep ends: t_tabs.lua hides it. InventoryMenuWidget.ActiveFrigate (+0x7B0) is null until the hangar page opens.
- A ship item with equip:true is in loadout.json, so it counts as gear: watch_checkout takes it out at raid start and only extraction writes it back (same id). Leaving a raid with `open MainMenu` or dying loses it. That is how the first test lost it;
  restored by hand (backend/state.before-ship-restore.json is the save without it). Round trip verified once: raid start took 47943293, gate, wrote 47943293 again, still in the save.
- The raid ignored it: Starter interior and hull both times, hangar opened or not, and the interior is named after the ship. Offline nothing reads the active ship when spawning you. It's independent of ActiveFrigate.

## Spawning your active ship (2026-11-06, replaces the in-raid swap idea)
- The travel URL takes ?SHIP=<FrigData row> (string at +0x409ad08, tools/offline-audit/strs.py). With it the game spawns that row's interior and hull itself. Without it, the Rustbucket. launchMatch reads the row from loadout.json and appends R.shipOption(row).
- Verified through the lobby button: Strike interior + hull, 1250 hull, cockpit deck, raid intro on screen, gate. bridge/rt3_test.sh <name> is the fresh launch path, rt4_test.sh the path from the lobby after a raid, sh_test.sh a bare open.
- Designs on the placeholder level have `stand`: launch on the stand-in row for its real interior, and R.ownHull replaces only the hull when loading finishes, from veilUntilAboard at raid.readyAt. Verified on a Heavy Raider: Capital interior, Ship_Frigate01 hull,
  950 hull, "hull is fitted" 1 s before "aboard". Bow gun fitted after. Turret and modules from the hangar are NOT applied to that hull.
- BUG found: on the FIRST raid after a game launch the interior has no name (ShipInfoItem not linked; on later raids it is) and extraction saves a made-up item: new id, new name, and the ?SHIP= row. A Heavy came back as FrigateCapitalShip_Ship "Helldiver".
  Why the first raid differs is unknown. Client_GetOutWithLootAndShip is what fires for a piloted ship; plain Client_GetOutWithLoot does not, so "extracted with" isn't logged and the mod's own menu return isn't used.
- Fix: stand-in remembers the ship at checkout (state ship_out) and settle_ship turns the next NEW ship item PUT into that exact item. Stolen ship: rivals.lua writes backend/ship_stolen.txt with the hull's row; the item keeps the game's id and name with that row.
  Death: hook Client_DiedCloseInv writes backend/ship_lost.txt, which clears ship_out.
- Verified in game: Heavy Raider from a fresh launch came back as 47943293 HeavyRaider_Ship Vanquisher, Capital interior, 950 hull (the game linked the item itself that time, so the first-raid bug is intermittent and was NOT reproduced). The bad item itself is covered by
  tools/test_settle_ship.py, using the real "Helldiver" write. Stolen Heavy Frigate saved as FrigateHeavy_Ship "The Leviathan" (ship_stolen path). Leviathan flown back in the next raid on the stand-in path, name shown. Death by ApplyDamage (Suicide isn't callable): back to the menu, ship gone, ship_out cleared.
- Leaving in a stolen ship loses the ship you came in: only the stolen one is saved. Several owned ships: which is active in loadout.json not checked. Hangar turrets and modules
  aren't applied to stand-in hulls. Nothing here was played by hand: helm, pods and gate were driven by scripts. Scratchpad tools setship.py, resetship.py need the stand-in stopped. Saves: backend/state.before-save-fix-test.json holds the pre-test save with the Vanquisher Strike.
- Quit then buy (fixed, verified in game by bridge/qb_test.sh): settle_ship now only acts when ship_out has gate=true. The mod hooks RaidPlayerController:Server_EnterEvacRaidVolume (no params) and LeaveEvacRaidVolume and writes backend/ship_gate.txt, 1 or 0.
  So a quit leaves ship_out unflagged and a ship bought afterwards is left alone. Client_GetOutWithLoot (on foot or by pod) now also clears ship_out: your ship stays behind.
  Verified: "ship in the gate: True" logged 1 s after the gate, Vanquisher back as 47943293. Then launch, `open MainMenu`, BuyShipFromShipShop(CorvetteScout_Ship): saved as 8989145 CorvetteScout_Ship "The Colossus", with ship_out still unflagged and untouched, cash written.
  The bought item's quantity field reads 0 where an extracted ship reads 1: that's the game's own write. LeaveEvacRaidVolume (gate=0) wasn't exercised.
- Test: bridge/qb_test.sh from a fresh launch (gate extraction, then launch, quit, BuyShipFromShipShop via t_buy.lua). Costs in-game cash and loses the ship on the quit: backend/state.before-quit-buy-test.json is the save to restore, stand-in stopped.

## Rivals arrive through airlocks (2026-11-07, later)
- Every station with RaidFrigateStationDock airlocks (StationAirlockDockingAreaAbility_*: Navy Outpost, Spaceport, Asteroid Mine, Penal Colony, Rebel Base, Moon Base, Colony Cruiser, Planet Killer) gets st.locks in survey(): chamber floor (InSideComp box), station-side button (OpenButton). Fortress, Merchant, Mini Mine have none: old arrival (pop in at an entry point).
- A docking crew takes c.lock = pickLock: berth i -> airlock i (sorted by name), skipping one your ship is docked at (DockedShips) or another docked crew holds. Docking while you're inside (FRESH_DOCK 25 s): bodies are built in that chamber (door closed, out of sight), crewArrival holds them (no rehome/patrol) for ARRIVAL_MIN 6 s and until armed (ARRIVAL_WAIT 12 s cap), then StartDoorEvent(true): the game's own hatch sequence (wheel, steam, opens in ~8 s; the passage unblocks at once, so they wait DOOR_OPENING 7 s), then walk to lockExit (past the button) and search as before. The door closes (StartDoorEvent(false)) ARRIVAL_CLOSE 10 s after, once nobody stands in the chamber. Leaving: they walk back to the same airlock.
- Verified: Asteroid Mine (2 of 2 and 3 of 3 in the chamber), Penal Colony (1 of 1), Navy Outpost on Space_Solo_01 (2 of 2); frames show DOCK-3C open and a rival stepping out. Open/close checked by eye from inside a chamber. bIsOpen stays false through StartDoorEvent; DoorMesh / bone reads don't show the animation (and GetBoneName/GetSocketLocation from Lua crashed the game once).
- Not done: a cue before the door (the hatch sequence itself is the warning: ~6 s cycle + 7 s opening); linking the ship's real dock to the airlock (the berth -> airlock map is a fixed assignment, not what the game would pick).
- Tools: bridge/t_lockprobe.lua (doors, chambers, paths; LOCK_OPEN/CLOSE), t_inchamber.lua, t_watchlock.lua, t_arrivals.lua. backend/state.before-airlock-test.json.

## Pods, parked ships, the Mini Mine berth (2026-11-07, evening)
- Black void after a pod breach (user): the pod hit a rival ship parked at the Mini Mine (state "docked"). playerBoarding only made interiors for flying crews, so the hull had no MyShipInside and the game left your on-foot body where it parks during a pod flight, at 0,0,0. Docked ships are boardable now. rescueFromVoid: on foot within VOID_NEAR (3000) of 0,0,0 for VOID_RESCUE (3 s) -> moved to your own ship's first entry point, with a message. (The user's stuck game was rescued by bridge/t_rescue.lua.)
- Guard on parked ships (user: no easy cheese): a docking crew gets c.watch = SHIP_WATCH 1-2 extra members (setWatch, newMember, crew team, rolled like the crew, kept for the raid). Boarding a docked ship materializes the living watch at breach spots other than yours (mode "boarding", alert). The docked branch no longer dematerializes boarding bodies (it did every update: the watch was rebuilt over and over). Verified: Stray Dog, 2 of the watch aboard, 26 and 30 m from you, team 20, armed; logged once.
- **Unguarded hulls (2026-11-24, #429; NOT tested in game).** When a docked crew's raiders all died (simulated "died raiding", or killed in the station), `crewAlive` (members only) went false and the ship became a "derelict" with its living watch never materialized: an undamaged hull, often parked in the open at a breached-in hold point, free to take. Now the living watch becomes the crew (log "raiders dead, N of the watch keep the ship"), and boarding a docked ship with no watch left materializes its crew. Not verified: that this is the case players hit (capital ships with no crew ever spawned weren't ruled out).
- Grease Gun on the pod (user: the gun they carried): while pc.Pawn.bADropPod, main.lua hides the on-foot body's Inventory guns (SetActorHiddenInGame) and shows them again on foot. Verified hidden=true in the pod, false after.
- Ship flying into the Mini Mine rock: (1) its one berth was the 0.8 m RaidDocking00 marker 7 m under the real RaidDocking01 dock (dedupe kept the first): now the biggest volume of overlapping ones, and BreachVolume components are not berths (the biggest-volume rule had picked the Colony Cruiser's). (2) Crews waiting for a full station held at approach + c.id x 900 in X, + 1500 Z: now HOLD_OUT 2500 + spacing straight out along the approach lane. Verified: docked ship 5 m over RaidDocking01 at rest; three waiting ships 115-180 m out, drifting in open space. Each berth is logged at survey. The Mini Mine's position differs per run.
- **Quick deploy (2026-11-24, #459; NOT tested in game).** F9 "Quick deploy to the nearest station" (debugactions.lua, rivals.lua R.quickDeploy): in space, on foot aboard your own ship (not at the helm: leaving the helm by Possess wasn't verified safe), puts your body on a projected walkable entry of the station whose box centre is nearest your ship, fades in from black over 1.5 s, and sets S.podSeen so playerBoarding's podExitCheck runs 1.5 s later as after a pod exit. Not the game's pod launch (hatch:OnUsed from Lua starts the pod at garbage coordinates, see "Pods" above). Log "[rivals] quick deploy: <station>, N m from your ship, at x,y,z". Unverified: the landing spot is on the floor, the fade call's colour struct, crewmates catching up (no S.breach: crew.lua's breach follow is for rival ships only), and stations near 0,0,0 (void rescue range).
- Tools: bridge/t_podto.lua (POD_PHASE spawn/step/guns, POD_NEAR, POD_OFF), t_whereami.lua, t_bowguns.lua, t_shipsnear.lua, t_rescue.lua. Interiors cap PLAYER_BOARD_MAX 4 per raid; a pod's route can board another ship first (that's correct).

## Pod gun and ramming a rival (2026-11-08, ~13:00)
- User: their gun still showed on the pod (Pistol Training loadout), and ramming a rival with a pod never breached. Log: the Brass Monkey's
  interior loaded at 12:51:59, then about a minute of pod flight with no breach. breachInto needed the pod within PLAYER_BOARD_RANGE (1800)
  of the hull's CENTRE; the hull stopped the pod farther out. Now the pod also breaches within PLAYER_BOARD_TOUCH (600) of the hull's
  collision surface (rivals.lua hullGap, ship.Mesh:GetClosestPointOnCollision).
- Pod guns: main.lua hidePodGuns hides every RaidWeapon whose MyPawn is your body or that sits within 8 m of the pod, plus Inventory and
  CurrentWeapon. Hidden flags are re-applied every update (the old fix hid once), FindAllOf scans run at 0/1/4/10 s into the flight,
  and each gun hidden is logged once as "pod: hid <name> (carried|held|yours|on the pod)". Any pawn whose class name has "Pod" counts as a pod
  too (escape pods). NOT verified in game yet: copied into the game's Mods folder while the user was at the menu.
- Gun attachments on the pod (issue #18, 2026-11-15): a gun's attachments are actors of their own in its slots
  (RaidWeapon MuzzleSlot / SightSlot / LowerRailSlot / UpperRailSlot / MagSlot / StockSlot / SpecialSlot, e.g. a Mat49's
  Attach_Mat49_Wooden_Stock_C and Mat49_Default_Magazine_C), so SetActorHiddenInGame on the gun left them drawn. hide()
  now hides the slot actors too and keeps them in raid.podGuns, so the on-foot pass shows them again. Test save: a
  stash string with the stock in the 6th attachment slot (`<id>-Mat49Rifle-32-100-0-0-0-Prim-0!0!0!0!0!Mat49WoodenStock!0`)
  spawns the gun with StockSlot = Attach_Mat49_Wooden_Stock_C (so the 7 slots run Muzzle, Sight, LowerRail, UpperRail,
  Mag, Stock, Special, and a slot holds the attachment's row). Launched by InteractionDetection + ServerUse on
  RaidUseableComp_DropPod01: before, the hidden guns' StockSlot/MagSlot actors were still visible; after, all hidden
  (held, carried and the pod's own copy). Not seen: showing them again back on foot (the pod never landed in the test).

## Ship damage visuals / incapacitated state (2026-11-08, FIXED, see end of section)
- Measured in game (Space_Solo_01, Starter, bridge/t_shiphit.lua = real GameplayStatics:ApplyDamage on your hull; t_shipdmg.lua reads state):
  the server side works offline. Interior TotalShipHullHealth is a fraction (575 -> 425 = 0.739). At 0 hull the ship is NOT sunk:
  LifeSupportDestroyed turns on (interior and hull bLifeSupportDestroyed), i.e. the incapacitated state. Systems held only PrimGun=100.
- Nothing shows: the hull AnimBP's b_HullIsDamaged / f_isHullDamaged / b_*IsDamaged stay false at every hull level, and the interior
  BP's reactions (FrigateInside_*: ShipHullHealthChangeEvent, OnLifeSupportDestroyed, CriticalDamage_AmbientLighting,
  TakeDamage_MakeLightsOnShipFlicker, ShipHealthIsCompletelyDamaged, components P_Damage_LifeSupportComp/HelmGunComp/TurretComp,
  Audio_ShipAlarm, Audio_LifeSupportFlames_Part1, Widget_ShipOverallHealth) are only reached from RaidSpaceshipInside::OnRep_*
  (OFFLINE_AUDIT item 8), which nothing calls offline. Same bug class as OnRep_WeaponHasBroken (main.lua).
- Calling ins:OnRep_ShipHullHealthChange(old) and ins:OnRep_LifeSupportDestroyed(false) by hand runs without error, but the AnimBP flags
  stayed false and one screenshot pair showed no clear change; whether they light the interior was NOT confirmed (the component probe
  crashed the game, see below). The hull's BPI_ShipAnimations Frigate_Damage_* calls are likely made from another path (CheckFrigClientDamaged?).
- Fix plan: per update, for S.homeInside and each rival c.inside, remember TotalShipHullHealth and the 4 *Destroyed flags; on change call
  the matching OnRep_* with the old value, and call the hull AnimInstance's Frigate_Damage_Hull/Engine/Turret/HelmGun(bool) if still off.
- Probe hazard: reading ins[comp]:IsActive()/.Template on the interior crashed (AV 0x18 in UE4SS; pcall does not catch it). Check
  comp:IsValid() first. Also hit the known load crash (UE4SS +0x555046 -> game +0x1c3574e) once at raid load.
- FIX (rivals.lua damageFxStep, run each R.update): for S.homeInside and every crew's c.inside, remembers TotalShipHullHealth and the 4
  *Destroyed flags (first look starts from undamaged); on change calls OnRep_ShipHullHealthChange(old) / OnRep_*Destroyed(old), and
  calls Frigate_Damage_Hull/Engine/Turret/HelmGun(on) on the hull's and its CurrentWeapon's AnimInstance. Logs each system flip.
- Verified (Space_Solo_01, Starter, bridge/t_fxstate.lua = read-only component check with IsValid first): after 300 damage the AnimBP's
  b_HullIsDamaged turned true (was always false). At 0 hull (life support destroyed): Audio_ShipAlarm and P_Damage_TurretComp went
  active (were off at 48%). P_Damage_LifeSupportComp / Audio_LifeSupportFlames_Part1 were already active at 48% (baseline unknown).
  Screenshots showed only a subtle lighting change from the corridor. Engine/turret/helm-gun destruction and rival ships not tested.
- Rival hulls (2026-11-14): they still looked pristine when disabled. The hull pawn BPs (Ship_*Frigate01_Pawn_C) carry their own
  exterior emitters P_HullDamage01-04, P_EngineDamage, P_TurretDamage, P_HelmGunDamage and events DamageEffects_ShipHull(DamageAmount_Percent)
  / DamageEffects_Engine/Turret/HelmGun(TurnOn), also only reached from replication, and damageFxStep only covered ships with an interior.
  FIX: rivals.lua hullDamageFx runs on every crew's c.ship and your hull: one more P_HullDamage emitter lit per quarter of hull lost, all four
  plus engine/turret/helm-gun fires at 0 hull (or life support destroyed), a destroyed system lights its own fire. Activate(true) +
  SetVisibility after comp:IsValid(). Also calls DamageEffects_* (scale of DamageAmount_Percent unknown; we pass hull left 0-100; CORRECTED 2026-12-10: it is a share 0 to 1, see "Pod breach cinematic ..." in [space.md](space.md)).
  Verified (Space_Delta, Patrol Scout, bridge/t_hullfx.lua via ApplyDamage): 650 pristine, 450 -> 1 emitter, 250 -> 2, 0 -> all 7 on and
  "[rivals] hull fx: ... disabled" logged; screenshots show the wreck burning. Not moving at 0 hull is the game's own disabled state.
- Testing note: a bare `open <map>` from the menu has no PID and asserts "Couldn't spawn player: PlayerID is null" (or crashes in UE4SS
  at the splash). Start test raids with bridge/mm_launch.sh (waits for login, Play, lobby launch).

## Manning a turret yourself; crew gunner owns the turrets (2026-11-08, gunseat.lua + crew.lua)
- What works natively offline: F on a gunner seat (RaidUseable_TurretControl01; the camera turret seats too) moves your view to
  the turret's camera, which follows your mouse, and sets pawn.MYTurret + turret.ControllerHere = your controller. Missing:
  the turret never turns, the fire button reaches none of the turret's fire functions, F doesn't stand you up, and
  TurretControlUsing / OnRep_SetGunning (sitting anim) never happen (SendGunnerSeatOnRep is Role-gated, audit item 9). The
  native code reading MYTurret sits in Denuvo-moved code (no plain [reg+0x6c8] reads in the RaidGame range), so no patch.
- gunseat.lua (per frame on space maps, Gunseat.frame from main's frame block): when MYTurret appears it calls
  SendGunnerSeatOnRep(LastInteractionComp) + OnRep_SetGunning, marks the turret IsOccupied; each frame TurretLocalRot =
  camera direction relative to the hull (verified: barrel socket yaw = camera yaw); left mouse (IsInputKeyDown) fires the
  turret's own ServerFireProjectile along the camera from its barrel sockets at FireRate, magazine TotalAmmo, ReloadTime
  (AmmoLeft kept in step), and calls pc:ClientFiredTurret (what rivals hook as "you fired"); a fresh F press after 0.5 s
  stands you up (view back to the body, MYTurret/TurretControlUsing/ControllerHere cleared, TurnOffTheGunner).
  Bridge tests: bridge/gunseat_fire (exists = fire held), bridge/gunseat_leave (one F). Driver: gs_test.sh then gt_run.sh.
- Helm vs crew gunner: RaidFrigate::ServerFireFrigate_Implementation (0x183d160) fires SpawnedTurretArray[0] (vfunc +0x668)
  whenever that turret's ControllerHere (+0x2b0) is null, i.e. the pilot also works an unmanned turret. Online a gunner
  in the seat filled it; our crew gunner never did, so you and the gunner both fired it. crew.lua holdTurrets() puts your
  controller in ControllerHere of every turret the gunner works while it does (view unaffected, its direct
  ServerFireProjectile still fires), releaseTurrets() takes it back when you leave the helm, the gunner is down or the hull
  dies (not a turret you sit at yourself). With no gunner the pilot still fires the turret, as the game does solo.
- Verified (bridge only, no real input): pilot ServerFireFrigate fired the turret with ControllerHere null and not with it
  held (only rival turrets in the counts); released to nil after leaving the helm; seated at the gun turret, 6 shots in 4 s
  (ServerFireProjectile + NetMultiFire + ClientFiredTurret each 6), seat registered, occupied, barrel follows the camera; F
  test stood up cleanly. NOT verified: a real mouse click / real F at the seat, whether the body's own gun also fires on
  that click while seated, shells hitting a rival, the turret HUD (TurretFirstTimeOpen/RefreshTurretInfo called, nothing
  visible seen), camera-turret seats' shots.

## Ship gunnery: variable rival aim, crew gunner by level (2026-11-08, rivals.lua gunAim + crew.lua gunnery)
- Before: every turret shot used a perfect lead and only the turret type's own spread, so every rival crew aimed the same,
  and your gunner's spread was rolled once at hire (a promotion never changed it).
- Now each rival crew rolls a gunnery skill (GUN_SKILL 0.3-0.9, logged in "engages ... gunnery 0.xx"). fireTurrets
  keeps their aim per target (c.aim): a new target starts off by GUN_FIRST_MISS deg (crack: 30%) with the lead misjudged
  by up to GUN_LEAD_ERROR; each volley walks GUN_SETTLE of it off (green: half); the target turning puts GUN_JINK deg per
  10 deg back; a green gunner drifts GUN_WANDER deg per volley; spread = type spread x TURRET_SPREAD x GUN_SPREAD_SKILL.
- Your gunner: crew.lua gunnery(m) = GUN_SKILL[1]..[2] (0.2 at level 1 to 0.9 at level 5, linear, read live so promotions
  count) - aimRoll x GUN_TALENT (lifelong, +/-0.1). Passed through R.gunnerFire(turrets, tgt, now, S.gun). hire.lua's old
  gunSpread is no longer rolled (old saves keep a harmless field).
- F3 menu: new "Ship guns" tab (all rivals.lua GUN_* above) and three rows on "Your crew". Tabs are now split evenly over
  two rows (14 tabs; the third row used to run into the Difficulty buttons). The difficulty presets don't touch ship guns.
- Defaults picked offline (scratchpad gunsim.py, frigate hit box ~900 x 540): at 7000 units a green gunner (0.0) lands ~12%
  of its first 3 volleys and ~24% after, mid (0.5) 31% / 70%, crack 83% / 100%; at 4000 roughly double for the poor ones.
  The old model hit ~100% at both ranges, so rivals are weaker at long range now unless set to high gunnery.
- Verified in game (bridge/gn_test.sh after gs_test.sh): no errors, crews logged gunnery 0.43-0.86, Nell (level 1) 0.14,
  169 turret shots in the raid, both menu tabs on screen. NOT measured in game: actual hit rates on your ship / rivals.

## Turret barrels: the gunner aims them, shells leave along them (2026-11-08, rivals.lua aimTurret + crew.lua)
- Bug: at the helm with a crew gunner your mouse still swung your hull's turret, and the gunner's shells flew at the
  target whatever way the barrel pointed. Rival turrets idled sideways (Yaw_Delayed -90) while firing ahead.
- What moves a barrel (probed with bridge/t_turaim, t_turforce, t_turall): NOT TurretLocalRot (writing it does nothing
  visible). Every frame the turret AnimBP's CameraRotation(worldRot, -80, 80, 10) event turns a world rotation into
  Yaw_Delayed (deg off the hull's nose) and NewPitch, which the bone reads. Your hull's turret gets the pilot's view
  there from the ship itself; rival turrets get GetTheRequiredrotation() (ControllerHere's view). Lua hooks on BP
  functions run AFTER the event (UE4SS: "both callbacks act as post"), so setting its param does nothing, and
  overwriting RotationFromCamera is too late; writing Yaw_Delayed / NewPitch in that hook does move the barrel, on all
  7 turret AnimBPs (LightTurret, Dual25mm, Flak, 75mm, Artillery, LargeTurret, TorpedoLauncher). Barrels showed
  pitch -15..+10 or more (anim clamp) whatever TurretMin/MaxPitch (0..15) says. The 75mm's barrel socket is turned
  90 deg in its own frame, so shot headings come from the commanded yaw/pitch, not the socket rotation.
- rivals.lua: AIMED (AnimBP address -> fireTurrets entry); swingBarrel (the hook) steps yaw/pitch toward
  wantYaw/wantPitch at TURRET_SWING x TurretYawSpeed/PitchSpeed (20/10) and writes them. fireTurrets runs every frame:
  sets want from the gunner's aim (gunAim errors included; TURRET_ARC, TURRET_PITCH), fires a loaded turret only when
  its barrel is within TURRET_ON_AIM deg, along the barrel (+ spread). Rival turrets registered when fitted (retried
  per second until the AnimBP exists), dropped with the ship; AIMED cleared per raid.
- crew.lua: holdTurrets also takes the barrels (R.aimTurrets on), releaseTurrets gives them back (off: the pilot aims
  and fires the first turret again, as solo); no target = R.restTurrets (nose). Tuning: "Turret traverse", "Fires
  within" on the Ship guns tab.
- Verified 17:10 (Starter, Nell gunner): at the helm view +45 -> barrel stayed 0. Provoked fight: 32 gunner shots,
  each within -1.9..+1.7 deg of the barrel's yaw (= spread), barrel at -30 on the target while the view sat at +45;
  175 turret shots in the raid, no errors, 84-90 FPS. NOT verified: barrel handed back on leaving the helm, targets
  below -15 deg (now never fired at), rival turret hits, the gunner seat (gunseat.lua still fires along the camera).

## Rivals scraping stations and docking inside hulls (2026-11-14; shipnav.lua, rivals.lua)
- Seen live (asteroid-field raid): a ScoutFrigate rival flew into a station, dragged along its underside, turned, slid into
  its berth and then showed above it. Probably Widowmaker at the Capital Ship (docked 01:29:04 in that run, no stuck or
  lifted lines in the log).
- Cause 1, the scraping: shipnav's obstacle sweeps never hit anything. `SphereTraceSingleForObjects` with an object-type
  list from Lua returns false every time, even through a BlockAll rock (the enum array doesn't get through; cover.lua had
  found this for line traces). The status line always read "detours 0". `ActorsToIgnore` arrays don't get through either:
  only the world-context actor is skipped (bIgnoreSelf). Checked with dir_eval probes: by channel (Visibility, 0) the same
  sweeps hit rocks, the Rebel Base, the Capital Ship node and its turrets, and other ships.
  Fix (shipnav.lua `blocked`): `SphereTraceSingle` on CFG.TRACE_CHANNEL 0, ship as world context; a hit on an actor in the
  ignore list (target, turrets, gun) counts as clear; a sweep that starts touching something counts as blocked only when
  heading into it, so a ship along a hull can still be steered off.
- Cause 2, no idea of the station: the move goes straight to the berth's approach point. rivals.lua `dockRoute`: each
  station berth keeps its node's bounds (`b.hull`: owner GetActorBounds plus the berth; an AI frigate's live bounds).
  A docking ship flies to the lane's entry (out along the approach lane to where it leaves the bounds + HULL_MARGIN 2000),
  going round the bounds' corners/edges/faces when the way is blocked (straight out the nearest face first when it's
  inside them), and only heads for the approach point once it's on the lane (within LANE_WIDTH 1500 of its line, past
  BERTH_APPROACH / 2). The glide in starts only within DOCK_ARRIVE of the approach point AND DOCK_LANE 900 of the lane's
  line, never beside or under the station. Checked offline (lupa, rivals.lua's own functions): from 12 points around
  each of Rebel Base berths 1 and 3, the Capital Ship and the Mini Mine every ship docked without entering the bounds;
  from under the hull it leaves through the nearest face first.
- Cause 3, sitting in the hull: nodes with no berth transform (Capital Ship, Mini Mine, Merchant, Fortress) dock at the
  volume's middle. The Capital Ship's is 1.3 m off the hull's side, beside a rocket turret: a sphere of 500 there
  penetrates the node by about 290, so a ScoutFrigate (bounds 737 x 737 x 600) sat half inside the hull and stuck out of
  its top. A sweep from the docked Bad Penny's middle started inside the Capital Ship node. `clearOfHull` (survey, volume
  berths only) moves the berth sideways along the hit normal, in steps, till a BERTH_CLEAR 500 sphere fits (at most
  BERTH_CLEAR_MAX 3000; height kept; stops at a ship or a floor or roof). Once it's pushed back the way it came (wedged
  between hull and turret), it moves straight out along the lane. Dry run on the live map: the Capital Ship berth moved
  from -101564,17395 to -102132,18815 (15 m out along its lane), its other dock 724, Mini Mine 0. Game berths (ReturnAreaEntranceMoveToLocation: Rebel Base, Spaceport) are
  kept: they put your ship in docking clamps that any sphere overlaps (Rebel Base berth 1: 684 deep, normal straight up).
  Pushing those out would lift ships above their berths.
- The glide and the hold agree: both use berthPose's `at`. Three moored ships measured 0 from it (one 28, under the
  hold's 30 tolerance), with zero velocity and the actor, capsule and mesh all at one point. No Z offset between them;
  station nodes don't move.
- Another way to see a ship jump up: shipnav lifts a ship stuck 3 times 2500 away (up-weighted) when it's NUDGE_FAR
  25000 from your ship, but a trailer camera can be right there. Now it must be that far from your ship and from the
  camera (`S.watchers`: your ship, PlayerCameraManager location).
- In game (01:48-01:51, hot-swapped into the running director, S kept): two leaving ScoutFrigates were sent back in.
  Bad Penny went to the Capital Ship from far out along its lane, never inside the bounds, and the glide started on
  the lane. Moored at the moved berth: 0-1 off in Z, sitting in open space between the station's turret towers, nose to
  the hull. Brass Monkey came at the Rebel Base from behind, took a waypoint round the station, came onto the lane,
  glided in and sat centred in the docking tunnel (dz 0). The steering line went from "detours 0" to "detours 32"
  in 3 minutes. Stucks went on (mostly Grey Mare and Iron Gull, as before the swap: Red Herring was stuck 41 times
  before): not looked into.
- The game process vanished at about 01:51:10, when the raid timer ran out: the log just stops, there's no crash
  report, and the hot-swapped code and two test crews held back from extracting were live. Cause unknown; watch the
  end of the next raid with this code installed.
- Hot-swap tool (scratch, not in the repo): load the new rivals.lua/shipnav.lua with loadfile in dir_eval,
  debug.upvaluejoin every non-function upvalue to the old module's cell (S, X, Nav, CFG...), add new CFG keys to the
  old table (the tuning menu keeps a reference to it), and copy the new functions into the module table.

## Ship stuck after undocking (2026-11-14)

After undocking from Penal Colony on Space_Beta, the player's ship took thrust (CurrentThrust 1) but didn't move. It wasn't disabled: bDocked was false, the controller was the player, and input wasn't ignored. Its CharacterMovement component had simply stopped ticking. Nothing in the mod turns that off, so it's the game's own docking. Turning the tick back on from the bridge freed the ship at once. rivals.lua's keepShipMoving now does this automatically: if you're flying, undocked, and the tick has been off for 2 s, it turns it back on and logs "your ship's movement had stopped ticking after undocking". This isn't tested on a fresh run yet.

The tuning menu also failed to open ("bad argument #2 to 'format' (number expected, got table)"). FLEE_HULL had become a per-crew range { 0.1, 0.25 }, but the menu row still treated it as a single number. It's now two rows, one for each end of the range.

## Rival crews dying in a heap at one airlock; rivals' edge over station guards (2026-11-14)

Walking into Penal Colony with four crews docked there: the director spawned all of them (8 guard top-ups too) within
ten seconds, each 1-6 m from guards and from each other, and 14 rivals died in about 20 s by one airlock door. Causes:

- A station's spread pool (the walkable points spawns and roaming pick from) starts as a few points by the airlocks and
  grew 4 per update, so on arrival every "far from everyone" pick was in the same few rooms.
- Guard top-ups spawned but not yet armed (S.pendingDefenders) and rival bodies still being built weren't counted as
  "everyone", and crews didn't wait for the top-ups to finish.
- Nothing kept a spawn away from a body that already stood near the best spot.
- Freshly docked crews used the airlock tied to their berth, so successive crews came through the same door.

Fixes (rivals.lua):
- Crews already inside wait until the pool holds SPAWN_POOL_READY (60) points, grown SPAWN_POOL_BURST (16) a update;
  top-ups grow it the same way before picking.
- spreadPoint counts bodies being built and pending top-ups; a crew spawns only SPAWN_CLEAR (20 m) from everyone,
  waiting up to SPAWN_WAIT_MAX (20 s), then takes the best spot and logs
  "[rivals] <crew>: no clear spot in <station> after 20 s, spawning N m from the nearest body".
- Crews don't materialize while top-ups are still arming.
- pickLock: the free airlock used longest ago, not the berth's own.
- STATION_AREA_PER_CREW 15000 -> 25000: big stations count as busy sooner, so crews spread over more of the map.
- The pool grown outward from the airlocks clustered anyway (Asteroid Mine: 112 of its 160 points within 5 m of
  another, the first test's 30 m clearance found 1 of 160), so it's now seeded first from the level's own markers
  (loot spawners, AI start nodes, contract actors) inside the station, spread 208 x 168 m there, and pooled points keep
  SPREAD_GAP (6 m) apart. Look for "[rivals] <station>: spread pool seeded with N points (M candidates)".
- Too many crews in one place: Colony Cruiser (30k m2) is the only station on its map, so 11 crews docked there; walking
  in, all of them spawned inside at once, every one fell back to 10-16 m from someone, and 23 rivals died in about three
  minutes, mostly shooting each other at 2-13 m (guards got about 4). Now at most insideCap crews walk a station at once,
  one per INSIDE_AREA_PER_CREW (10,000 m2, at least INSIDE_MIN 2); the rest wait aboard ("[rivals] <crew> waits aboard:
  <station> already holds N crews") and, as a place frees, come in through the airlock furthest from everyone (their
  berth's chamber if they have one, else the station entry furthest from any body). Waiting crews still undock on time.

Rivals' edge (main.lua CFG, ai.lua perceive's new spotMul): against station guards and soldiers only, never against each
other, you or your crew. A guard aiming at a rival misses EDGE_GUARD_MISS (1.6x) more and spots one EDGE_GUARD_SPOT
(1.8x) slower; a rival aiming at a guard misses EDGE_RIVAL_MISS (0.7x) as much.

Docked ships hidden (rivals.lua showShip, run from glideShips): ships held in a berth showed wedged into the airlock
frame, and breached-in crews' ships (no free berth) idled in a clump at their hold points while Colony Cruiser flew on.
A docked ship and its turrets are now hidden with collision off from the end of the glide in until it glides out,
leaves, or you're aboard it. Trade-off: you can no longer see a docked rival ship to pod-breach it and raid its watch.

Tested (2026-11-14, Moon Base, 3 crews): pool seeded with 36 points (69 candidates); no "no clear spot" fallbacks; the
two late crews came in through different airlocks (Moon_7, Moon_8); docked ships read bHidden. The cap didn't trigger
there (Moon Base allows 10); the "waits aboard" path is untested in game.

Performance: on Colony Cruiser with 27 bots inside the director ran over 5 ms on 416 of 433 frames in 10 s (aim 1.2 s,
update 1.1 s, cover 0.9 s and 64 MB allocated, single FindAllOf calls ~55 ms); the user saw ~20 fps with stutters. With
~20 bots at Moon Base it's 64-80 fps, still over 5 ms on a third of frames. Per-bot aim and cover cost is the next thing
to cut.

Also seen this session: the load crash at RaidGame+0x1a605d0 (UE4SS hook dispatch, see 2026-11-09) again, once, loading
Space_Charlie after a bridge launch; the relaunch was fine.

## Crew gunner never shot stationary turrets (2026-11-16, tested; rivals.lua nodeTurretAlive)
Issue #40. nodeTurretAlive tested `t.bIsDying == 0`, but UE4SS returns bIsDying as a Lua boolean, and `false == 0` is
false. So every RaidSubNodeActor_Turret counted as dead: hostileShips never listed the ones aiming at you, and
pickShip (left-click orders) never offered them. It now treats only `true` or a non-zero number as dying.
- Before (Space_Solo_01, gunner Noor level 1, hull parked 11000 and then 5000 from a flak node that was aiming at the
  hull, CurrentAimingActor = your ship): no "engaging" call, and the flak's health stayed at 150 while the hull went
  575 -> 495.
- After (Space_Charlie): "Noor: engaging the turret" 1 s after parking 5000 away. Four MovingFlak nodes killed the
  hull in about 18 s, and all shots were held by arc: SetControlRotation doesn't turn the hull, and the starter has
  one front turret (GUNNER_ARC 120).
- After, Space_Solo_01, hull set to face the flak 6000 away (hull health topped up each second): flak 150 -> 110 -> 22
  -> -21 (bIsDying true) within about 12 s, then "Noor: engaging the Widowmaker" (a crew attacking you), so a dying
  turret is dropped.
- Test path: hire with bridge/crew_cmd "hire 1" in the lobby, then pc:Possess(Ship_StarterFrigate01_Pawn_C) from the
  bridge; F at the helm from the bridge didn't take. Node turrets' FireDistance is 13500, beyond every hull turret's
  range (6000-9500, TURRET_TYPES), so between those distances they can hit you and you can't hit back.

## Ship speed: a faster Rustbucket and a boost at the helm (#207, 2026-11-19; shipspeed.lua)
- Measured (Space_Alpha, `pc:Possess(Ship_StarterFrigate01_Pawn_C)` from Lua, W held through keybd_event): the top
  speed is `CharacterMovement.MaxFlySpeed` exactly (1000 cm/s, reached in ~4 s). Class defaults (GetCDO): Rustbucket,
  Scout, Frigate 1000 / MaxAcceleration 256; Fast and VIP 1100 / 512; Red Baron strike frigate 1200 / 512; Capital
  1000 / 512; drop pod 800 / 1024. Rival Rustbuckets are Scout pawns, so `Ship_StarterFrigate01_Pawn_C` is only ever
  the player's ship.
- The pod's boost is native on ARaidSpaceship (`ServerBoost`, BoostLength 4, CooldownBoostLength 12, IsBoosting);
  frigates are ARaidFrigate and have none.
- Base: the Rustbucket gets MaxFlySpeed x1.25 and MaxAcceleration x1.5 while you fly it (shipspeed.lua, every director
  update). Measured after: top speed 1250, MaxAcceleration 384.
- Boost (first version): Space at the helm of any frigate (this UE4SS has no Shift key in `Key`, only `ModifierKey.SHIFT`; Space and X
  did nothing at the helm, checked). 4 s at MaxFlySpeed x1.8, then a 12 s cooldown. Superseded on 2026-11-22, see below. Raising MaxFlySpeed alone was
  nearly useless (1250 -> 1440 cm/s over 4 s: the speed builds slowly, not by MaxAcceleration), so the boost also sets
  `CharacterMovement.Velocity` to the new top speed along the direction of travel. Measured: 1250 -> 2204 at once,
  ~2000 at the end of the 4 s, back to 1250 within ~4 s after. A second press during the cooldown does nothing (a
  "recharging" message).
- Testing pitfall: the director's own 0.5 s update puts the speeds back, so hand-written values in a probe are undone.
- Not checked: how it feels with a real pilot (by eye, turning at 2200), docking or breaching right after a boost, the
  `ClientMessage` notices, co-op (a joiner's boost would be undone by the host's movement), crew AI flying.
- 2026-11-24 (#459): the CFG values here are F10 rows now (Rival ships tab: RUSTBUCKET_SPEED/ACCEL, BOOST_SPEED/ACCEL/SECONDS/COOLDOWN, read live by apply()). New Features switch BUSY_START (default 1): rivalcrews.lua uses rivals CFG.BUSY_ARRIVAL {0,15} instead of ARRIVAL_SPREAD, skirmishStep BUSY_SKIRMISH_FIRST {5,15} instead of SKIRMISH_FIRST, and R.busyStep calls R.provoke() (the F9 "Send a rival crew at me" path) once after BUSY_HUNT_AFTER 15 s of flying your ship. luacheck only: NOT tested in game.
- Boost (2026-11-22, the current version, `shipspeed.lua`): the Rustbucket only, on the key bound to Run (Shift), held. Space is
  the game's ship up (the MoveUp axis), so it could not be the boost key. `main.lua` polls `Keys.down(pc, "Run", "LeftShift")`
  through `ShipSpeed.frame` (every raid tick on a space map, at most every 0.04 s, only at the Rustbucket's helm or while a
  boost runs, not while the mouse cursor shows). Press starts it, letting go ends it, 4 s still ends it; the 12 s cooldown
  counts from the end either way. Messages: BOOST, "Boost spent", "Boost off", "Boost recharging: N s". The drop pod's own sounds
  play 2D: `EF_ShipPod_Boosting_OneShot` (start), `EF_ShipPod_Boosting_EngineLoop` (while it lasts, stopped by `Stop()` on the
  component `SpawnSound2D` returns), `EF_ShipPod_BoostEnd_OneShot01` (end), all under `/Game/Sounds/Ships/`. Other frigates are
  left as the game has them. Gate taps count Shift presses at the Rustbucket's helm now (below).
- Result: Chandler flew it on 2026-11-22 and it worked (log: `ship boost: Ship_StarterFrigate01_Pawn_C, up to 4 s while the key is
  held`, no errors from the boost hook). Co-op stays as it was: a joiner's boost would be undone by the host's movement.
- Reference: [docs/internals/SHIP_BOOST.md](../internals/SHIP_BOOST.md).

## Wrecks hold their dead, and sometimes survivors (#251, 2026-11-20; rivals.lua updateWreck, rivalbodies.lua materialize)
- Before: a rival ship shot to 0 hull marked every member dead and the wreck stayed empty when boarded. Hayley on #251:
  downed ships should have dead bodies, plus maybe 1 or 2 survivors, not always.
- Now, when a flying crew's ship goes down: with chance `CFG.WRECK_SURVIVORS.chance` (0.5), 1 to `most` (2) of its living
  members survive, at 25-60 % of their health; the rest are marked `sankWith`. Log: "went down with their ship (alive
  in the wreck: ...)".
- Boarding the wreck (place "rival", S.aboard == c) runs `updateWreck`: the first time, `materialize(c, spots,
  "boarding", nil, true)` builds the survivors and the `sankWith` dead; finishBuilding kills each dead one as soon as
  it's armed (GameplayStatics ApplyDamage 100000, no instigator, so no kill credit or mission count). The game then
  swaps the pawn for its lootable SIGIS_ExampleDeathActor_C (pvepatch pve_bodies), so the pawn itself reads 0,0,0
  afterwards: look for the death actors, not the pawns. Leaving puts the survivors back into the simulation after
  DEMATERIALIZE_AFTER; later visits bring only the living back (`c.wreckDressed`).
- Verified (Space_Alpha, survivors forced to chance 1 through a director probe, the Rusty Mule given an interior and its
  hull set to 0, boarded with rivalcombat's breachInto): "alive in the wreck: Tinker, Mercer", "aboard the wreck of the
  Rusty Mule: 2 dead, 2 alive", Tinker 55 hp and Mercer 29 hp up and hunting; two death actors 4 and 8 m from the
  breach, a body lying on the floor with its gear (7 and 2 loot items on the pawns before the swap). No Lua errors.
- Not verified: looting those corpses by hand, a second visit, a wreck from a real fight (the test zeroed the hull),
  the 50 % roll in normal play.

## A taken ship's turrets for your gunner; the interceptor walls (#70, 2026-11-20; rivalcombat.lua checkStolen, rivals.lua shipTurrets)
- "Your gunner mans 0 turret(s)" after you take a rival's ship: R.shipTurrets reads the hull's SpawnedTurretArray, but a
  rival hull's turrets are the mod's own (rivalships.lua fitTurrets destroys the hull's default turret and keeps the
  design's in c.turrets). checkStolen now hands c.turrets to S.stolenTurrets { ship address, list } (and empties the
  crew's list), and shipTurrets falls back to it for that hull. Verified (Space_Alpha, the Bad Penny, a Galaxy
  Interceptor with 1 turret, breached and piloted by Possess): "you took the Bad Penny", shipTurrets -> 1 (0 before).
  Not verified: a hired gunner actually firing them (no crew on the test save), a hull taken in a later raid (ownHull
  spawns the design's pawn, whose own default turret is in SpawnedTurretArray, not the design's turrets).
- Interceptor walls: a Light Interceptor (borrows FrigateInside_DefaultScout) breached by probe looked complete in four
  directions, and its interior actor has the same 36 StaticMeshComponents / 26 hidden (interaction areas, collision,
  pod hatch area) as a Raider Scout's and a Marauder Scout's. interiors.lua collects only levels present at raid start
  (rival interiors spawn later into the persistent level), so it doesn't hide their pieces. Not reproduced.
- Ship damage and repair, first look (for #70's "disabled but nothing to repair" on a taken wreck): the starter frigate has MainHullHealth 575 and flags bEngineDestroyed / bLifeSupportDestroyed / bTurretDestroyed / bHelmGunDestroyed (the interior mirrors them: EngineDestroyed, LifeSupportDestroyed, ...). Its interior has two RaidUseableFrigatePartComponents: LifeSupport_PIPE01 (Health 1, MaxHealth 0) and the helm gun (100/100). ApplyDamage 700 on the hull: hull 0, the pipe 1 -> 0, LifeSupportDestroyed true on both (engine untouched). So a disabled ship is one with its life support pipe broken. A rival wreck's interior is made later (when your pod comes near), with a fresh pipe at 1: disabled with nothing broken to fix, which fits the report. Repair offline: a Wrench (items.json, a 2x1 tool) in the pocket, holding real F 6 s by the pipe, and SIGISCharacter:ServerInteractComp(pipe) all left the pipe at 0 and the hull at 0. The real repair path (wrench in hand? an ability?) is not found yet. Classes: RaidUseableFrigatePartComponent has only Onrep_HealthChange; RaidSpaceshipInside has OnRep_LifeSupportDestroyed, OnLifeSupportDestroyed, OnRep_ShipHullHealthChange, ShipHullHealthChangeEvent; RaidFrigate GetSystemsHealth.
- Test recipe (director probes): `R.prepBoard("Interceptor")` gives the nearest such flying crew an interior; to force a
  design, destroy a crew's ship and set `c.hullRow = design.row, c.state = "waiting", c.launchAt = 0` (spawnShip reads
  hullRow); board with rivalcombat's `breachInto(c, true)` (an upvalue of Combat.playerBoarding).

## Ship repairs with the blowtorch (#70, 2026-11-20; blowtorch.lua repair, rivalcombat.lua pairInterior)
- The game's repair tool is the Blowtorch (the Wrench is scrap). Like the vault locks, its repair is native
  (RaidWeapon_Tool) and never reaches the ship offline: 8 s of real torch fire on a broken life-support pipe left it at 0.
  FrigateInside_Starter_C.SetupTheRepairParts is an empty stub in this build.
- What the interior listens to: OnLifeSupportDestroyed(JustFixed) and ShipHullHealthChangeEvent(OldAmount, NewAmount)
  (the latter sets ShipCurrentHealth and drives the lights and damage effects; decompiled with kdis.py, ubergraph 16596).
- Fix, blowtorch.lua: while the torch fires (BurstCounter > 0), the part of your ship nearest your aim line within 3 m
  and 80 cm of it (its RaidUseableFrigatePartComponents: the life-support pipe, the helm gun; and the
  ShipEngineRepairInteractArea) is mended: a broken part first (4 s to full; the pipe then clears LifeSupportDestroyed on
  interior and hull and calls OnLifeSupportDestroyed(true)), then the hull rises 25 a second to Curr Max Health, each step
  told through ShipHullHealthChangeEvent. "Your ship" is rivals.lua's playerShip (your own or one you took) or raid.home.
  Logs "your ship's life support is mended", "hull is patched, it can fly again", "hull is back to full". The torch's
  own charge drains while firing, so repairs aren't free.
- A wreck whose interior is made after its hull hit 0 now has its pipe broken at pairing (rivalcombat.lua pairInterior),
  so taking it means repairing it.
- Verified (Space_Alpha, real torch fire with the mouse, on foot by the pipe, god mode on):
  - Own ship: ApplyDamage 700 -> hull 0, pipe 0; torch: pipe 1 in about 4 s, LifeSupportDestroyed false, hull 0 -> 361 in
    ~22 s (ShipCurrentHealth followed), the engine room's fire glow gone. At the helm, W for 4 s: 21 m. Wrecked again:
    1 m (a hull-0 ship doesn't fly).
  - A rival shot to 0 before its interior existed (the Widowmaker): interior made -> pipe 0, LifeSupportDestroyed true;
    boarded, taken ("you took the Widowmaker"), W: 3 m; torch -> mended, hull 345; W: 38 m.
- The wreck's fire effects (20 Nov, later): rivals.lua hullDamageFx already lights one smoke/fire emitter per quarter of hull lost (all of them, plus the engine fire, at 0 or with life support broken) and puts them out as the hull rises. The fire seen on the repaired Widowmaker was its hull still low. The real gap: repair stopped at the interior's Curr Max Health, while the effects count against the hull's own full (S.playerShipMaxHull, the hull at launch). A taken Light Interceptor read interior 575, hull 700: the old cap would have left it short. Repair now goes to the larger of the two (R.playerShipMaxHull). Verified: the taken Rusty Mule (Light Interceptor) torched from 0: at 361/700 one emitter left and the engine fire out; at 700/700 fx level 0, every emitter inactive, a clean hull from the helm view. The first torch ran dry at 361 (250 charge): repairs cost charge.
- Not handled (now): the rival wreck's hull fire effects are fine once full; repairing the engine
  or turret flags (only life support and hull were seen broken); a hull mended by someone other than you.

## Station turret aim (#364, 2026-11-23)
- RaidSubNodeActor_Turret's fire routine (exe 0x18aea60..0x18aec5f, static disasm): direction to CurrentAimingActor
  (+0x268, its current spot, no lead) -> rotator, then pitch, yaw and roll each get rand*2*MissRange - MissRange
  (MissRange +0x294, DEGREES), fire, AmmoLeft (+0x288) -1. Flak_NodeTurret_C: MissRange 3, FireRate 0.75, TotalAmmo 10,
  ReloadTime 8, FireDistance 13500, Health 150. Radar_NodeTurret_C: FireRate 10000, FireDistance 10 (doesn't shoot).
- Measured (Space_Solo_01, starter frigate piloted, hull reset to 5000): MissRange 3 -> ~4800 hull lost in 20 s
  (ship disabled); MissRange 10 -> nothing in 20 s with 2 flak aiming. Later rounds read nothing at either value (the
  turrets had stopped engaging), so this is one clean pair, not a curve. Turrets ignored a hull teleported next to them
  until the player flew it.
- Fix: rivals.lua easeNodeTurrets sets MissRange every 0.5 s: CFG.STATION_TURRET_MISS 7, 14 when the turret aims at a
  pod (bADropPod). Verified after a relaunch: all four Flak_NodeTurret_C read MissRange 7 on Space_Solo_01. Hit rate
  after the change and the pod case not measured.

## Ship turrets: damage and helm aim, 2026-11-21 and 22 (measured in game, offline, install .23)
Two fixes, each its own file: `turretdamage.lua` (damage) and `helmaim.lua` (where a helm shot goes). Both are class agnostic.
The lookup version of all of this, with the turret table, is [docs/internals/SHIP_TURRETS.md](../internals/SHIP_TURRETS.md); this section is the log.

### Damage: the impact half of a shot never landed
Target: a spawned Scout frigate (hull 650), 20 m ahead of the Rustbucket; a turret of each kind fired 5 projectiles one at a time, the
hull reset to 650 before each, the drop read over 3 s. Every shot of every kind lost exactly the explosion part and none of the impact
part (HitDamage), so offline the impact half never lands:
Singular 45 of 65, Dual25mm 50 of 70, 75mm 120 of 170, Triple 90 of 155, Howitzer 125 of 225, Flak 70 of 85, Rocket Artillery 70 of 85,
Dual Rocket 85 of 235, Torpedo 300 of 600 (impact + explosion from the game files). Every turret's projectile is affected, the AI's too.
A first run with a hull of a million read "lost 999350" on every shot: the game clamps a hit back to the hull's own maximum.
- Writing `bDoesExplode = false` on the live projectile changed nothing: still exactly the explosion number, 0.12 s after the shot.
- Code read (impact function at 0x14188fa20 in RaidGame-Win64-Shipping.exe): on an impact it takes the hit actor, passes the
  NetMode == Client gate when standalone, then calls the victim's virtual TakeDamage (vtable +0x590) with an int damage (HitDamage at
  +0x228, or the value at +0x264 when the byte at +0x249 is set). The call is not gated off offline, but the impact damage does not
  show up on MainHullHealth. Why the native impact TakeDamage never lands is still open.
- The fix does not chase that. The explosion half does land, so each projectile class's `ProjectileConfig.ExplosionDamage` is set to
  impact + explosion (class default object, plus the turrets already on the ship, re-checked every 5 s). The AI's turrets are set
  the same way when they are built (`rivalships.lua`), so both sides hit for the asset totals. `turretdamage.lua` `CFG.FULL_DAMAGE = 0`
  turns it off.
- Totals used: Singular 65, Dual25mm 70, 75mm 170, Triple 155, Howitzer 225, Flak 85, Rocket Artillery 85, Dual Rocket 235,
  Torpedo 600, Nuclear 3100.
- Confirmed by hand: a Scout shot at the helm dies from the expected number of hits.
- The game unloads a turret class nothing is using and loads it fresh later, which puts the class default back. The aim test hit this:
  fresh test turrets of Triple, Howitzer, Flak and Dual Rocket did only the old explosion numbers (90, 125, 70, 85) because their
  classes had been reloaded after the first patch; the other kinds did the full numbers (65, 70, 170, 85, 600, hull emptied by the
  nuke). `turretdamage.update` now reads the class defaults of the loaded classes every 5 s and sets any that read wrong. Turrets on
  your ship are checked on their own copy every 5 s as before.
- Nuclear (InGame_Turret_NuclearLauncher, 50 m blast) needs a target 100 m or more away so the blast does not reach your own ship.

### Aim: shots landed below the reticle
At the helm a shot flies a straight line (no drop in the tested range, at least to 900 m) from the barrel. The camera sits above the
barrel, so a line parallel to the view line is 1.49 m under it at every distance: about 11 px low at 222 m on a 2560x1440 screen at
90 degrees, 2 to 3 px at 1 km. The game bends the shot toward whatever its own check finds under the crosshair (about 1 degree up at
90 m); with nothing under it the shot is parallel. So the reticle was right only for one distance, and at the one a player
cares about (a ship in front of them) the shell passed under the point they aimed at.
- Helm click: `RaidFrigate:ServerFireFrigate` fires `SpawnedTurretArray[0]` (Lua `[1]`) when nobody sits in it. Mouse moves the control
  rotation; camera yaw = control yaw, camera pitch = control pitch minus 10; the ship lags toward the control rotation. The barrel
  mesh points about 15 to 17 degrees up and does not follow the view (visual only, not changed).
- Fix (v3): a pre hook on `/Script/RaidGame.RaidCharacterTurrent:ServerFireProjectile(Origin, Direction, SocketIndex)`. When the
  call comes from the helm click (flag set by a hook on `ServerFireFrigate`, 0.05 s window, the controller's pawn is the turret's
  frigate) the **origin is left alone** and the **direction** is replaced: a `LineTraceSingle` (channel 0, 15 m out to 3000 m, own
  ship excluded) along the camera ray finds what is under the crosshair, and the shell is aimed from the barrel at that point (the
  3 km point on the ray when nothing is hit). So the shot passes through the crosshair at the distance of the target and the
  trail still leaves the turret. Moving the origin to the view line (v2) hit dead on but the trails then started at the reticle,
  which was rejected. The gun seat (`gunseat.lua` `shotDir`) asks `helmaim.aimDir` first and keeps its old 600 m convergence as
  the fallback; the gun seat path went through the same aim and was run in game (section below).
- UE4SS notes: `originP:set({X,Y,Z})` and `dirP:set(...)` work in a pre hook. A hook on a game UFunction is safe. Hooks on engine sound
  functions, and probes that sweep every widget or property, crashed the game (the probe that read every Image brush did).

### Aim test (240 shots, 0 errors)
A spawned Scout was put on the camera ray at 75, 200, 500 and 900 m, in open space (1500 m clear), with the view held and the ship
frozen, and every kind was fired along six view directions: level (two headings), up 30 degrees (two) and down 30 degrees (two).
Kinds: the real helm click, then a fresh turret of each of Singular, Dual25mm, 75mm, Triple, Howitzer, Flak, Rocket Artillery, Dual
Rocket, Torpedo and Nuclear (the last two only to 200 m: they are slow). A shot counts as a hit when the Scout's hull drops.
- 216 of 240 hit. Every one of the 24 misses is Flak at 200, 500 and 900 m (all 24 shots) or Dual Rocket at 900 m, and they are the
  same on every direction: the shell was seen and ended D minus about 183 m away for Flak (it self destructs near 183 m) and about 82 m
  short at 900 m for Dual Rocket (it runs out near 820 m). That is the weapons' own range, not the aim; both hit at every shorter range.
- Every other kind, helm click included, hit at every distance and direction.
- Test pitfalls: the game unloads turret classes it is not using, so a spawn throws; the test loads them again and waits. The player's
  mouse moves the camera and slides the target off the ray, so the test holds the control rotation. A probe that wraps
  `Space.podFrame` must release it, or it keeps freezing the ship and locks the mouse. Probe files live in `bridge/dir_eval.lua`.

### Every turret type fired from the helm, checked in game (2026-11-22)
Done with a temporary test probe that is not part of the mod (nothing for it ships: no menu entry, no test code in the repo).
The reticle check at the helm needed all ten turret kinds, and the Rustbucket has exactly one turret (a Singular,
`InGame_Turret_SingleTurret01`). Swapping the hull of the ship you are flying mid raid is not supported (`rivals.lua`
`R.ownHull` only fits a hull under the loading screen, and a failure at the helm can drop you out of the raid), and a bigger ship
needs a relaunch (`?SHIP=<FrigData row>` from loadout.json's equipped `*_Ship` item, `launch.lua` `launchMatch`). So the probe
mounted one test turret of each kind on the Rustbucket and fired each one through the reticle.
- **Mounting**: `SpawnActor` of `/Game/Blueprints/Ships_Extras/Turrets/<class>.<class>_C` (`LoadAsset` first when the game has
  unloaded the class), `K2_AttachToComponent(ship.Mesh, FName("Soc_Turret01"), 2, 2, 2, false)`, scaled 1.25, `MyFrigateOwner =
  ship`, `SetOwner(ship)`: the recipe of `rivalships.lua` `fitTurrets`. Removed afterwards with `K2_DestroyActor`.
- **Firing from the helm**: the helm click natively fires only `SpawnedTurretArray[0]`, and only when its `ControllerHere` is
  null. For the test turret 1 was held with the player's controller (what `crew.lua` `holdTurrets` does for a gunner), and each
  turret was fired with `turret:ServerFireProjectile(barrelSocket, helmaim.aimDir(...), socketIndex)` at its `FireRate`, cycling
  `FiringSockets` on multi barrel turrets, 5 shots each with nothing spent. Nuclear (50 m blast) was aimed 100 m or more away.
- **Result**: 11 turrets (the ship's own plus the ten kinds), 5 shots each from the helm through the reticle; every turret type
  fired and worked (Chandler, 2026-11-22). Together with the 240 shot aim test above, the damage fix, the helm aim and the gun seat
  aim are all checked in game. The gun seat was also run in game on the Rustbucket's turret: manned, 5 rounds, stood up.
- Live loading without a restart: while `bridge/profile_on` exists the director runs `bridge/dir_eval.lua` once in its own Lua
  state and writes `bridge/dir_eval.out`; a probe swaps new code into the live module table. Wait a few seconds after writing a
  file before a device commit reads it, or the old copy is read.
- Reference: [docs/internals/SHIP_TURRETS.md](../internals/SHIP_TURRETS.md).

## Spawn grace for your ship in space (#559, 2026-11-29; NOT tested in game)
- Report: on default settings the player's ship is disabled moments after spawning. Rival crews already waited
  BUSY_HUNT_AFTER (15 s) for the busy-start hunt, but any crew in SHIP_SIGHT could still pick your ship in
  lookForFights, and station flak turrets at MissRange 7 can strip a hull fast (#364 measured ~4800 hull in 20 s at 3).
- rivals.lua CFG.SPAWN_GRACE (30 s, 0 = off): S.graceUntil is set when the raid's state finds your ship
  (homeInside.SpaceshipToPairTo); "[rivals] spawn grace" / "spawn grace over" in the log. While it runs:
  rivalcombat.lua lookForFights doesn't offer your ship as a target, R.busyStep waits, and easeNodeTurrets sets
  MissRange CFG.STATION_TURRET_MISS_GRACE (60 degrees) on a station turret whose CurrentAimingActor is your ship (the
  same property it already writes). Unchanged: a crew you shoot at still turns on you (ambient provoke), F4 provoke.
- The game's own AI frigates were NOT touched: no property or function already used in the code holds them off.
- NOT tested in game: whether 60 degrees really keeps flak off the hull, and whether the grace clock (starts at raid
  setup, not at the helm) is long enough when the player walks to the helm slowly.

## The active ship at launch (#662, 2026-12-11)
- Verified in game (throwaway save, lobby after PLAY): `SIGISPlayerController:BuyShipFromShipShop(FName)` PUTs the ship as
  `2235496-HeavyCruiser_Ship-0-HMS Phobos-0!0!0!0!0` with `equip: false`. The hangar's SET AS ACTIVE SHIP PUTs it again with
  `-1-` and `equip: true`; loadout.json then holds it and launch.lua's pattern picks `HeavyCruiser_Ship`.
  `SIGIS_InventoryWidget_C:ForceRustbucketAsActiveShip()` writes it back with `equip: false` (the Rustbucket has no item).
  So the plain buy-then-activate path works; the reporter's case is not reproduced.
- Not checked: switching straight from one owned ship to another (does the game write the old one `equip: false`?). If that
  write is missed, both ships are equipped and the mod took the first one in the file, the older ship. The stand-in's
  write_loadout now puts only the newest equipped ship (by update_time) in loadout.json and logs `N ships are set active`;
  the others stay in the stash, out of the raid. tools/test_active_ship.py covers it. Verified with the new stand-in: two ships
  set active in the save, loadout.json held only the newer one, and the mod's pattern run in game returned its row.
- launchMatch logs `your ship: <row>` (or the Rustbucket), so a report's last_game.log shows what was launched.
- Crashed the game from Lua (don't repeat): `SIGISPlayerController:GetActiveShipData()` and
  `DataTableFunctionLibrary:GetDataTableRowNames(dt, {})`. `SIGISGameInstanceGraphQL:AwsWs_StartSoloMatchMaking("")` and
  `SIGIS_MenuMain_C:LaunchGameSolo()` didn't start matchmaking from the bridge, so the raid launch itself wasn't run here
  (the `?SHIP=` spawn is verified above, 2026-11-06).
- The splash PLAY button from Lua: `SIGIS_LoginWidget_C` (Transient) `.MM_GenericSmallBtn01_1:BndEvt__Btn_Main_K2Node_ComponentBoundEvent_0_OnButtonClickedEvent__DelegateSignature()`.
  The hangar: `SIGIS_MainOverlay_C:BndEvt__SIGIS_MainOverlay_Btn_TEMP_SubBtn_Hangar_..._17_...()`.

## Boarders without a ship, spawn wait, turret damage (2026-12-25)
- updateCrew returned before Combat.updateParty when the crew's own ship was sunk or gone, so its boarders froze. The party
  now updates first, and boarders are no longer also counted or built as station crew.
- c.spawnWait was never reset: a wait cut short by leaving counted as used up on the next visit, and the crew could spawn
  close by. It restarts after 5 s without a request.
- turretdamage.update set fitted turrets back to their class's total (Nuclear 3100 to 600 where it uses a stand-in class).
  M.fit now remembers the total for each turret.
- Checked outside the game only: a script that fails before the change and passes after it, plus the repo's own tests.

## Your own hull's turrets (#721, 2026-12-31)
- Cause, read from the code: a design whose interior is a stand-in (every Interceptor, every Heavy, the Vulture) gets its
  hull from `R.ownHull`, which spawned the pawn and its mesh and stopped there. The pawn kept its blueprint's default turret
  whatever the design, so a Star Interceptor had no torpedo launcher and a Solar Interceptor no dual rockets.
- Fix: `R.ownHull` leaves a plan (`Ships.planOwn`) and the next `armShips` mounts the design's turrets (`fitOwn`), in the
  same way as a rival's (`mountTurret`, `listTurrets`, shared with `fitTurrets`), but with each kind's real class
  (`TURRET_TYPES.own`: flak, triple, howitzer, dual rockets, nuclear). The barrels stay the game's, for the helm's aim. If
  a class can't be loaded the hull keeps its default turret. `R.shipTurrets` knows the real classes too, so a gunner on a
  Triple or Howitzer no longer aims with the Singular's range and shell speed.
- A second cause, found in game: `launch.lua` called `R.ownHull` once, as the level came in. The Star Interceptor's interior
  wasn't paired with its ship yet (`SpaceshipToPairTo` empty), so the swap was dropped ("couldn't fit your Star
  Interceptor's hull") and you flew the starter Scout. Now it is tried every frame under the loading screen, for at least
  5 s and 240 frames (the load freezes for about 5 s there: a limit in seconds alone ran out after a few frames), and the
  log says what was missing if it gives up.
- Tested in game, 2026-12-31, Space_Alpha: Heavy Destroyer, `turrets: 1 of 1 fitted (Triple)`, its turret fired
  `ProjLargeShell_C`. Star Interceptor, hull `StarInterceptor01_SkelMesh`, "fitted on try 3, 4.5 s after the level was
  in", `1 of 1 fitted (Torpedo)`, fired `ProjTorpedo_C`. Both sat on their socket, and were the first entry of
  `SpawnedTurretArray`, which the helm fires. The shots were `ServerFireProjectile` from a script: a click at the helm, the
  crew's gunner and the turret seat were not tried by hand, nor were the other kinds.
- Still open: a turret refitted in the hangar isn't carried (nobody has found where the ship item keeps it). Rivals still
  mount the stand-in classes. The Heavy shown as a Dreadnought in the hangar is probably the lobby's own copy until the next
  login (internals/KEEPING_A_SHIP.md, item 4).
