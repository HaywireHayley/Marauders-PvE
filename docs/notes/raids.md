# Raids, inventory, loot and progression

Raids offline, loadout and extraction, inventory and stash, key cards, quitting, contracts and missions, raid conditions and timers, traders, end screens, the F9 debug menu.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Raids offline — WORKS (first test)
- `open /Game/Maps/Raids/Spaceport_01?PID=x?PNAME=x?CREW=x?CPT=1?NUM=1?EOS=x?UPN=x?psid=1` from the menu loads the map
  standalone with a player pawn (PlayerPawn_C, MainPlayerController_C). Without PID the engine asserts
  "Couldn't spawn player: PlayerID is null". URL options read by the raid code: PID CREW CPT NUM EOS UPN PNAME psid.
- Default game mode in that case is ShootingRangeGameMode_C (no AI spawned). Real raid modes: ARaidGame_Space,
  ARaidGame_FreeForAll, ARaidGame_TeamDeathMatch (C++); BP subclasses unknown until the pak is listed.
- Maps: /Game/Maps/Raids/{Asteriod_Mine_01, MoonBase_01, Navy_Outpost_01, Penal_Colony_01, Spaceport_01}.
- AI: ARaidBot / ARaidNodeBot pawns (BotPawn_C, BotPawnGuard_C, BotPawnMilitary_C), ARaidGOAPController
  (GOAP_Controller_C, /Game/AI/Actions/*), AISPAWNTYPE {Player, AINormal, AIGuard, AIMilitary}, frigate AI
  (ARaidAIShipController), ARaidDebugAIGymSpawner, node system (/Game/Blueprints/NodeSystem).

- With UE4SS on 4.26 the player really stands at ~(59161, 24577, 300) on Spaceport (camera inside pod/helmet).
- AI spawns: `AIBlueprintHelperLibrary:SpawnAIFromClass(pc, BotPawnMilitary_C, BotBehavior, loc, rot, true, pc)` →
  BotPawnMilitary_C possessed by RaidAIController. It stands still (speed 0) — needs team/target/node setup (phase 3).
  Pass real objects for every UObject param (nil → UE4SS error); FTransform params don't marshal (use FVector/FRotator
  APIs). FString return values come back garbled; numbers/objects are fine.
- Map has 14 AINodeStart_C (AI spawn nodes) + RaidTeamStart_3. URaidCheatManager has SpawnBot/ForceMatchStart/
  ToggleInfiniteAmmo etc. (SpawnBot did nothing in ShootingRange mode).

## Inventory / loot system (SIGIS plugin) — findings
- Items = rows of /SIGISPlugin/ExampleBlueprints/SIGIS_ExampleItemData (row struct
  FInventoryDatASIGISInventoryItemStruct: ItemType, size, stack, ItemBP class, AmmoType, container info...).
  Live item instances = ASIGISInventoryItem actors (UniqueItemGUID, ItemData row name, StackAmount, Condition,
  MotherItemGUID = container, BackEndID). ~326 exist in a Spaceport raid (container loot + bot loot).
- Row names seen: weapons StenSMG, Mat49Rifle, M45CarlSMG, DP28Rifle, MG42Rifle, BrenMk2Rifle, KrasaRifle,
  DaewooK1Rifle, Mac10Rifle, M50ReisingRifle, SterlingRifle_Short, M712Pistol, P08Pistol, 1911Pistol; ammo 9mmAmmo,
  45Ammo, 762Ammo, 556Ammo, 54RAmmo, 32Ammo, 12GaugeAmmo, 40mmAmmo; armour M1Helmet, SecurityHelmet, PilotHelmet,
  M1FlakChest, FullPlateChest, PanzerChest, LeatherJerkinChest; rigs/bags ShermanRig, LightBag, SackBag, MedicBag;
  meds BandageAid, SmallFirstAid, Morphine, Aspirin; plus valuables/crafting scrap.
- Loot tables: /Game/Data/Loot/AILoot/{AIBagTable, AILootTable, AIWeaponTable, CommandoLootTable,
  CommandoWeaponTable, SecurityLootTable, SecurityWeaponTable}.
- The player's USIGISInventoryComponent is on MainPlayerController (object name "Inventory"; look it up with
  FindFirstOf("SIGISInventoryComponent") — pc.Inventory is NOT a property). USIGISEquipmentComponent is on each
  pawn (player + bots). EEquipmentSlot: Head0 Chest1 Legs2 Rig3 Prim4 Sec5 Pistol6 Melee7 Bag8 ...
- `inv:Server_AddItem(FName(row), stack, cond, "Equipment", {Column=0,Row=0}, false, guid, 0, "", maxDur)` creates
  an item actor with that GUID (works). Equipping it crashes IN GAME CODE (null read at +0x260) both via
  inv:Server_EquipItem(guid, 4) and via the pawn equipment component's ServerEquipItemToSlot(guid, 4). Likely the
  same missing object as the inventory-screen crash (UI/backend-side). Crash RVA 0x9f2e80 in the exe.
- **Why equipping / the inventory screen crash**: crash RVA 0x9f2e80 is a getter `mov rax,[rcx+0x260]; ret`
  called on null; its neighbour returns +0x2D8. UDraggableItemWidget has ItemCanvas @0x260 and Item @0x2D8 →
  equipping looks up the item's inventory-screen icon widget, which doesn't exist offline. In a raid the
  inventory UI exists (2 InventoryMenuWidget, 32 InventoryContainerWidget, 35 EquipmentSlotWidget) but every
  container has 0 grid cells and there are 0 DraggableItemWidgets. Container IDs: PocketLeft, PocketRight, Stash,
  LootCon, LootPocketLeft, Lobby, Gift, scrap, Shop, RigSlot1-4. InitializeGrid() builds 0 cells even after writing
  InventoryGridSize → it reads sizes from USIGISInventoryComponent.InventoryContainerSizes (TMap<FString,
  FInventoryGridPair>), which the server fills from the backend loadout at raid start. Offline: empty.
- **Gun given via donor still won't fire for the player**: trigger input arrives (PlayerPawn_C:Shooting_Shaking
  fires), but no ServerFireProjectile / no ammo use; magazine attached (Bren_Default_Magazine_C, MagAmmoAmount 20),
  clip 30, reserve 0, not broken. Suspect the player fire path requires the weapon to be equipped in SIGIS
  (EquipmentIDs / HasPrimaryEquipped) — blocked by the same missing container/UI data.
- UE4SS crashers to avoid: out TArray params (DataTableFunctionLibrary:GetDataTableRowNames), reading fields
  inside nested structs (bot.WeaponToSpawn.RowName) and possibly :GetArrayNum().
- Verified: after the open-fight spell, bots re-seek cover ~4-5 s later (log 10:02:30 → 10:02:35).
- **Known issue: opening the inventory in an offline raid locks the controls and later crashes the game**
  (inventory comes from the online backend; PID=offline1 has none). Needs the local stand-in backend.
- Test immunity: bridge/god.txt present → director keeps the player un-damageable across raids; F9 toggles.
  (Toggling damage back on between tests kept killing the user mid-test — leave it on while testing.)
- Bot classes: BotPawn_C (80 hp), BotPawnGuard_C (200 hp), BotPawnMilitary_C; BT /Game/Blueprints/Pawns/BotBehavior,
  blackboard keys Enemy, NeedAmmo, destination, SelfActor, HasLosToEnemy, LookAtDist, bInCover, CoverEQsResult, IsDeactivated.
- masterNodeBot_C (GOAP) refuses SpawnAIFromClass (returns none) — probably needs a RaidWorldNode; not used yet.
- Without an enemy the bots hold their node (no patrol). Two bots killed the player in ~20 s; death → main menu.
- Keys (director): F7 start offline Spaceport raid, F8 spawn a soldier 15 m ahead. Status line every 10 s in UE4SS.log.
- UE4SS Lua gotchas: pass real objects for UObject params (nil breaks); FTransform params don't marshal; GetActorBounds
  needs all 4 args; a failed property read returns a bare function as the error. Never call AssetRegistry from the
  LoopAsync thread (crashed the game), and don't run Lua work there at all (see the bridge hang below). Hide the PGOS overlay (SetVisibility 1) — RemoveFromParent crashed the next travel.

- Esc and lean with the inventory open (2026-11-16, issues #60/#61; invkeys.lua). There's no "inventory open" flag:
  between open and closed only pc.bShowMouseCursor / bEnableClickEvents / bEnableMouseOverEvents change (property diff
  of controller, pawn and both SIGIS_HUDOverlay_C). It counts as open when the cursor is shown with neither the pause
  menu (SIGIS_Exit_Widget_C IsInViewport and IsVisible; its .Visibility reads 4 even when closed) nor F3/F6/F9 up.
  Esc = MainPlayerController_C InpActEvt_InGameMenu_K2Node_InputActionEvent_3: it opened the pause menu behind the
  inventory. UE4SS runs the "pre" callback of this input event after the event's Blueprint body (a probe at the
  first press, nothing open, already saw the menu up and the cursor on), so the hook reads the previous frame's
  state; the tick then calls CloseTheMenu once the menu is up, and SIGISPlayerController:CloseInventory on the
  frame after (inside the key press it didn't stick). The hook is re-registered when the UFunction's address changes:
  the controller Blueprint is loaded again for each raid map, and a hook placed in the lobby never fired in the raid.
  Lean: RaidCharacter.Lean (0/1/2) is zeroed with RaidCharacter:ZeroLean while the inventory is open.
  Tested with real keys (Space_Solo_02): Tab+Esc -> inventory closed, no menu; Esc -> menu; Esc -> closed; Tab+hold Q
  -> Lean 0; hold Q with nothing open -> Lean 1.

## Offline inventory/equip findings — 2026-10-30 (session 3)
- Tab did nothing because the HUD actor (MatchHUD_C, ASIGISHUD) has InGameOverlay == nil offline. Fix: `hud.InGameOverlay = _G.PVE_HUD`
  (our created SIGIS_HUDOverlay_C). Tab then only blurs + shows the cursor; the menu stays Collapsed until
  `overlay:ShowInventoryMenu(0)` is called (then the Loadout screen shows; slots all empty placeholders).
- DraggableItemWidgets ARE created once the overlay is wired (Server_AddItem with the correct signature:
  `inv:Server_AddItem(FName(row),1,100,"Lobby",{Column=c,Row=r},false,guid,0,"",100)`); they sit at 0,0 size 100x30 in the Lobby canvas.
  Earlier adds (before the HUD was wired) never got widgets.
- Bridge usage: `send.sh 'lua <code>'` — verb and code in ONE argument; code must `return` a value (bridge tostring()s it).
- Equip chain runs: Server_EquipItem -> equipment comp ServerEquipItemToSlot -> Client_EquipItemToSlot (all on PlayerPawn_C),
  but pawn:EquipActorItem is never reached and CurrentWeapon stays the donor MG42 (no crash now).
- Donor MG42 has UUIDSIGIS=99841675, RepSlotIn=4, clip 30, reserve 0/-1, lastFireTime 0 (never fired). Registering an item with that
  GUID (MG42Rifle) and equipping it changed nothing.
- Firing: real LMB clicks run PlayerPawn_C:Shooting_Shaking (58 hits) but NEVER ARaidWeapon:ServerStartFire/ServerFireProjectile; a manual
  w:ServerStartFire() also does nothing visible. Mouse input is bound natively (no UFunction to hook); the gate is native code.
  Cursor is off and no menu open during these tests, so it is not an input-mode problem.

## Raid loadout from the stash (WORKING, 2026-10-30)
- Live flow: the raid server calls SIGISPlayerController::Client_GetEquippedItems; the client reads its equip=true
  inventory from Nakama and answers Server_AwsN_EquippedItemsReturned(FString) (thunk 0xa778f0, _Validate vtable
  +0xf18, _Implementation +0xf20 = 0x9d4470 -> 0x9b2a20). Offline Client_GetEquippedItems does nothing (no request).
- The string is a JSON array of storage objects: `[{"value":{"equip":true,"value":"<id>-<Row>-<Stack>-<Cond>-..."}}]`
  (value is read as an object, then its "value" string; items containing "_Ship" are skipped; an empty string takes
  another path). The game registers each item under its stash id, spawns the weapon actor (row ItemBP), loads the
  gun's stack as its magazine and equips it on a fresh pawn.
- The stand-in writes backend/loadout.json in that shape (startup + every save). The director feeds it to that
  function once the SIGIS HUD overlay exists, while bridge/offline_backend exists; the donor gun is only a fallback.
- Verified: Mat49 (stash id 56548551, 36 rounds) equipped, fires, drains its own item (36 -> 26); 32 ammo in the
  left pocket; helmet + vest registered. Not verified: helmet/vest visible on the character.
- Your armour works (2026-11-16, bridge/t_parm.lua = your hp drop per bot shot at 5000 hp; M1FlakChest cond 40 in the
  loadout, Space_Solo_01 Fortress and Space_Delta Navy Outpost): 1911 (28) hit you for 21, Bren (36) for 29, both
  less 7 = the vest's value; a few hits did half of that (legs, armour first). Body hits wear the vest ~2 condition
  each (40 -> 0 in ~20-23 hits, read off its SIGISInventoryItem.Condition), then hits do the full 28 / 36. The
  game's own wear, nothing in the mod. No head hits landed, so the helmet is untested in game.
- Don't pass nil for a UObject parameter (pc:GetItemArmourValue(nil) crashed the game).
- Gear back from raids that end without extraction or death (2026-11-16, issue #49, Hayley's option 2): the stand-in
  keeps what a raid took out of the stash as state.raid_out {items, ended}. ship_lost.txt (death, or out on foot /
  by pod) and ship_gate.txt = 1 (into a space gate) mark it ended; = 0 (back out of the gate) unmarks it. If it isn't
  ended, return_unfinished_raid() puts the items back (same keys, still equipped) when the stand-in starts, at the
  next login (/v2/account/authenticate), or when the next raid starts: QUIT GAME, Alt+F4, a crash or leaving through
  the menu. Loot picked up in that raid is lost. The raid QUIT GAME warning says so now.
  Tested: equipped Stahlhelm + 1911 by drag -> raid start "took ['99255929', '68933336']" -> QuitGame mid-raid -> next
  login "raid ended without an extraction or death (login): [...] back in the stash", both still equipped on the
  Loadout screen. Death (ApplyDamage on your pawn) -> "ship lost", raid_out ended -> next login returned nothing.
  Editing equip flags into state.json by hand didn't reach the raid: the game's first lobby load re-saves the stash.

## End of raid: extraction and death (WORKING, 2026-10-30)
- Extraction: the raid server calls SIGISInventoryComponent::Client_GetOutWithLoot (thunk 0xa62f20, impl vtable
  +0x708 = 0x980950): on the local client it copies every carried item except KeyCard/GuildBadge rows into
  SIGISGameInstanceNakama.ExtractedLoot (+0x1110), which survives travel. The lobby, after Play on the splash
  screen (the main menu alone writes nothing), PUTs those to Nakama inventory and empties the array.
- The live server must also take the equipped items out of the stash at raid start (otherwise extraction
  duplicates them; seen once, cleaned up). Offline: the director writes the ids it loaded to backend/checkout.txt and
  the stand-in removes them (watch_checkout). Death then loses them, as live.
- The director hooks Client_GetOutWithLoot and opens the main menu EXTRACT_SECONDS (3) later; F5 extracts on the
  spot. Not checked yet: whether the maps' own extraction points call it offline.
- Death: the game goes back to the menu by itself and writes stats (statChangeArray, playerstats xp), nothing to
  the inventory. After every raid it also POSTs /v2/leaderboard/<TotalCash|TotalPres|TotalSP|TotalXP|TotalStash>
  {"score"}; the stand-in stores them in state.json "leaderboards".
- Lua tables passed as TArray<FString> parameters crash (pc:Client_RemoveEquippedItems({...}): game read
  0xffffffffffffffff). Don't pass arrays from Lua.
- Verified 2026-10-30: raid start checked 4 items out; extract -> menu after 3 s -> Play -> 4 items back (Mat49 with
  its remaining 25 rounds); death -> menu, gear gone, stats written. The stash was restored from a backup
  (backend/state.before-death-test.json) after the death test.

- 2026-11-25 (#390): raid summary in the lobby after a raid (raidsummary.lua, feature RAID_SUMMARY): outcome (extracted:
  `raid.extractedAt` was set; died: on-foot pawn Health <= 0), map, time, kills by kind from InMatchStats K_* (read every
  2 s), crew that came (hire.raidCrew at raid start) and died (hire.died), and missions.version() as "contract/chapter
  events". The tally is plain Lua module state carried over the travel (the director's Lua state survives it, as
  hire.lua's D.raid does) and closed on the first lobby frame; panel = deathscreen.lua's layout, 12 s or Esc, plus a
  "raid summary:" log line. Not counted: loot out vs in, ship deaths in space. NOT tested in game.
- 2026-11-25 (#390): raid summary loot line. raidsummary.lua snapshots the player's inventory (pc's SIGISInventoryComponent, StashedItems: ItemData row, StackAmount, UniqueItemGUID; property reads, capped at 300 items) once 5 s into the raid and once when extracted (raid.extractedAt, before travel) or dead. Shows "Brought out: N items worth ~$X (+M new: top 3 rows)" or "Lost: N items worth ~$X"; price from itemdata.lua (times stack for stackables). "New" = GUID not in the first snapshot, so gear bought mid-raid or re-GUIDed items would count as new. Whether UE4SS ForEach stops on `return true` and whether GUIDs survive moves between containers: not verified. NOT tested in game.

## Container loot (WORKING, 2026-10-31)
- Spaceport has ~206 loot actors (ASIGISBaseActor subclasses: SIGIS_Container_*, LootableCon_*, InteractionType 2),
  filled client-side at load (~300 ASIGISInventoryItem in ItemsInContainer). F -> Interact -> Server_StartLooting
  (impl 0x99eff0; returns early if CurrentActorLooting == this actor) -> Client_OpenInventory + Client_BatchAddLootItems.
- Bug: the client loot handlers (Client_AddLootItem 0x97e560, _Struct 0x97e360, _ItemsStruct 0x97e730,
  Client_BatchAddLootItems 0x97f2e0) skip creating the client's item copy when GetNetMode()==Standalone (0x316ebe0),
  so LootsItems stayed empty and the grid showed nothing. pvepatch.dll now NOPs those 4 jne (7/7 patches).
- Moving loot: Server_MoveItem(guid, "PocketLeft", {Column,Row}, ESlotType Normal 0, from Loot 3, 0) works.
- Clicks blocked (fixed): the game now builds its own SIGIS HUD overlay ("In Game Overlay Match") with the local
  backend, after the director already made one; ours sat on top and swallowed every click (loot grid, Esc menu).
  Director collapses its own overlay once the HUD's InGameOverlay is a different one.
- Testing tip: never SetInputMode_GameOnly / UIOnly from the bridge while the user plays (mouse stays captured,
  no clicks or no game input). Original native thunks: scratchpad nft.py (UClass +0x220 table by FName index).
- Floor loot (WORKING, user-confirmed 2026-11-01): main.lua spawnFloorLoot triggers every ASIGISLootSingleSpawner
  once the raid is ready (raid maps: spawns a SIGISResourceManager with gi.DefaultDropItem; space maps have their own
  ResourceManagerBP). TriggerSpawn (0x9b2380) takes a free pooled pickup (+0x488 in-use flag), moves it onto the
  spawner, rolls the loot table and sets the item. Space_Solo_01: 105 of 141 spawners place an item (the rest roll
  "null"). Pickups stay bIsActive=false offline; that doesn't matter: F picks them up into the inventory and the
  pickup goes back to the pool (it jumps ~64k units away, which looks like a bug in probes but isn't).
- Loot density settings (2026-11-21, #325, first pass, NOT tested in game; luacheck only). F3 tuning "Loot" tab:
  `CFG.FLOOR_LOOT` (main.lua) and `Rivals.CFG.BODY_LOOT` (rivals.lua), 0-3, default 1 = the old code path exactly (no
  extra random draws). Floor: below 1 each spawner is skipped with chance 1-x; above 1 a spawner whose TriggerSpawn
  left no ActiveActorHere gets `HasCompletedASpawn = false` and TriggerSpawn again (floor(x-1) times + fraction). Unverified:
  that resetting HasCompletedASpawn lets TriggerSpawn re-roll, and that the pickup pool has enough free actors; the
  floor-loot log line now prints both multipliers plus skipped/reroll counts to check this. Body: scales the meds and
  CARRY_BAG pick counts in rivalbodies.lua rollCarried (and below 1, the chance a bagless body's pocket item exists);
  gun ammo is untouched. Container loot has no setting: the game fills containers itself at map load (above).
  Probe: bridge/t_floor.lua.

## Progression / missions — survey (2026-10-31)
- All on ASIGISPlayerController (client-side system): StartMission, IncrementMission, IncrementChapterMission,
  Client_CheckMissionEvent(FName, EContractType), GetAllMissionsForChapters("A") (54 rows), GetAllMissionsForRaid,
  GetMissionProgression, CollectMissionReward/CollectChapterMission, ApplyRewardsFromRaidMissions,
  ProcessedEndRaidMissionAndClear, AddXP, AddXpToFaction. Returned struct arrays come back as Lua tables of
  LocalUnrealParam: use `e:get()` (bridge/t_miss2.lua, output bridge/missions.txt).
- EContractType: Attack 0, Deliver 1, Kill 2, Destroy 3, Raid 4, Inspect 5, Guard 6 (hold an area), Test 7
  (kills with a weapon), None 8.
- Chapter A = the campaign, 53 steps (A0 Deliver 3 JunkScrap ... A52 Become Infamous): delivers (menu side), Kill
  (item "Human" = Marauders, "Raider Boss", none = any), Destroy (space mines, flak/radar/rocket turrets), Inspect
  (forklift, hidden stash), Guard (hold room/vault/medical/dock pod area/space gate/capital engine room for N s),
  weapon-kill counts. Rewards PlayerXPReward/CashReward; A17 gives FrigateFast_Ship. Storage: playerstats
  chapterprogressions "A-0-0", contracts "M2!M12!M5!M15!M11!M28-00-00" + contractstarttime (rolled by the client
  itself), xp, points — the client writes all of these.
- Offline in a raid: a player kill DOES call Client_CheckMissionEvent("AIRaider", 2). Contract actors exist on the
  maps (Spaceport: 12 Contract_Int_* inspect actors incl. RepoMan/HiddenStash, 7 Contract_Hold_* with a GuardArea
  box), but standing in a GuardArea (IsOverlappingActor true) fires nothing (audit #12: overlap code skipped as
  Authority). Calling Client_CheckMissionEvent by hand with row names / item names / actor class changed no
  progress, GetChapterMissionAmount stays 0 and pc:GetXP() is 0 in the raid: the raid-side controller seems to have
  NO mission state (live, the raid server must have handed it over at raid start). GetAllMissionsForRaid returned
  Spaceport_C2 / Merchant_A21 / Fortress_K28, which don't match the saved contract list.
- Next: disassemble Client_CheckMissionEvent / IncrementMission / StartMission and find where the active missions
  and chapter progress live (game instance? loaded from the masterstartfunction payload in the menu) and how the
  menu applies raid results (ProcessedEndRaidMissionAndClear / ApplyRewardsFromRaidMissions). Then: feed the state
  into the raid, emulate Guard/Inspect overlaps in the director, and check Destroy (RaidSubNodeActor:
  CheckMissionActor hook registered, not yet triggered).
- Spaceport_01 opened directly (`raid`) has no streaming sublevels; 12477 static meshes, only collision blockers
  hidden (MantleBarrier01 etc.). The user saw large void / unfinished (orange grid whitebox) areas; same package as
  the station streamed into the space maps. Unresolved whether live looked different there.

## Missions offline — WORKING (2026-10-31, mods/PvEDirector/Scripts/missions.lua)
- Where the state lives (game instance, survives travel): +0x1190 TArray<FMissionProgress {FName, int}> = this raid's
  active contracts and progress; +0x1160 chapter {FString "A", int stage +0x10, int progress +0x14}. Contract rows:
  gi.ContractTable (+0x23E0, 134 rows), chapter rows gi.ChapterMissionsTable (+0x2400). Row layout (FContract /
  FChapterMission): type +0x58, need +0x5C, item +0x60, ContractRequiredActorTags TArray<FName> +0x68. Dumps:
  bridge/contracts_table.txt, bridge/missions.txt (chapter A). Live readers in the session scratchpad: dtrows.py,
  prog.py, fname.py (name pool RVA 0x58ceb40, 4.26 FNameEntry header len = hdr >> 6).
- The SPACE MAP assigns 3 contracts per run, for stations present (e.g. Spaceport_C2, Merchant_A15, Spaceport_K12).
  Opening a raid map directly (bridge `raid`) gives none: test missions through Space_Solo_01.
- Client_CheckMissionEvent(tag, type) impl 0x9b68d0 (vtable +0xe20); chapter half 0x9b5bb0 runs first. Per active
  row: type must equal the event type and the tag must be in the row's actor tags. Kill/Destroy/Raid -> IncrementMission
  (0x9ca2c0) / IncrementChapterMission (0x9ca1a0). Test (weapon kills) also checks the equipped weapon (vcall +0x1040).
  Guard: 1 s repeating timer (chapter 0x9da150) that counts while bInChapterVolume (+0x980) / bInMissionVolume (+0x964).
  Inspect: sets CurrentTimedMission (+0x968) and a timer (contract 0x9da340) that counts while the "Use" key (F) is
  held, pawn.LastInteractionActor (+0x508) is set and within 400; the first tick without Use stops it.
- 2026-11-24 (#440): F9 "Skip Zero to Hero step" (missions.skipChapterStep) reads the current chapter row (type, need,
  tags) and sends Client_CheckMissionEvent(tags[1], type) need - progress times (Guard: sets bInChapterVolume and sends
  once, the game's 1 s timer counts it up; Inspect and tagless steps are refused). Never writes +0x1160. NOT tested in
  game: unverified whether the chapter half counts these outside a raid (lobby) or whether the step advances at once.
- Offline gaps and fixes:
  * Contract actors' server half (overlap -> flags + event) is skipped: missions.lua does it. Hold areas: entering the
    GuardArea (IsOverlappingActor) sets both volume flags and sends the actor's Tags[1] (e.g. C2_WeaponIntel; NOT the
    class name) with type 6; leaving clears them. Read actor Tags with a.Tags:ForEach(e:get():ToString()).
  * Inspect objects are never offered by InteractionDetection (ShouldShowContractInteraction): right after each
    director InteractionDetection, missions.interact makes the inspect object within 350 that you look at (35 deg to
    start, 60 to keep, 1.5 s grace) your LastInteractionActor, and sends the type-5 event when Use is down and no
    inspect runs. No "F" prompt is shown for them yet.
  * Raid result: RaidPlayerController's ClientReturnToMainMenuWithTextReason override (0x1826900, vtable +0xa00) maps
    the reason text "ESCAPED"/"DEATH"/"DISCONNECT"/"TERMDISCONNECT" to gi.LastMatchResult (setter 0x8fb7c0) and runs
    the end-of-raid bookkeeping. The director's extraction used `open MainMenu` (result stayed LoggedIn=2, no
    rewards); it now calls pc:ClientReturnToMainMenuWithTextReason(FText("ESCAPED")).
  * Rival deaths send Client_CheckMissionEvent("Human", Kill) (rivals.lua bodiesAlive) for "Kill N Marauders".
- Verified (offline, Space_Solo_01): hold Fortress_A26 0->30 in 30 s; Spaceport_C2 30/30; inspect Spaceport_K12 5/5 via
  the module with F held; extraction -> chapterprogressions + xp written, Escapes/Matches stats, contracts cleared.
  Cash + faction XP for finished contracts were written once (19:25:57: cash +4500 = Spaceport_K10, factions
  0-0-25-0-0), about a minute after reaching the menu, together with the leaderboard posts: most likely when Play
  was pressed on the splash screen (same step that returns extracted loot). Not yet re-confirmed.
- Not verified: Destroy contracts (space mines / turrets; RaidSubNodeActor:CheckMissionActor), chapter steps in a raid
  (A0 is a menu Deliver; you need 3 JunkScrap), double counting of rival kills (native may also send AIRaider), the
  Use key if rebound (CFG.USE_KEY = "F"), death path (game returns to the menu by itself).
- Crash: reading a TArray<FName> inside a returned struct (FRaidMissionUI.ContractRequiredActorTags) from Lua crashed
  the game. Read row data from memory instead.
- Crash (2026-11-16, pod to the Mini Mine, contract Just Deserts): the contract actors were kept as UObjects from the
  once-a-raid scan; one was freed later, and the first IsValid on it (on arriving within 4000) read freed memory
  (AV in UObjectBase::GetInternalIndex under a Lua call, 2 pcalls deep). Same signature crash on 2026-11-15 21:28.
  Now each entry keeps its object path and missions.lua looks it up with StaticFindObject on every use. Not yet
  re-tested at the Mini Mine.

- 2026-11-24 (#333, NOT tested in game): Destroy events (type 3). missions.lua reads the active Destroy rows' tags
  (GetAllMissionsForRaid + the chapter step, ContractType == 3, as minimap.lua reads them), and on the native
  RaidSubNodeActor_Turret:NetOnDeathEvent or Actor:K2_DestroyActor (NodeMine only with its mesh hidden, as spacefx.lua)
  of an actor whose Tags hold one, sends Client_CheckMissionEvent(tag, 3) once per actor (full name in S.fired; no
  native-event detection). Assumptions: mines/turrets carry the contract tag in Tags (unverified), candidates are
  RaidSubNodeActor + MineStaticActor_C. Double-count risk if the native CheckMissionActor path also fires: look for
  "[missions] destroyed" in the log and compare the contract progress. Also: a "Hold F to inspect" line (defuse.lua's
  DebugInfo_Widget prompt) while an inspect object is targeted; Destroy targets join missions.actors() so the minimap
  marks them (M.version() makes it rebuild its task markers; ones in a Space_* level get no place, so no marker).

## Key card swap (#536, 2026-11-26; tested in game)
- guardKeyCard put your card back the moment the KeyCard slot was empty, so taking it out to slot another crew's card
  was undone at once (spacedork_, build 39: "put it back" 8 times in 4 minutes). Now yours stays out while you carry
  any other KEYCARD (bags, pockets, or the slot), and otherwise comes back only after CARD.SWAP (10 s) with the slot
  still empty. Any number of looted cards is fine while yours is in the slot (it always was).
- Tested on Space_Delta through the bridge (Server_RemoveItem / Server_AddItem on the player's SIGISInventoryComponent):
  your card out, nothing else -> back after 11 s; a second card in PocketLeft, your card out -> left out (36 s watched),
  log "yours is out and you carry another crew's: left as it is".
- Trade-off: if your own card vanished by itself while you carried a looted one, it isn't put back.

## Debug menu (F9) and spawn counts in the AI menu (2026-11-07, later)
- debugmenu.lua: the old test keys are buttons now, F9 opens/closes (F3 AI menu; opening one closes the other). Removed keys: F4 crew attacks, F5 extract, F6 give gun, F7 test raid, F8 spawn soldier, F9 god mode. Kept: F2 body, F3, N/M/B. Buttons: god mode (label shows state; bridge/god.txt as before), extract now, open the space gates (UA_SpaceGateTrigger01_C:TriggerSpaceEvacReady), nearest crew attacks, spawn a soldier, give a soldier's gun, test raid on CFG.MAP. Each has when() and is greyed where it can't run. bridge/debug_cmd: an action id runs it, empty toggles the menu.
- tuning.lua Spawns tab (simplified at the user's request): rival crews (rivals.lua CFG.CREWS, 0 = one per free player slot, 11 on solo maps), crew size min/max (CFG.CREW_SIZE is now one range for every map: offline matchmaking always sends an empty configuration, so only Space_Solo maps are ever loaded; crew maps Space_Alpha..Delta and raider maps Space_Raider_01/02 never), stations per crew min/max, guards per station (MIN_DEFENDERS; a station with no guards of its own also gets this many soldiers, rivals passes the count to spawnGarrison, so main.lua GARRISON is only a fallback and has no slider). BOTS (land raids, debug test raid only) has no slider either. Ranges drawn with rivals.lua between(), which copes with min > max.
- Verified by bridge: both menus render (screens), god on/off, soldier spawned, gates, extract; CREWS 4 -> next raid "4 rival crews". Real clicks and keys not tested (the window never had focus).
- Crash once (12:03), ~10 s into a Space_Solo raid with no menu open, while rival hulls loaded: access violation through a UE4SS hook (UE4SS +0x555002 -> game +0x1c3574e -> junk). The next run passed that point. Cause unknown; watch for it.
- Unstuck and No collision (2026-11-19, #198; unstuck.lua, two F9 buttons, on foot in a land raid or in space).
  Unstuck: back at the newest spot you walked through on solid ground (MovementMode 1) at least 6 s ago and > 1 m
  away; a spot is kept each time you've walked 1.5 m (so standing wedged doesn't push the good ones out), 10 kept.
  No such spot: the nearest navmesh (K2_ProjectPointToNavigation, 4x4x5 m), unless that's where you stand. 30 s
  cooldown. Spots before navmesh because under the map the nearest navmesh can be a lower floor: Spaceport_01 has
  walkable floor with navmesh at Z -1441, 17 m below the play area (the first version put me there). A navmesh point
  sat 108 cm above the feet there, so "where you stand" is 1 m across and 2 m up or down.
  No collision: SetActorEnableCollision(false) + MOVE_Flying, MaxFlySpeed 1200, BrakingDecelerationFlying 4000 (the
  game's is 0: you drifted on after letting go). The game's input only moves you level, so each frame the camera
  pitch adds Velocity.Z = flat speed x tan(pitch). Off: collision on, MOVE_Falling, old values back. Kept by pawn
  address (two Lua wrappers of one pawn are not ==, which cleared it the next frame in the first version).
  Tested in game (Spaceport_01, real F9 clicks): sunk 3 m under the floor, fell to Z -1459, Unstuck -> "Back where
  you stood, 18 m" onto the floor I'd walked on; no collision on, flew level ~12 m/s, climbed at pitch 25, stopped
  within 0.2 m on letting go (braking set by bridge, same value), off -> fell and landed on a roof (walking).
  Not tested: space interiors and stations (navmesh can be missing there; the spots still work), a real stuck spot in
  level geometry, co-op (a joiner's body would need the host to move it), mantling (the issue's part 3, separate).

## Typed stash size, ambient ship fights (2026-11-07, evening)
- Stash: the old "Double stash size" switch only wrote meta.double_stash; activate() wrote config/stash_rows.txt (30) and the mod resized the Stash container in the menu; switching off was refused with items in rows 16-30. Now the new-save dialog takes a row count (saves.STASH_MIN 10 .. STASH_MAX 100, width stays the game's 10), stored as meta.stash_rows and fixed for the save's life (no switch; set_double_stash removed). saves.stash_rows(meta) reads old saves (double_stash -> 30, else 15). The details panel shows "Stash N items, 10 x R". Verified: dialog and panel captured (test_launcher.py); a 100-row save logged "stash grid: 100 rows" in the lobby. The 100-row grid wasn't looked at on screen.
- Ambient fights (rivals.lua SKIRMISH_*): while you fly your ship, every SKIRMISH_EVERY 70-150 s (first after 20-45 s, max 6 per raid, one at a time) two extra crews (newCrew, ambient, diehard, no boarding) spawn SKIRMISH_AHEAD 140-260 m ahead (any way if you're still), clear of stations, berths and ships, and engage each other. Hull x SKIRMISH_HULL 1.5 (guns only take ~6-7 hull/s each: x3 ran past 5 minutes; x1 with boarding ended in ~20 s). The winner extracts ("won their fight"). They ignore you unless provoked: hit while you fired in the last PROVOKE_SECONDS 4 (OnClientFiredTurret, RaidWeapon ServerStartFire/BurstStartFireEvent on your ship's gun), within 1.5 x GUN_RANGE, and nearest your aim line within PROVOKE_CONE 20 deg (with only a cone both dogfighters turned on you). Spawns tab: per raid and seconds apart.
- Verified: fights spawned 166-254 m away; one ran to "went down" + "won their fight" without touching you; faked fire (bridge/rivals_fired) + 80 hull off one ship with your view on it: only that one "engages your ship (provoked)". NOT verified: the real firing hooks (needs real input), the final x1.5 duration, how a fight looks on screen (the follow camera never framed one). bridge/rivals_skirmish starts one now; t_hitnear.lua, t_faceskirm.lua, t_shipsnear.lua (hull).
- One launch crashed in UE4SS's startup scan (0xe06d7363), before any mod ran; the retry was fine.
- Launcher freeze (user: New save did nothing, then nothing could be clicked or closed): the borderless Dialog (overrideredirect + transient) opened UNDER the main window (wm stackorder: dialog, then "."), and its grab_set blocked every click while it was out of sight. Dialog.show now sets -topmost, lifts, then positions (positioning before -topmost put it at 0,0), and Escape always closes it. Applies to every launcher dialog (new save, rename, confirmations). Verified with a real screen capture (PIL ImageGrab): dialog on top, centred; Escape releases the grab; 5 rows refused with the message; 42 rows creates the save. test_launcher.py's PrintWindow capture can't catch this kind of bug: it draws hidden windows too. The two stuck launcher processes were killed.

## Gear follows your level (2026-11-13; rolls checked offline with lupa, in game 2026-11-15)
- `gearscale.lua`: rivals (`newMember`), station top-up guards and crew kits (`hire.lua` `H.tier`) roll a gear grade
  0..1 = position in each price-sorted gear.lua list. Centre = 0.15 at player level 1 -> 0.80 at `LEVEL_MAX`; 70% of rolls
  land below it (up to 0.35 under), the rest above (squared, up to 0.25), 6% anywhere. Helmet/chest/bag chances rise
  with the grade. Offline at lvl 1 / 20 / 40: budget-mid-geared 93/5/2, 45/51/5, 2/43/55 %; avg gun $1.9k / $4.5k / $8.5k.
- Player level: only the menu controller knows it; main.lua reads `pc:GetPlayersLevel()` every 5 s in the menu and
  writes `config/player_level.txt` ("level max"); raids read that. Cap = last level `GetXPForLevel` still rises at,
  else 40. Default level 1 until the menu has been seen.
- Crew: + `KIT_BIAS` (0.05) per crew level; a promotion never lowers the grade (`r.kitG`). Pool recruits from before
  this get re-kitted once at load; hired crew keep their kit until promoted.
- Off switch: `Rivals.CFG.SCALE_GEAR = false` = old fixed TIERS odds. Raid-map soldiers/guards keep the game's own gear.
- Station top-up guards do NOT follow your level: `adopt` records each placed guard's kit rows (`wornRows`: Weapon/Pistol/
  Helmet/Armour/BackPackToSpawn) and its head + gear meshes before female.lua dresses it. A top-up copies one template
  guard's helmet/chest/bag/pistol rows and meshes (set again in `finishTopUp` once the kit has arrived) and takes a gun
  some guard of that station carries. Unreadable rows -> the old mid-tier roll.
- Level off by one, and level 0 dropped (2026-11-15, tested in game): the game counts from 0 (a new player's lobby
  shows "LVL 0"; GetXPForLevel(0) = 0, (1) = 525, (20) = 29070), so GetPlayersLevel() returned 0 for a new save and
  setLevel ignored it: a new save kept the previous save's level (and its geared enemies), and the dev tree kept the
  tracked config/player_level.txt "8 40". main.lua now passes GetPlayersLevel() + 1; player_level.txt is per-player
  (gitignored, no longer tracked). The XP table keeps rising past 200, so the cap stays LEVEL_MAX 40 (mod levels).
- Checked in game, rolls sampled inside the director (bridge/dir_eval.lua, 4000 GearScale.roll()):
  game LVL 0 -> "player level 1 of 40", centre 0.15: budget 92% / mid 5% / geared 2%, helmet 41%, chest 32%;
  game LVL 20 (XP 29080) -> level 21, centre 0.48: 41 / 52 / 6 %, helmet 59%, chest 54%. Live raid at level 21
  (GearScale.roll wrapped for 3.5 min): 5 new rivals rolled 0.48 0.19 0.35 0.66 0.61 (4 mid, 1 budget).
- F3 "Gear" tab (2026-11-15, after a tester asked for it to be switchable): "Gear follows your level" (Rivals.CFG.SCALE_GEAR,
  now 1/0 instead of true/false: a slider writes numbers, and 0 is true in Lua, so rivals.lua and main.lua's
  rivals_scale test `~= false and ~= 0`), "Typical gear at level 1 / at the top level" (gearscale CFG.TARGET[1]/[2]),
  "Share of people below the typical gear" (DOWN_SHARE) and "Chance of any gear at all" (OUTLIER). Read when a kit is
  rolled, so changes show from the next crews/recruits. Checked in game: the tab draws (169 settings), `set
  Gear:SCALE_GEAR 0` through bridge/menu_toggle -> the director reads 0 (gear no longer follows the level) and
  ai_tuning.txt saves "Gear:SCALE_GEAR=0"; back to 1 removes it. bridge/menu_toggle is only read in raids.

## Stash capped at 25 rows: the game's grid wraps past 256 cells (2026-11-14)

On a 50-row save, the green drop highlights never lined up, and once (17:45, while the menu was being driven from the bridge) a bag-to-stash drag left copies showing in the bag although the save had the items in the stash. The stash grid widget positions its slots with a byte index. Of the 500 slots, the first 244 sat on rows 25 to 49, on top of the right ones, and rows 0 to 24 had no slot widgets under them. bridge/t_slotmap.lua maps slot index to grid cell. Re-placing the slots from Lua didn't stick: the game re-placed them with the same wrap. Highlights and the space checks look slots up by cell index, so no layout works past 256 cells. Item drops themselves land right, because they come from the mouse position.

Fix: 25 rows at most (250 cells). launcher/saves.py STASH_MAX = 25, and stash_rows() caps saves made when up to 100 was allowed. main.lua caps config/stash_rows.txt at STASH_ROWS_MAX and logs "stash: N rows asked for". Live check after shrinking to 25: 250 slots, none out of place, 26 items kept. A save with items below row 25 would need them moved up first. None of the current saves have any (the lowest is row 21).
- Prestige stash upgrades: DT_PrestigeUnlockInfo rows i1 to i4 (InventorySpace, costs 1 to 4 prestige) each have StashSizeIncrease 0x2: 2 rows, 8 for all four. Owned unlocks are in SIGISPlayerController.PrestigeUnlocks (FStrings). On a 25-row save they would push the stash to 33 rows, past the wrap. main.lua now counts them: rows = min(save rows + 2 x owned, STASH_ROWS_MAX). It rewrites the component size every 2 s in the menu and rebuilds the grid widget when its height differs. It logs "stash: N rows (save S, B prestige upgrade(s))", plus ", capped from X" when it caps. Saves without config/stash_rows.txt are left to the game: 15 + 8 = 23 fits. Buying an upgrade isn't tested yet (no prestige on the test save). It's unknown whether the game adds the rows to the current size or recomputes 15 + 2n; the absolute rewrite covers both.

## A taken ship's key card (2026-11-21, #311; NOT tested in game)
Reported: a player took a rival capital ship, left through a station airlock and couldn't get back in; no crew member or
captain carried a card. Nothing in the mod ever made cards for rival ships (bodies get loot through `X.addItem`, which
takes no Attachments, so a card can't go on the captain's body that way).
- Fix: `rivalcombat.lua checkStolen` (the moment the game hands you the rival's hull) calls `space.lua cardForShip`. It
  removes the KEYCARD in your KeyCard slot (`Server_RemoveItem`), adds one for the taken ship with
  `Server_AddItem(KEYCARD, 1, 100, "KeyCard", ..., att)` where att = `<your name>!<ship name>!<interior KeyCardUUID>!<hull row>`,
  and sets `raid.card` to it so guardKeyCard guards the new card, not the old one.
- Not verified: that the station airlock accepts a card made this way for a rival interior (the UUID is read from
  `c.inside.KeyCardUUID`), and that removing the old card mid-raid has no side effects.

- 2026-11-24 (#410, the user: cards should be on the bodies, so you can collect several ships'): every rival crew body
  gets its ship's KEYCARD in its loot as it's built (rivalbodies giveShipCard, from rivals.lua finishBuilding; corpses
  before they're killed, since death copies the loot). The native add-item takes a row only, so the Attachments
  (space.lua shipCardAtt: you!ship!interior KeyCardUUID!hull row; UUID 0 when the interior isn't loaded) are written on
  the new item and read back, logged once if they don't take. cardForShip (taking the helm) now does nothing when you
  already carry that ship's card, so your other cards stay. Verified in game: UE4SS writes an FString property and reads
  it back (PlayerState.PlayerNamePrivate in the lobby, restored after). NOT verified: a body's card in a raid, the card
  being turned away by a full pocket, a station airlock accepting a looted card, UUID 0 cards.

## No captain's key card at raid start (2026-11-16, tested; main.lua guardKeyCard)
Issue #33. Reproduced on Space_Beta with the test save's empty loadout: the player's inventory had no items and no
KEYCARD 35 s after boarding, and guardKeyCard logged nothing, because it only puts back a card it has seen.
- SIGISInventoryComponent:Server_ReadyforKeyCard (no params, server RPC) makes the card. Called by bridge, KEYCARD
  appeared in the KeyCard slot a second later, Attachments "<captain>!USS Oberon!75312034!FrigateStarter_Ship" (the
  interior's KeyCardUUID). A second call doesn't add another card (still 1).
- guardKeyCard now calls it when no card has turned up 6 s after boarding (CARD.GRACE, at most CARD.ASKS = 3 tries,
  every CARD.CHECK = 2 s). The card it gets is then remembered and guarded as before. CARD is a table because main.lua
  is at the 200-locals limit.
- Tested on a fresh launch, empty loadout: "none 6s after boarding; asked the game for one (1)" at +6 s, then
  "key card: Vanquisher!16368391!FrigateStarter_Ship" at +8 s; 1 card. Not tested: using this card at a station airlock
  (it is the game's own card, the same kind the 2026-11-07 tests used), and which normal-start step fails to ask with
  an empty loadout.

## Quit Game in the pause menu (2026-11-16, tested in a raid; mods/PvEDirector/Scripts/quit.lua)
Testers had no way to quit from inside the game and force-closed it. SIGIS_Exit_Widget_C (Esc in a raid) has Resume,
Guide, Report Abuse, Settings and Main Menu. Its EXIT button belongs to the "are you sure?" panel behind Main Menu and
leaves the raid. Its REPORT BUG button is collapsed and opens a web page.
- A QUIT GAME button is added under Main Menu the first time each menu opens: a new MM_GenericSmallBtn01 (Main Menu's
  class) in a new SizeBox, appended to VerticalBox_161. The button gets Main Menu's designer variables (WidthOverride
  200, HeightOverride 35, b_TexOnlyVersion, fill material, opacities, sounds), then PreConstruct(false) again. The slot
  gets Main Menu's padding (top 10) and centre alignment. Struct copies need a plain Lua table: passing `from.Padding`
  failed silently. Border_MainMenuOptions sits in a canvas with a fixed size (290 x 341.6), so it grows by one row
  (+50) with SetSize.
- The hook on ExitMenu_Open must be a pre-callback. Its post-callback never ran (counted pre 1, post 0). The widgets
  already exist in pre.
- Clicks: UMG delegates can't be bound from Lua, so Btn_Main:IsPressed() is polled from the director's tick while the
  menu is visible, and a release counts as a click. The first click relabels the button "CLICK AGAIN TO QUIT" for 4 s.
  In a raid it also sends a ClientMessage saying the gear you brought in counts as lost. That message is not seen
  behind the menu; Alt+F4 loses it the same way. A second click within 4 s calls
  KismetSystemLibrary:QuitGame(pc, pc, Quit, false).
- Tested on Space_Solo_01 with real mouse clicks. The button looks like the others. Click 1 armed it, and it was back
  to QUIT GAME after 4 s. Clicks 1 and 2, 1 s apart, logged "quit: Quit Game from the pause menu" and the process
  exited with no crash reporter. Synthetic clicks need a real mouse move over the button (SetCursorPos alone isn't
  hovered by Slate).
- The lobby has no Esc menu: MenuPlayerController's InGameMenu action opens nothing. SIGIS_MainOverlay_C has an
  MM_SecondaryOptionsBtn_Exit, but it is inside Border_BottomBar_Old, which is collapsed. That's a possible follow-up.
- 2026-11-25, #388 (pvemenu.lua, ticked from quit.lua's lobby tick; NOT tested in game): a PVE tab built the same way
  as QUIT (a copy of the SOCIAL tab, Which_CoreMenuState 99), plus CREW, AI and DEBUG tabs after it, collapsed until
  PVE is clicked. They run main.lua's F11/F10/F9 toggles, passed in with `require("pvemenu").setActions{}` (no new main
  locals). Unverified: tab order against QUIT (both appended, PVE usually first), whether a collapsed tab's slot
  leaves a gap, and whether the F10/F11 pages open over the lobby from a click as they do from the key.

## Stuck in a loot window after rotating an item (2026-11-16, tested; invkeys.lua)
Tester report: with Use rebound to R (also Rotate's key), rotating an item in a container left the loot window drawn
over the game, while the game took mouse and keys again ("could move and shoot but couldn't see"). Reproduced with
default keys: in an open loot window, pressing Use (F) opens the pause menu (SIGIS_Exit_Widget_C:ExitMenu_Open fires
with no InGameMenu input action). Closing that menu leaves In Game Overlay Match's InventoryMenu (SIGIS_HUDWidget_C)
visible (visibility 4) with bShowMouseCursor false. This is the game's own behaviour; no mod code opens the menu.
- invkeys.lua now also hooks ExitMenu_Open (pre, re-hooked when the class reloads). If the inventory was open on the
  previous frame, it does what Esc does: the menu is closed, then the inventory on the next frame. So Use in a loot
  window closes it.
- Safety net: if InventoryMenu is visible with the cursor off, no pause menu and no mod menu, for 0.5 s,
  pc:CloseInventory() runs (visibility goes to 1). It logs "inventory was drawn without the cursor; closed it".
- Tested on Space_Charlie at a station crate (SIGIS_Container_Common5_2), with real key presses.
  - Before: F opened the crate, F again brought up the pause menu, and Resume left the window drawn with the cursor
    off.
  - After: F again closes the window and the "F Search" prompt is back.
  - Tab open/close and Esc in the inventory work as before. Esc outside the inventory still opens the pause menu.
  - Forcing InventoryMenu visible with the cursor off got it closed within 0.5 s, with the log line. The net never
    fired on its own.

## F9 gun list: the rest of the guns (2026-11-17; debuggive.lua)
- The F9 picker only had the base guns, so the variants could not be given for testing. Added 13 rows: Terminator, Heavy Liberator, Heavy MG42, Heavy Thompson, Thompson Special, APS, Custom Mat 49, M712 Special, Sterling Special, Sterling (short), Viper Mk1, Mini Thumper, M1911 G.
- Kind (0 long gun, 1 pistol) and magazine size for each are checked against assets/saves/items.json (type and max), the same source as the rest of the list. Sterling (short), Mini Thumper and M1911 G are type 1, so they go in the pistol slot.
- Only the GUNS table changed. No row was removed or edited, and the give path is untouched. These rows were used from the F9 menu in game while testing guns against armoured bots.

## F9 bottomless mags (2026-11-18; debuggive.lua, debugactions.lua, main.lua)
- A toggle in the F9 menu, first of the gun rows: "Bottomless mags: ON / off". While it is on, every round a shot takes off the clip is put back, so no gun runs dry and nothing needs a reload. It is usable in a raid, on foot, like the gun picker; turning it on or off starts the count again from what the gun holds. It resets with the game (nothing is saved).
- Done in Lua with no game flags. bInfiniteClip and bInfiniteAmmo change how the clip reads, so code that watches the clip for shots (the damage code on the player to bot damage branch) never saw one, and finding the flags searched the world twice a second.
- How it works: for the player the loaded rounds are the StackAmount of the gun's own SIGIS item (found by UniqueItemGUID equal to gun.UUIDSIGIS, searched once per gun and again at most once a second while it is missing). The weapon's CurrentAmmoInClip only follows that stack, so putting the clip back alone changed nothing. Each frame, a clip or a stack lower than last frame's is set back to last frame's. One property read a frame, nothing searched.
- Order matters: main.lua calls it (`DebugActions.frame`, profiler section "mags") after the aim, cover and ragdoll sections, so anything that reads the clip for shots earlier in the frame has seen it drop before it is put back. A later change that reads the clip must run before this call.
- Logic lives in debuggive.lua (`G.frame` and the action); debugactions.lua exposes it as `M.frame`, which keeps main.lua's local count flat. Used while measuring armour (the armour test needs neither gun to run dry); the measurement itself is not part of this change.

## God mode: unlimited stamina (2026-11-18; debugactions.lua holdStamina, main.lua update)
- Problem: god mode (bridge/god.txt, the F9 button) only set `bCanBeDamaged = false` on the player's pawn. Sprinting and swinging
  still drained stamina, so a long test run kept stopping to wait for it to refill. An earlier test copy of main.lua held
  stamina, but that never reached the repo.
- Fix: `holdStamina(pawn)` in debugactions.lua, called from the main.lua update right after the immunity line. While god mode is on,
  four times a second (Aux.due), if the pawn's `Stamina` is below its `MaxStamina` it is set to `MaxStamina`. Both are properties of
  `PlayerPawn_C` (hud_dump.txt lists Stamina, MaxStamina, StaminaRegainRate). A pod or ship pawn has neither, so the guarded read
  gives nil and nothing happens there. The game log gets one line the first time it acts ("god mode: stamina held at its maximum").
- Left alone: the weapon values (StaminaADSModifier, StaminaRechargeRate) and the HUD stamina bar's own burn display.

## Raid conditions (issue 78, 2026-11-18; conditions.lua, config/raid_conditions.txt)
- A condition is a named set-up applied while a raid map is loaded: F3 settings by their ai_tuning.txt id
  (`Crews:BARON`, `Spawns:CREWS`...), `ships` (rival crews guaranteed in those hulls, boss-like: diehard, aggression 1,
  no rushing; rivalcrews.lua makeCrews sets `c.hullRow`, rivalships.lua honours it), `map` (wins over the lobby pick,
  launch.lua), `loot` (multiplies rivals CFG CARRY_BAG, MEDS max, CARRY_CAP_MIN/SHARE and CARRY_JACKPOT: bodies'
  carried loot, rivalbodies.lua rollCarried; floor and container loot are the game's and unchanged).
- Applied in onTick on a new non-menu world, restored on the menu world. Original values are kept per table slot;
  tuning.lua's save() asks `X.base` so F3 never saves a condition's value as yours.
- Picked from the launcher ("Raid conditions" row: click cycles, right-click back, status line says what it does) or
  the lobby's REGION picker: an eighth button (region 98) cycles. The game ignores a click on the region it holds as
  chosen, so after a conditions click mappick.lua puts SIGISGameInstancePGOS.ActiveMMRegion back to the last region
  clicked (or the picked map's). The pick is config/raid_condition.txt.
- Verified in game (Space_Charlie via START RAID, "Baron's last stand"): log "raid conditions: Baron's last stand (3
  settings, loot x2, ships CapitalDreadnought_Ship, map Space_Charlie)"; the lobby button's matchmaking chose
  Space_Charlie; five crews launched incl. "Red Baron's Strike Frigate" and a Dreadnought; in the raid BARON=1,
  CARRY_BAG 4-10 (2-5), CARRY_CAP_MIN 3000, JACKPOT 0.1, ATTACK_CHANCE 1, RUSHERS 0; back in the menu all back to the
  user's values and config/ai_tuning.txt unchanged. "Hunted" on a later launch: 4 settings, loot x1.5, map from the
  lobby pick. Launcher: test_ui.py passes; the row fits at 150 % after Cash and XP share a line.
- Not verified: the lobby picker button with a real mouse (the picker couldn't be opened from code: its widget stays
  collapsed), including the ActiveMMRegion reset; loot on a killed body by eye; Linux launcher.
- The bridge mod has its own Lua state: probe the director's globals (Conditions...) with bridge/profile_on plus
  bridge/dir_eval.lua, not `send.sh "lua ..."`.
- 2026-11-25 (#398): Capital ships condition: `Crews:COMMANDO_CREWS = 0.6` (share of crews on capital hulls dressed as Central Powers commandos: CFG.COMMANDO kit, Stahlhelm + full Panzer + StG 44/MG42, preset as m.kit in rivalcrews.lua makeCommando before rollKit), `Crews:CAPITAL_ODDS = 4` (x the HULLS weight of capital-pawn hulls in rivalships.lua spawnShip; those crews roll commando too), and a new conditions key `maps = Space_Solo_02, Space_Beta` (the maps with the downed Capital Ship POI; the lobby's own pick still wins). Defaults 0 / 1 / none: nothing changes outside the condition. luacheck only; NOT tested in game (kit rows equipping, look, the map pick).
- On-foot conditions (#419, 2026-11-25): Lockdown, Prison riot, Wandering squads, Scavenger's luck use only existing
  F10 ids (Spawns:MIN_DEFENDERS (default 6), Spawns:COUNT, Spawns:ROUT_SECONDS, Spawns:CREW_SIZE/STATIONS_PER_RAID/
  STATION_AREA_PER_CREW, Guards:miss, Soldiers:miss, Gear:TARGET, Personalities:<name>:aggression,
  Cover:COVER_SEEK_CHANCE, Crews:RUSHERS, Loot:FLOOR_LOOT/BODY_LOOT); every id checked against tuning.lua by script.
  No melee/truncheon kit knob exists, so "Prison riot" is many low-geared, aggressive guards plus a full prisoner
  crowd; personality changes hit everyone (rivals too). Not tested in game, incl. whether FLOOR_LOOT and the crew-spawn
  ids are read after conditions apply on the raid world (Busy sky already relies on that for Spawns:CREWS).

## J and K in a raid (#209, 2026-11-19; invqol.lua raidHotkey)
- The stash hotkeys returned at once outside the lobby (no stash bar, no stash panel), so in a raid they did nothing.
- Found by probing a looted bag (Spaceport_01, `inv:Server_StartLooting(LootableCon_BagPlastic01_C)` opens the real
  loot screen): the looted container is an `InventoryContainerWidget` with ContainerID `LootCon`, SlotMasterType 3
  (Loot; a body's pockets are 4, LootEquipment); your pockets are type 0. **Every container widget exists twice** in a
  raid: the `SIGIS_HUDOverlay_C` copy has a hidden parent, the "In Game Overlay Match" copy is the one on screen; only
  a widget whose whole GetParent chain is visible counts.
- Calls (CXXHeaderDump SIGISPlugin.hpp, the `sdk` bridge verb writes it to the game's Win64/CXXHeaderDump):
  your item to the container: `Server_MoveItem(guid, "LootCon", {Column, Row}, 3, 0, rot)` (worked);
  `Server_CtrlClickItem(guid, "LootCon"|"", 0)` from your side does nothing; the container's item to you:
  `Server_CtrlClickItem(guid, "", 3)` (the game picks the spot; the item gets a new guid); drop:
  `Server_DropInHud(guid)` (a SIGIS_ExamplePickUP_C appears ~1 m away).
- Tested in game with the real mouse hover and key presses: K on a pocket item put it in the bag, K on the bag's item
  took it, J on a pocket item dropped it (pickup 100 cm away, log "raid: dropped Fabric"), J on the bag's item left it.
  A synthetic cursor jump can leave the game's hover on the previous item for a moment (one K moved the wrong item that
  way); a real mouse doesn't jump. The `ClientMessage` notices don't show over the inventory screen.
- Not tested: a body's pockets (type 4), a full container ("No room"), K with nothing being looted, bags and rig.
- Side find: Spaceport_01 has 33 `UA_Mine_Spawner_C` (station mines; #197).

## Space gate time (2026-11-18; raidtime.lua, docs/internals/SPACE_GATE.md)
- Request (Discord, ChurchOfHusk_Enjoyer): choose when the space gate arrives (instant, 5, 10, 15 minutes), because the custom
  raid length also moved the gate's countdown. Launcher: "Space gate" slider under "Raid length" (default, instant, 5, 10, 15),
  config/gate_time.txt (default, instant, or minutes up to 240).
- Cause: the real gate comes TimeTillEvacSpawn (300 s) into the raid whatever the raid's length, but the HUD's "Spacegate
  arrives in" counts to the last 20 minutes of the raid (fixed 20), so a 60 minute raid said about 40 minutes and the gate came
  at 5. The two agree only in the stock 25 minute raid.
- Fix: raidtime.lua writes gm.TimeTillEvacSpawn in the warmup (a write in the raid does nothing; measured), and M.frame writes
  the countdown text every frame as TimeTillEvacSpawn minus the time gone, on the two live text blocks named
  Txt_SpacegateTimeArriveIn (the third, under /SIGISPlugin/, is the unused template). The HUD rewrites its text about once a
  second and its functions never reach a Lua hook, so a per frame write is the way. Found once, never searched for again.
- Verified (Space raid, length 60, gate 10): log "space gate: set to arrive 600 s"; EvacSpawned false at 585 s, true at 600 s;
  countdown read 06:23 at 229 s, 00:09 at 591 s, no flicker (live test from a probe).
- Not verified: the countdown as the mod's own code from launch (the first launch with it is the next test), instant, 15
  minutes, a raid shorter than the gate time, no limit raids, the launcher slider on screen (no Tk on the test machine).
- A game crash happened while live tests of the text scan were running; the log shows no error and the cause is not proven.

## Minefield raid condition (2026-11-19, no issue)
- `mines = N` in a raid condition (conditions.lua M.mines) has minefield.lua copy each space mine the map placed
  (RaidSubNodeActor classes with `NodeMine` in the name: Small_NodeMine_C, Nuclear_NodeMine_C) N - 1 times, scattered
  up to 90 m around it (at least 15 m away), with `world:SpawnActor(mine:GetClass(), at, rot)`. Once per world, 8 s
  into the space map, looking for up to 90 s; at most 400 copies. Shipped condition: [Minefield], mines = 20, loot 1.25.
- Verified: Space_Alpha, twice: "14 mines on the map, 266 more spawned", then "20 mines, 380 more" (the cap).
- Not verified: the copies seen, triggered or exploding in play. Another tool was driving the same game install during
  the test (opening Spaceport_01 on every bridge load and restarting the game), so whether the game stays up with 400
  extra mines is unknown. Test this first: a raid with Minefield picked, fly around a field for a few minutes.

## The mod's own pocket items landed on top of each other (#239, 2026-11-20; pockets.lua, loadout.lua, debuggive.lua)
- Found while looking for what stacks items (#239): `loadout.lua giveAmmo` (ammo for the soldier's gun you get when you
  enter a raid with no gun) put its stacks into PocketLeft's four cells (0,0 1,0 0,1 1,1) whatever was there, as 1 x 1.
  But **7.62, .30-06, 5.56, 7.62x54R, flame fuel and darts are 2 x 1** (items.json), so a 7.62 gun's ammo lay two-deep
  on itself: seen live this round as `762Ammo@PocketLeft 0,0; 762Ammo@PocketLeft 1,0`. Anything already in the left
  pocket got covered too. Extraction saves it as it is. The F9 ammo button and defuse.lua's loot had the same flaw
  (free cells from each item's top-left cell only, everything treated as 1 x 1).
- Fix: pockets.lua maps every cell each item covers (items.json sizes, `bRotated` compared with 1: it reads as a number
  and 0 is true to Lua) and finds a spot an item fits, rotated if need be. giveAmmo, the F9 ammo button and the defuse
  loot all use it; giveAmmo stops (and logs "no room for the rest") when the pockets are full.
- The stand-in's startup repair (#240 section) now also checks PocketLeft and PocketRight (2 x 2) for overlapping items
  and moves the newer ones to free stash space. Dry run: a copy of a save with two 7.62 stacks at 0,0 and 1,0 got the
  second moved; every healthy local save, unchanged.
- Verified in game (Spaceport_01, no gun, a 2 x 1 Fuse put in PocketLeft 0,0 through the save): "put 2 stacks of 762Ammo
  in free pocket cells", at PocketLeft 0,1 and PocketRight 0,0, the Fuse untouched.
- Still not found for #239: how the Head slot (#240's three helmets) and the stash cells got doubled. Picking up a
  dropped helmet while wearing one was the lead, but neither a synthetic F (prompt "F Light Stahlhelm" up) nor
  `pawn:ServerInteract(pickup)` picked anything up from the bridge, so it couldn't be tried.

## Inventory grids keep stale cells (#249, 2026-11-20; invsync.lua, pockets.lua, stand-in repair)
- Report (Discord, build .12, report zip): moving items sometimes leaves their old cells "occupied"; moving more can
  duplicate or lose items. The raid (Space_Alpha, Rebel Base) ended by Quit Game; the save was clean (no overlaps, the
  #241 repair had nothing to do); the mod's own inventory actions don't appear in that raid's log.
- How a grid works: an InventoryContainerWidget's InventorySlots are InventoryGridSlotWidgets (SIGIS_DefaultSlotWidget_C)
  with `Item` (the item covering the cell), `WasRotatedOnPlace`, SetItem/GetItem. A cell whose Item points at an item
  that isn't in that container any more, or at a freed one, counts as taken.
- Measured: the drag's call, Server_MoveItem(guid, toCon, {Column,Row}, 0, from, rot), pocket -> bag and loot box (from
  Loot 3) -> bag both left the grids right (a cross-container move makes a new item object under the same guid). But the
  game does leave stale cells: 7 stash cells pointing at freed items in a freshly loaded lobby (every real stash item
  still fully covered: 51 items, 143 cells, matching items.json sizes), and at raid start the pocket grid still pointing
  at the last loadout's items. Server_ValidateEquippedInventory (no params; the server sends the list back through
  Client_ValidateEquippedInventory(ItemsToAdd)) left a stale cell stale. Client_ValidateInvCon(ToCon, ItemsToAdd) and
  Client_ValidateStashInventory(ItemsToAdd) exist too (params read from the UFunctions' property chains).
- Fix: invsync.lua, once a second, for each shown (whole parent chain visible) grid of your own containers (pockets,
  Stash, and any grid whose ContainerID is an item id in your inventory: bags, rigs, boxes; loot/shop/gift are left
  alone), clears cells whose Item is freed or whose MotherItemGUID isn't this container. Cells are never filled in.
  Widget and inventory paths are found once per world (FindAllOf) and resolved with StaticFindObject after that.
  **An empty cell reads as a wrapper around a null pointer, which Lua counts as true:** check GetAddress() ~= 0 (the
  first version "cleared" every empty cell every second).
- Rig grids: each rig sub-grid's ContainerID is the rig's item id, the same as its items' MotherItemGUID (their columns
  encode the sub-slot: 0/10/20), so the container check works for them as is.
- Verified in game: lobby and 15 s of raid with the inventory open, no clears; an item moved into a bag with its two
  old pocket cells pointed back at it: "inventory: 2 stale cell(s) in PocketLeft cleared (they still pointed at
  762Ammo)" within a second, grids matching the inventory after.
- PocketRight: InventoryGridSize 1 x 2 but its grid is never built (0 slots in every copy) and the game shows only the
  left pocket: anything there is invisible and stuck. No player save had anything there; the mod's pockets.lua (and the
  F9 ammo button, defuse loot, soldier's-gun ammo) used it as overflow in builds 10-14, and the test save had a 32Ammo
  in it. pockets.lua now uses PocketLeft only; the stand-in repair moves anything in PocketRight to the stash (log
  "... on top of others or out of sight moved: ...").
- Not reproduced: the real drag that leaves a stale cell (synthetic drags don't move items). Not verified: invsync on a
  stale cell the game made by itself in a raid (only the lobby's, and hand-made ones).
- 2026-11-24 (#369, freezes after looting): Walmarx's report (build 28) has the director's worst frame jump from ~15 to
  ~175 ms about once a second right after dragging a Light Backpack on, with no timed section accounting for it.
  invsync ran in a plain pcall (untimed) once a second; shown() can't tell a closed inventory (a grid's parent chain
  ends at its own widget's root, and an off-screen copy stays flagged visible, the trap invkeys.lua already notes), so
  after a swap it likely walked the whole inventory every second all raid. Now: skipped unless the controller's
  bShowMouseCursor is on (a menu open), and timed as section "invsync" in the frames line. Cause inferred from the log,
  NOT reproduced; next report's frames line will show invsync's share.
- Perf (2026-11-25, perf/lobby-inventory): click-triggered checks are coalesced: at most one per second (CLICK_GAP);
  a release while one is pending or within the gap schedules it at the gap's end, so the last move of a burst is still
  checked. The 10 s periodic check is unchanged. No cheap "drag in progress" state was found to gate on (in the lobby
  the stash grid is always shown). Only luacheck run: NOT tested in game (check that moving items still clears stale cells).

## Death screen (#331)
- 2026-11-21, #331 first pass: `deathscreen.lua`. Nothing in the mod saw damage to the player (botdamage.lua and
  hitzones.lua are your shots at bots), so hits are inferred: main.lua's `ServerMultiSimulateWeaponFire` hook calls
  `DeathScreen.botShot` for every bot shot, and `DeathScreen.frame` (director tick) watches your `PlayerPawn_C`'s
  `Health`. A drop is put down to the most recent bot shot within 0.6 s (attacker: a rival's `rival.name` and crew from
  `raid.bots`, else the bot's class name; gun cleaned like rivalbodies `gunName`; distance pawn to pawn). No recent shot:
  "unknown cause (fall, blast, fire?)". At Health 0: a DebugInfo_Widget panel for 10 s (headline, last 3 hits, rough
  damage you'd done to the killer = highest Health it was seen shooting with minus now) and a `death: ...` log line.
  Dropped (not touched) in `resetRaid`. No hit zone: the damage event isn't seen.
- NOT tested in game. Unverified: that the hook fires before the Health drop is visible in the same/next frame; that
  the panel shows over the game's death UI and that the controller keeps ticking after death; attribution with several
  bots firing at once (could name a bot shooting at someone else).

- 2026-11-24 (#412, "armour doesn't protect"): the report added up the three hits shown (11 + 36 + 17 = 64) against a death
  from 100. The screen showed only the last 3 of up to 6 hits kept, and the killing hit reads only the health left.
  Now: up to 16 hits kept, a line with the total taken in the last 15 s and over how long, and the same total in the
  log's "death:" line. Bot hits on you go through the game's own damage function, which takes the armour rating off
  flat before the zone multiplier (head x3.5), so pistol headshots still hurt through a heavy helmet. Whether bot hits
  on the player get the full armour offline is NOT verified. Not tested in game.

## Gate superstitions: Tick's two taps (#332, 2026-11-21, space gate)
- gatetaps.lua (lore: docs/lore/fragments/18_gate_superstitions.md rule 2). A tap is a boost press at the Rustbucket's helm
  (Shift since 2026-11-22; it was Space; shipspeed.lua's M.boost calls gatetaps.tap, before the cooldown checks, so a recharging boost still counts). When
  your own controller runs EnterEvacRaidVolume / Server_EnterEvacRaidVolume (loadout.lua, the `mine(ctx)` filter), the
  presses in the last TAP_WINDOW s (6) are counted. Exactly 2: a GoldCoin row appended to backend/gifts_in.txt (the
  hand-off defuse.lua's nuclear material uses; the stand-in's watch_checkout puts it in the lobby's gift box) plus a HUD
  line. 1: "Once is rude."; 3+: "Three's greedy."; 0: "You go through without a word." No reward for those.
  HUD line is `pc:ClientMessage(msg, FName("Event"), 5.0)`, as rivals.lua's say().
- Judged once per raid (the hook fires for both RPC names; ShipSpeed.reset also resets it) so re-entering can't farm it.
- CFG: GATE_TAPS (0 = off), TAP_WINDOW; both in F3 > Effects. A cash bonus was not used: a raid controller reads 0 cash
  and the stand-in has no payout hand-off file, whereas the gift box is already wired.
- Not tested in game (luacheck only). Unverified: that the Space bind fires while piloting at the moment of the gate
  overlap, and that ClientMessage shows over the gate's jump cinematic.

## Quit from a raid keeps the raid's progress (#361, 2026-11-23)
- Tested from the bridge in Space_Solo_01: pc:ClientReturnToMainMenuWithTextReason(FText("DISCONNECT")) travels to the
  menu, which within 1 s calls rpc statChangeArray and PUTs playerstats xp, contractstarttime, contracts (then
  cosequipped and ship rows): the same bookkeeping as "ESCAPED". No contract was finished in that raid, so whether a
  finished contract's cash/XP is paid on DISCONNECT is NOT verified.
- quit.lua: QUIT GAME in a raid's pause menu now ends the raid as DISCONNECT first, then quits 6 s after the lobby
  appears (45 s at most). Gear: unchanged (#49 returns what you brought). The click path itself was NOT driven in game.
- F9 "Extract now" already went through Client_GetOutWithLoot -> returnAfterExtract -> ESCAPED; Alt+F4 and crashes
  still lose the raid's progress.
- KEEP_PROGRESS_ON_DEATH (2026-11-24, features.lua / F3 Features, default 0): a death (Client_DiedCloseInv) ends the raid
  2 s later with ClientReturnToMainMenuWithTextReason(FText("DISCONNECT")) (loadout.keepProgressAfterDeath, called from
  main.lua's update before the pawn check), ahead of the game's own DeathToMainMenu ("DEATH"). Gear: unchanged, since
  ship_lost.txt is written at the death first. Default OFF: it is NOT known whether "DEATH" already pays contracts (no
  death with a finished contract has been watched), nor whether DISCONNECT pays a finished contract's cash. It cuts the
  death screen short. NOT tested in game: check the log line "KEEP_PROGRESS_ON_DEATH" and playerstats after a death.

## Forced extraction and quitting vs contract progress (#361 first pass, 2026-11-27, NOT tested in game)
- F9 "Extract now" (debugactions.lua `extract` -> loadout.extractNow) calls the inventory's Client_GetOutWithLoot; the hook
  sets raid.extractedAt and writes ship_lost; loadout.returnAfterExtract then calls
  ClientReturnToMainMenuWithTextReason(FText("ESCAPED")) after CFG.EXTRACT_SECONDS: the same path as a gate extraction.
  So the code path was already right.
- One gap closed: main.lua's update called returnAfterExtract after `if not valid(pawn) then return end`, so an extraction
  whose pawn was already gone (pod / ship hand-off) never reached ESCAPED and fell back to nothing until a pawn existed.
  It now runs before the pawn check (next to keepProgressAfterDeath). Not reproduced; a plausible cause of "0 missions
  completed" after a debug extract, not a proven one. Other candidates left unchecked: LastMatchResult not set when the
  open-map fallback is used (ESCAPED call failing), mission progress not yet flushed.
- Quit Game (quit.lua) already ends a raid as DISCONNECT first (section above), which writes contracts like ESCAPED.
  An explicit "extract and quit" choice was NOT added: it would need a second button/confirm and would pay out loot
  the player did not extract (ExtractedLoot) and skip the ship-lost rules; whether DISCONNECT pays a *finished*
  contract's cash/XP is still unverified, so the first step is to test that with a finished contract. Alt+F4/crash
  still lose progress; handing progress over during the raid remains an option.

## Vendor stock (#384, 2026-11-24; vendors.lua, pvepatch.c pve_shop_add / pve_shop_price)
- The faction traders' extra stock is /Game/Blueprints/Factions/DT_FactionShops: one row per faction (United, Republic,
  Kingdom, Pirate, Guild), row struct FactionChangePerLevel { TArray<{float ShopDeduction @0; TArray<FName>
  AdditionalItems @8}> @8 }, one element per faction level (41; Pirate 42, Guild 5). Each level's list is the whole
  extra stock at that level; the base stock (Uzi, bandages...) comes from elsewhere. Shipped: 7-10 extras per faction
  by level 6, levels 11-40 copies of level 10, discounts 3% a level to 27% (Pirate and Guild 40% flat). Read live with a
  procmem dumper (RowMap @0x30: sparse array of 24-byte elements; FName pool as in tools/offline-audit/frigdata.py).
- Related UFunctions seen (not used): SIGISInventoryComponent Server_AdjustShopInventory, Client_AddShopItem,
  Client_RemoveShopItem, Client_StartShoppingMenu, Server_BuyItem; RaidPlayerController ClientShowShopInventory.
  ForEachProperty on these UFunctions errored in UE4SS (opaque error), so their parameters weren't read.
- vendors.lua adds 107 rows (guns, armour, helmets, bags from gear.lua, by faction; ammo with its first gun), level by
  price: <2500 -> 1, <5000 -> 3, <8000 -> 5, <11000 -> 7, else 9. Left out: heavy variants, Full Panzer/Sherman, boss and
  signature gear, radios, barrel bags, flamethrower. Arrays grow natively with GMalloc (never from Lua); old buffers
  are leaked, not freed. VENDOR_PRICE (Features, %) rescales every level's ShopDeduction: d' = 1 - (1 - d) x p.
- Verified in game (lobby, throwaway save): "vendors: 107 items added", the table read back with the new rows at
  every level (e.g. United 38 extras by level 7, Republic MG42/DP28/SVU at 9), no crash. NOT verified: the trader screen
  showing and selling them (couldn't open a trader from the bridge), and VENDOR_PRICE in the shop.
- 2026-11-24 (#449, #450, playtest): the Features row KEEP_PROGRESS_ON_DEATH had step 0 (meant as its default), so
  its slider could never leave 0: step is now 1. The key list stayed on screen (the F9 menu closes as it opens): F9 and
  Esc now close it (main.lua toggleDebug / an Esc bind, keyhelp.lua close/isOpen), and its title says so. Not tested
  in game.
- 2026-11-25 (#463): the trader screen is ONE fixed 10 x 11 grid (SHOPMainCon, InventoryGridSize Column 10 / Row 11,
  ~50 px cells, parent chain Overlay_55 < VerticalBox_TraderWindow < ... < CanvasPanel SHOP, no ScrollBox) showing
  every level's items at once (locked ones greyed). The first list needed 173-256 cells a faction, so most of it never
  showed. vendors.lua now orders each list most wanted first and cuts it to BUDGET cells (110 - ~30 base stock - the
  game's own extras - ~15% packing), logging "no room on the shop screen for ...": 27 rows instead of 107. Verified in
  game: the Pirate shop at rank 0 shows the added rows with empty cells to spare (screenshot via PrintWindow, TRADE
  opened with synthetic mouse clicks; computer-use key presses don't reach the game but SetCursorPos + mouse_event
  clicks do). Scroll bar / bigger grid: #464.

## K and J: ammo, ammo crates, equipment slots (#447, #448, #451, #452, 2026-11-24; invqol.lua)
- Written without the game (not run, not tested in game). What changed and what's assumed:
- #448 (K did nothing in ammo box crates, Ctrl+click worked): raidHovered only searched containers with SlotMasterType
  3 or 4, and "put it in the container" only looked for those. Likely cause: the crate's widget has another type. Now
  any shown container with SlotMasterType ~= 0 is loot, and an item that isn't in your inventory component
  (StashedItems) is taken with Server_CtrlClickItem(guid, "", its type; 3 if it reads 0). Not verified: the crate's
  real type or ContainerID (the K log line now names them: "raid: K takes <row> from <con> (type N)").
- #447 (ammo boxes like .32 ACP, row 32Ammo, didn't move): cause not found. Guess: the hovered widget's guid wasn't in
  the grid scan (scan() keys by the grid cells' Item), so K returned silently. The footprint now falls back to
  items.json (pockets.size) and the item under the mouse is also searched over every DraggableItemWidget; each K logs
  "stash: K moves <row> WxH from <con> to <con>" so the next report shows how far it got.
- #451/#452: equipped items (MotherItemGUID in Head, Chest, Legs, Rig, Bag, Prim, Sec, Pistol, Melee, KeyCard, Ship,
  GuildBadge: the stand-in's ONE_ITEM_SLOTS) are found through the generic DraggableItemWidget hover. K worn -> stash
  (lobby) or first pocket/bag grid with room (raid, never the bag's own grid); K on a gear item in a grid -> its empty
  slot via Server_MoveItem(guid, slot, {0,0}, 0, from, 0). Slot by items.json type (assumed from seed.json and row
  names): 0 Prim then Sec, 1 Pistol, 2 Melee, 4 Head, 5 Bag, 7 Rig (vests and rigs: seed has M1FlakChest in "Rig"),
  9 Chest, 11 Legs. Taken slot: K falls back to the old grid move. J on a worn item: Server_RemoveItem after two presses
  (lobby), Server_DropInHud (raid; #240's tests saw it empty Head).

## Stash SORT veil (#468, 2026-11-24; invqol.lua veilOn/veilTick)
- While SORT runs, a DebugInfo_Widget host (keyhelp.lua's pattern) with a full-screen black Border and a centred
  "Sorting..." TextBlock sits at viewport Z 5012, fading in over 0.15 s (SetRenderOpacity). Removed when the sort job
  ends (done, stopped, failed), after 8 s regardless, and dropped untouched on a world change; never rooted.
  `features.lua` SORT_FADE (F10 Features) turns it off. Only luacheck run: NOT tested in game (full-screen anchors via
  SetAnchors/SetOffsets are in a pcall with an 8000 px size as fallback; unverified which one takes).
- Perf (2026-11-25, perf/lobby-inventory): Q.tick keeps the inventory component between frames (re-found when invalid
  or on a world change); shop state and search text are read every 0.25 s (and at once when a job starts/ends), and
  SELL SHOWN's SetIsEnabled is called only on change. IsPressed polling (pressed) stays per frame for clicks. Only
  luacheck run: NOT tested in game (check SORT / SELL SHOWN buttons, search box, shop open/close).

## Field of view (#328)
- 2026-11-25, NOT tested in game. Features tab: FOV (0 = the game's own, 70-120) and ADS_ZOOM (1 = the game's aim zoom,
  0 = none, between = blend); mods/PvEDirector/Scripts/fov.lua, ticked every raid frame from main.lua (no new main
  local: `require("fov").tick`). ASSUMED: the view is the pawn's UCameraComponent (`FirstPersonCamera`, `Camera`, else
  GetComponentByClass) and the game's aim zoom narrows that component's `FieldOfView`; aiming = pawn `bIsTargeting`
  (+0x9e8, see Recoil). Values in FieldOfView that differ from the one we last wrote are taken as the game's; the hip
  value is remembered while not aiming, zoom = game/hip, written FOV = (FOV or hip) * (1 - ADS_ZOOM * (1 - zoom)).
  At defaults nothing is written (after a change back, the game's last value is restored once). Unverified: whether the
  aim FOV lives on the camera component at all (could be PlayerCameraManager SetFOV / DefaultFOV, or a FovModifier from
  VideoSettings.sav), and whether the helm/ship view uses another camera. Probe: `lua` read of pc.Pawn camera
  FieldOfView while aiming vs PlayerCameraManager.CameraCachePrivate.POV.FOV. Earlier draft: PR #345 (launcher file).

## Item display names (#538, 2026-11-26)
- The launcher's give-items picker listed row IDs only, so "Hard Hat" (SafetyHelmet) and "Mk4" (SterlingRifle,
  "Mk4 Short" SterlingRifle_Short) couldn't be found. The names are the row struct's ItemName FText at +0x30
  (FInventoryDatASIGISInventoryItemStruct, listed with ForEachProperty on /Script/SIGISPlugin.InventoryDatASIGISInventoryItemStruct;
  DataTable:ForEachRow isn't in this UE4SS). The FText's data object holds the display FString pointer at +8.
- tools/offline-audit/itemnames.py <DataTable hex> writes assets/saves/item_names.json (408 of 433 rows; the rest
  are test rows). The picker shows "Name  (Row)" and searches both. launcher/test_ui.py ItemNames checks it.

## Raid summary blocked the lobby (2026-11-27, #567; NOT run in game)
Reported (build 45): the Raid summary panel stayed on the lobby screen, nothing behind it could be clicked, Esc did
nothing. `ui.lua M.card` (raidsummary, deathscreen, hints, keyhelp) added its full-screen DebugInfo_Widget host at the
default visibility, so it took every click. Now: `SetVisibility(4)` (HitTestInvisible) before AddToViewport;
`M.remove` collapses (1) before RemoveFromParent. Esc closes the summary from main.lua's ESCAPE key bind
(`raidsummary.close`); the `IsInputKeyDown` poll on the menu controller is left as a fallback. Why the 12 s timeout
didn't remove it is not known: it now can't block even if it stays. Longer term: #485 (the game's own end screen).

## The game's own end screen gets the raid facts (2026-11-27, #485; first pass, NOT tested in game)
Maintainer direction: improve the game's results widget (SIGIS_EndMatch: kills, XP, missions) instead of separate mod
panels. New `endscreen.lua` (feature `END_SCREEN`, F10 Features tab). raidsummary's `finish` hands it the summary
lines (`setSummary`: outcome/map/time, kills by kind, crew, loot value, contract events) and deathscreen's `died` hands
it the death lines (`setDeath`: killer, weapon, distance, hits taken; also `deathscreen.lines()`). `poll()` (raidsummary's
lobby frame, deathscreen's raid frame; once a second, only while something waits) looks for `FindAllOf("SIGIS_EndMatch_C")`
(then `"SIGIS_EndMatch"`) whose full name contains "Transient", reads `WidgetTree`, `ScrollBox_Kills`,
`ScrollBox_Missions` (property reads, `valid()` first) and `AddChild`s `UI.text` rows (outer = the widget's own tree).
Kills/crew/death rows go to the kills box, loot/events to the missions box. Rows are added once (the data is consumed).
A death's rows join the lobby summary when the raid ended in death and the end screen only came up after the map change.
- Panels: while rows are pending the raid-summary panel (lobby) and the death panel (raid, held back) wait; "done" drops
  them, 8 s without an end screen (`WAIT_SECONDS`) shows them as before. END_SCREEN = 0 changes nothing.
- Kills by rival crew are not separate: rival kills are already filed under K_Human ("Marauders") by killstats.
- Verify in game (log lines `end screen: found <path>`, `rows added`, `not filled`): (1) the class name and the
  property names exist; (2) whether AddChild rows show and look right (font, colour, scroll); (3) whether the end screen
  appears offline at all after death/extraction, and in the raid or in the lobby (decides if the death panel is ever
  suppressed); (4) that `FindAllOf` for a missing class returns nil without a fault; (5) no GC crash after returning to
  the lobby (nothing rooted, no references kept).

## Location tiers (#579, 2026-11-28)
- `tiers.lua` rates stations 1 (easy) to 5 by the names rivals.lua's survey gives (`st.name`): Mini Mine, Asteroid
  Mine 1; Penal Colony, Spaceport 2; Moon Base/Terraformer, Colony Cruiser, Merchant Ship 3; Navy Outpost, Capital Ship,
  Planet Killer 4; Fortress, Red Baron 5 (the Red Baron name is a guess; no station by that name was seen). Rebel Base
  is left out (neutral). Unknown stations are tier 3, and tier 3 is exactly the old behaviour.
- Guard count: rivalbodies.lua `garrisonStation` multiplies MIN_DEFENDERS x size scale by COUNT {0.7, 0.85, 1, 1.2, 1.4}
  (Penal Colony x1.3 more); AWAKE_MAX still caps it. The station's own placed NPCs are never removed, so a low tier only
  means fewer top-ups. One `tiers:` log line per station.
- Gear: only the rolled fallback kit in `topUpKit` (template rows unreadable) and nothing else: top-ups normally copy the
  station's own guards' gear, which is the level's. There GEAR {-0.2..+0.2} shifts the gearscale.lua grade. bots.lua
  garrison soldiers' kits are not touched. AI accuracy not changed.
- Switch: features.lua LOCATION_TIERS (F10 Features). Luacheck only; untested in game.

## Handler briefings on the contracts page (#333 / #272 option 7, 2026-11-21)
- briefings.lua holds 9 briefings (docs/lore/contracts.md, the 3 fan-theory ones left out) and `briefingFor(row, text)`
  (by row prefix Spaceport / Merchant / Fortress (= Navy Outpost, a guess), else a place name in the text).
  `apply(tb, row)` appends the briefing below the TextBlock's own text (`Text` property read, `SetText(FText)`).
  Switch: features.lua BRIEFINGS (F3 > Features). lobbylabel.lua calls `PveBriefings.tick` each check, but only
  once `PveBriefings.TARGETS` has an entry (it is empty): the contracts page's widgets are NOT known from the code or
  these notes (nothing names a contract card class or its text fields). Not tested in game (luacheck only).
- The probe that is needed (lobby open, contracts tab showing, `scripts/send.sh "lua ..."`, read bridge/out.txt):
  1. List widget classes: `for _,w in ipairs(FindAllOf("UserWidget") or {}) do local n=w:GetFullName(); if n:find("Contract") or n:find("Mission") or n:find("Task") then print(n) end end`
     (look for Transient instances; FindAllOf("Contract...") once a class name shows up).
  2. For the contract card class, read plain properties only (no UFunction FString returns): its TextBlock children's
     `.Text:ToString()` via StaticFindObject(<card path>..".WidgetTree.TextBlock_N"), to find the description block and
     whether a property (FName/FString/struct) holds the row name (Spaceport_C2...).
  3. Put { class, desc = "WidgetTree.TextBlock_N", row = "<property>" } into briefings.lua TARGETS. Also check which
     row prefixes the 134 rows use (bridge/contracts_table.txt) to map the other places in BY_PREFIX.
- Unverified: that the text survives the page's own refresh (apply is repeated each second, idempotent), that the
  description box is tall enough for the extra lines.

## F9: spawn a chosen enemy type, freeze AI (2026-12-01, #609)
- debugactions.lua: "Spawn a <soldier|guard|military>" (bots.lua KINDS, now exported; spawnBot takes an optional kind),
  "Next enemy type" cycles it, "Freeze AI" toggles Bots.frozen. The freeze reuses M.parked's park (dilation 0, movement
  and mesh ticks off, holdFire) for every bot but your crew; it lands on each bot's next update. Turning it off lets
  the usual park checks unpark nearby bots. Not tested in game (rival bodies' own loops not audited).
- #464 (trader grid) researched, not done: bridge/out.txt shows SHOPMainCon has its own StashScroll (NOTES' "no
  ScrollBox" checked only the parents). Candidate: a pve_shop_rows export like pve_stash_rows for the "Shop" key of
  InventoryContainerSizes, then rebuild the Transient SHOPMainCon grid like lobby.lua does the stash. Unverified that
  the shop reads that key.
- Tested in game (2026-12-02, Spaceport_01, bridge/t605.lua: player hp 100000, a guard spawned 15 m ahead, then the
  player moved 70 m back out of sight): before, the guard held fire past 40 m (no hits) but stayed "fighting" for good,
  the Discord "never breaks aggro". Now combatHints stamps e.blindSince while blindHeld, and after CFG.LOSE_TRACK (25 s)
  unseen and unhurt the bot drops the fight ("lost track of its foe"), back to patrolling; brought back 15 m in front
  of it, it engaged and hit again. (The ~15k hp drop in both runs came at the teleport: fall damage, no bot had sight.)

## Loot found in a raid survives a crash (#663, 2026-12-08; tested in game)
- raidfound.lua (called first thing in raidsummary.frame, whether RAID_SUMMARY is on or not) takes a baseline
  inventory snapshot 5 s into the raid, then every 30 s writes the rows of items whose GUID wasn't in the baseline to
  <backend>/raid_found.txt (tmp + rename). Extraction or death removes the file.
- Stand-in: return_unfinished_raid (login, stand-in start, next checkout) puts those rows in the gift box when the
  raid hadn't ended; ship_lost/gate=1 discards the file. Only rows: stacks and condition come back as the row's default.
- Tested: luacheck, ruff, and the stand-in part on a scratch copy of state.json (crash: 2 gifts, bad row skipped;
  ended raid: none). In game (Space_Alpha, test save): raid_found.txt listed KEYCARD (handed out after the baseline)
  then StenSMG (Server_AddItem from the bridge); game killed with taskkill; at the next login the stand-in put both in
  the gift box and removed the file. Not tested: a real pickup from a container, extraction/death clearing the file.

## F9 Zero to Hero skip in a raid wiped cash, XP and skill points (#677, 2026-12-10; tested in game)
- Report (build 60, "I've been robbed" + "player level reset"): `server.log` had `cash 4707867 -> 32000` in the same
  second as `[missions] skip: +5 and collect on chapter A step 29 ... (ok)` in `last_game.log`, mid-raid, followed by
  writes of xp, factions, points and chapterprogressions. Leaderboard posts: XP 7,233 -> 2,375, SP 12 -> 6.
- Cause: `CollectChapterMission` hands out the step's rewards and saves the player's stats from the controller. In the
  lobby (MenuPlayerController) that is the loaded profile; in a raid (MainPlayerController) cash, XP and points read
  about 0, so it saves "0 + reward". Factions were not reset in the in-game repro (90 -> 190).
- Repro in game (Space_Alpha, cheat test save; the raw IncrementChapterMission x need + CollectChapterMission from the
  bridge): lobby, XP 575 -> 875 (added); raid, XP 875 -> 304 (reset to the reward). Cash forced by the cheat save.
- Fix: `missions.skipChapterStep` refuses unless the controller's full name is under /Maps/MainMenu (tested: F9
  `zthskip` in a raid logs `skip refused: in a raid (#677)`). Stand-in: `state["in_raid"]` from checkout to the next
  masterstartfunction; a write lowering cash, xp or points then isn't stored (`raid: ignored ...`); xp and points
  changes are now logged like cash. Covered by tools/test_standin_flow.py; NOT tested in game (the running stand-in
  was an old process).
- "Undo last raid" restores the copy made at the last raid start; the player had played one more raid after the loss,
  so it went back to after the loss. Recovery: launcher > Give items or cash > Cash and Player level.
## Two weapon actors per gun: the game's HUD overlay spawned the loadout's guns again (#680, 2026-12-10; tested in game)
- spork's finding: `pawn.Inventory` held two actors per equipped gun, both with the item's id; 2 cycled through the
  copies and attachments changed in a raid landed on the copy you weren't holding.
- Reproduced (Space_Alpha, loadout STG 44 / SVT 40 / Mosin pistol): 6 actors. Hooks on RaidWeapon creation and
  Server_AwsN_EquippedItemsReturned: the mod's one call (right after it made its own SIGIS HUD overlay) spawned batch 1;
  batch 2 (same three guns) came ~0.65 s later, as the game built its own overlay, with no second loadout call. A hand
  call with one gun adds exactly one actor; one PlayerController.
- Fix: `loadout.ensureHud` waits up to HUD_WAIT (3 s) after the MatchHUD appears before making our overlay and feeding
  the loadout. Tested twice: 3 actors, ids 91000001-3 on the right guns, the STG drawn. NOT checked: why the order
  matters (in both fixed runs our overlay was still made after 3 s and the game's followed), land raids, co-op.
- Pitfall: an undrawn gun's CurrentAmmoInClip reads 30 whatever its item stack (a hand-fed SVT with 7 rounds too).

## Contract kills counted twice, and for rivals you didn't kill (#658, 2026-12-10; tested in game)
Reports: "5 kills with a Luger" done after 2 kills (the first gave 2, the second 3); "kill 3 Marauders" counted for
raiders and commandos, and even in a raid with no kills.
- The game's own kill report is clean offline: a bot killed by the player sends **one**
  `Client_CheckMissionEvent(<its kind>, Kill)` (AIRaider, AIRaiderBoss, AICommando...), with overkill hits or not,
  for bridge-spawned bots and the director's soldiers alike (probe: hook the event, `GameplayStatics.ApplyDamage` from
  the player controller). A kill by anyone else sends nothing to you.
- The mod sent a second event, `("Human", Kill)`, from rivalbodies.lua `bodiesAlive` for **every** rival body death,
  whoever the killer (your crew, a soldier, another crew).
- Client_CheckMissionEvent (0x9b68d0) counts a Test row (type 7, kills with a weapon) on a **Kill** event when the
  tag is in the row's tags and the gun in your hands is the row's item (0x9b69e4: row type 7 and event type 2, then
  vcall +0x1040). The weapon steps and "Make Your Mark" list every kind AND Human (chapter A dump: A6, A12, A16, A19,
  A26, A31...), so a rival you killed counted twice there, and a rival death nearby added one more: 2 and 3 per kill.
  "Kill N Marauders" rows list only Human; "Top Brass" only the commando kinds.
- Fix: rivals.lua hooks Client_CheckMissionEvent (pre). On a Kill event, rivalbodies.lua `claimKill` looks for a rival
  body that has just died (health 0, `rival.alive` not yet cleared by bodiesAlive, not claimed) and the event's tag
  is rewritten to Human with `tag:set(FName("Human"))`. One event per kill, and only your kills (the game sends no
  event for anyone else's). bodiesAlive no longer sends one.
- Verified: rewriting the tag works (an AIRaider kill moved chapter step A7 "Stand Out", tag Human only, from 0 to 1).
  In Space_Solo_01's Spaceport, 11 bots killed at once from the bridge, two of them rivals (Dutch, Kestrel): 11 events,
  9 with the soldier kinds and 2 rewritten to Human; the kill list moved both to K_Human as before.
- Not verified: a real contract roll (the counts were read from the events and a chapter step, not a rolled Luger
  contract). A rival killed by your crew in the same moment as your kill of a soldier could still be claimed by that
  soldier's event (both die in the same update).

## F10 presets: your values, whole names (2026-12-25)
- F10 presets saved a raid condition's values as yours, and cut names at 32 bytes inside a letter, which the launcher then
  couldn't read. Both fixed (tuning.lua, launcher/settings.py).
- Checked outside the game only: a script that fails before the change and passes after it, plus the repo's own tests.

## The raid summary went onto hidden result screens (2026-12-31, #485; in game)
- The menu, the master menu and both overlays each hold a `SIGIS_EndMatch`, collapsed (`Visibility` 1) unless a raid has just been finished. `endscreen.lua` put its rows in the first one it found and then held back the mod's own panel, so after leaving a raid neither was seen. Now only one with `IsVisible()` counts; otherwise the panel shows after 8 s (a death's after 2 s).
- After an extraction the overlay's own screen is up but black until PLAY: the login fills it in (YOU ESCAPED, XP, stats) and empties `ScrollBox_Kills` and `ScrollBox_Missions`. Rows added before that are put back, for up to 2 minutes.
- **Never call `LoggedInSuccess` on it from the mod.** Each call pays the raid's XP into the save again (measured). Zer0ardiance's server needs the call to light the screen; with our stand-in the game makes it at PLAY.
- Left alone, the payout is right: a 1 XP raid paid 2 (the x2 escape bonus), half at the menu and half at PLAY.
