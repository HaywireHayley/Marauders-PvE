# Looks: outfits, women's versions, voices

Cosmetics, the women's meshes, hidden outfits and the Blood Raider.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Female outfits, voices, off-limits zone (2026-11-07)
- Pak key: not in Denuvo code. FAES tables are referenced by plain engine code (decrypt block 0x19fcb80, setup 0x19fdde0/0x19fe020), found as image-relative disp32, not rip-relative (tools/profile/rvaref.py). tools/profile/keysample.py read the schedule from a thread inside the routine during a raid load, read-only. backup/keys/pak.key, tools/offline-audit/data/paklist.txt (60657 files). Keep the key local.
- No female assets exist. tools/female/make_female.py copies cooked meshes out and moves every LOD's bind-pose vertices in place (FPositionVertexBuffer: 12, n, 12, n, floats). A-pose, front = +Y. Same topology, weights, UVs, materials. Normals aren't recomputed. Copies live in Meshes/BodieF, HeadF, AccessorieF (same name length, so the name table can be swapped in place). assets/female/list.txt: 41 Bodies + 1 Steam + 40 Heads + 24 vests/rigs = 106. WIDTH/DEPTH/THIGH/BUST_*/SEAT_* are the proportions, last tuned by the user.
- Our pak doesn't load (signature). Instead pve_loose_assets empties FPakPlatformFile.ExcludedNonPakExtensions (TSet at +0x60, Data.Num +0x68) and scripts/mode.ps1 copies the meshes as loose files; online removes them. UE4SS LoadAsset only sees the asset registry, so pve_load calls LoadAsset_Blocking 0x3172480 with a TSoftObjectPtr.
- GC: Lua tables are no GC roots. A preloaded cue was freed and SpawnSoundAtLocation crashed (call [null vtable+0x280] at 0x2efb9de). pve_root sets RootSet on FUObjectItem (chunks 0x58e7538, flags +8). Root anything loaded for later.
- rivals.lua: m.female (CFG.FEMALE 0.5) picks the HeadF/BodieF look; wearVest swaps the worn vest; top-up defenders roll it too. Placed bots stay as they are. Voices: voice.lua + voicelines.lua, 13 sets, one for life, lines from the menu one per frame. Top-ups have voices; placed bots don't.
- Verified: 106 assets built, load, skin and animate; 9 of 19 bots women; 208 lines loaded; female and male lines heard by AudioComponent sampling, not by ear; 4 kills with full corpses. Not looked at closely in good light; shading on reshaped areas keeps the old normals. Native hurt sounds still male if the game plays any on bots: unchecked. Corpses use body mesh from the pawn; not visually checked.
- Off limits: Spaceport basement around AINodeStart_2 (68268,23030,-186), walkable on the navmesh 107 m from an airlock, beside hidden stash and locked door contracts. main.lua OFF_LIMITS, checked in patrol, reachableNear, strafe, rival spawns, and adoption. 18 live bots, 10 samples, none inside. Only this zone is known; other stations may have similar ones. Space_Solo_02 often surveys no stations and rivals then extract at once: not new, not fixed.
- Issue #13 (2026-11-15): five Space_Solo_02 runs, none surveyed "none" (2, 1, 2, 3, 3 stations). The interiors are the
  same every run (Mini Mine, Penal Colony, Rebel Base loaded; Asteroid and Moon Base volumes empty); what changes per run
  is which space-side docking nodes exist (one run: only Node_PenalColony_01 + Node_MiniMine; another: Node_CapitalShip_01 +
  Node_PenalColony_01, with Asteroid/Mini Mine/Rebel Base interiors named but no nodes for them). So "none" needs a run
  whose nodes all lack a named interior and no AI frigate, or a survey that throws (pcall -> "station survey failed").
  Never seen in today's ~10 logs. survey now also logs "[rivals] survey: named interiors: ... | docking nodes: <class> ->
  <name or no name>", so the next "none" shows which side was missing.

## Women's versions of every outfit, player toggle (2026-11-07, later)
- assets/female/list.txt, 112 meshes (113 with the rebuilt Steam body counted by load test): all bodies, heads, vests, rigs and bags, plus the soldiers' one-piece Commando_Skel_01 and Security_Skel_01 (Meshes/ -> MesheF/). tools/female/classify.py lists every skeletal mesh; all 147 share RaiderChar01_Skeleton. Helmets aren't reshaped. Crewman and Traders are NPC models on other skeletons: not covered. Dev_Pirate body and head left out: the body's copy crashed the game on load (not investigated; unused in play).
- Bug fixed: renaming replaced the folder everywhere in the package, breaking Accessories/Mats and physics imports. Now only the package's own name is swapped.
- female.lua: version(mesh, on), dress(actor, on). All bot types go through it (rivals, top-ups, adopted placed bots, spawnBot soldiers) at CFG.FEMALE. Voice follows. F2 / bridge/female_toggle toggles your body, saved in config/female_player.txt; re-applied each update, because changing gear restores native meshes. Lobby re-dresses all MM_PlayerChar_C every 3 s (4 of them exist).
- bridge/t_loadall2.lua loads all with a crash trail, t_me, t_lobby, t_vestmat check the rest. Verified: player swap both ways, vest materials, 13 of 20 bots, corpses. Not verified: soldier outfits on a raid map (loaded only), how your own body looks in first person.

- Final proportions: shoulders width 0.82 at z 150 (0.91 at 135, 0.92 at 158). Locked in by the user 2026-11-07.
- Gear on the lobby character (2026-11-16, issue #29): putting gear on or taking it off on LOADOUT didn't change
  the lobby character until you switched tabs. A tab switch runs SIGIS_InventoryWidget_C OPENED_GearMenu,
  Switch_EquipmentState and RefreshMenuPlayerActor (x4), then MM_PlayerChar_C Refresh_PlayerLookActor /
  PGOS_OnChangedMyEquipment / NEW_PGOS_PlayerLookRefresh (x4, one per lobby character; they take a 104-byte look
  struct). Calling Force_RefreshPlayerLook, RefreshMenuPlayerActor or OPENED_GearMenu alone changed nothing;
  SIGIS_MainOverlay_C:CoreMM_Tab_Pressed(1) (LOADOUT's Which_CoreMenuState) on the page you're already on does it.
  lobbylabel.lua: while the LOADOUT tab isSelected, once a second, the equipped items (StashedItems whose
  MotherItemGUID is a plain slot name, not Stash / pockets / loot / shop / KeyCard / RigSlot*) are compared, and on a
  change it presses LOADOUT that way. Overlay, tab and inventory are kept as paths. Tested by dragging a Brodie
  helmet on and off: "lobby: gear changed, character redressed" each time and the helmet appeared / went at once.
- Vertex explosions on women's outfits (2026-11-20): parts of some female bodies stretched to the floor while the
  character moved (user screenshot: a strip from the arm to the feet). make_female.py's buffers() found vertex buffers
  by their header alone (12, n, 12, n). Skin weights are 4 bone bytes + 4 weight bytes per vertex, so two vertices in a
  row held wholly by bone 12 read 12, 255, 12, 255: a "buffer" of 255 vertices, reshaped as positions. That zeroed every
  third uint32 of ~3 KB of LOD1 weights (bone 12 -> 0, the root at the feet; some weights -> 0). 11 meshes had it:
  Commando_Body (+Blue), Outlaw_Body 01-03, Security_Body (+Army, +Prison), Space_Pirate_Body, Commando_Skel_01,
  Security_Skel_01. buffers() now also requires the floats to look like centimetres (finite, under 2000, no
  subnormals: packed bytes read as floats are subnormal, NaN or huge). Checked over all 113: the 11 false hits gone,
  every real buffer still found; rebuilt Outlaw_Body_Skel_01 differs from the original only inside its two position
  buffers. Checked in the lobby at LOD1 (SetForcedLOD(2)), old and new Outlaw_Body_Skel_01 side by side on two stands:
  the old one hangs a flap from the crotch to the floor, the new one doesn't. Not checked: a character moving in a
  raid. Issue #10 (boarders' legs into spikes) is this bug (the user confirmed it). The release builder remakes the
  meshes and the updater fetches the changed female deps zip (#257), so the next build carries it.
- Clipping through vests and plates (2026-11-20): a lobby screenshot showed the chest coming through a plate in two
  ovals. That stand had a woman's body under a man's plate (my test swapped only the body). Measured over every body
  x vest/plate/rig pair in the bind pose, LOD0: triangles of the gear rasterised to front and back height fields over
  x,z, and a body vertex counts if it sat under the gear on the man and is 3 mm or more through it on the woman (same
  topology, so vertex for vertex). Woman's body + man's gear: 957 of 1032 pairs come through at the bust, up to 3.5 cm
  on the Outlaw + Half_Plate, exactly the screenshot. Woman's body + woman's gear: 35 pairs with more than 3 vertices,
  all single vertices at hems, collars and pauldron rims (worst Baron + M1_Flak_Vest, 14), where the man's gear
  already lets the body show. Nothing to change in make_female.py's shape. The thing to avoid is a woman's body
  with gear that wasn't swapped too. Not measured: poses other than the bind pose, gear over gear (rig over vest).

## Seamless female body (2026-11-07, later)
- User: the body visibly switched to female after each menu click (the lobby pass ran every 3 s after the game's own re-dress). female.lua now post-hooks /Script/Engine.SkinnedMeshComponent:SetSkeletalMesh (native hook): when the owner is MM_PlayerChar_C or PlayerPawn_C, the mesh is replaced by M.version(mesh, playerOn()) inside the same call (re-entry guarded), and R_* fields are kept in step. Applies both ways: with the setting off it enforces the male version. The timed passes stay as a fallback.
- Verified (bridge t_lobbydress.lua, t_pawndress.lua): the lobby character's "PGOS RefreshCrewApperance" and a direct SetSkeletalMesh(male) both leave BodieF on; in a raid head, body, vest and bag stay female after setting the male meshes. Not watched by eye while clicking menus.
- 2026-11-25 (perf audit, luacheck only, NOT tested in game): afterSetMesh (post-hook on every SetSkeletalMesh) caches
  the owner's class name by class address, so the name string is built once per class. To check: women's bodies and
  gear still get their meshes, bot material refits still happen.

## Share of women (2026-11-13)
- Launcher slider "Female enemies and crew" (0-100 %, steps of 5, default 35) writes `config/female_share.txt` (a percent).
  `Rivals.femaleShare()` reads it into `Rivals.CFG.FEMALE` (default 0.35) at init and every 5 s from `R.update`; used for
  rivals, adopted/top-up station guards, director soldiers (main.lua spawnBot) and new crew recruits (hire.lua). People
  already made (hired crew, the saved recruit pool) keep who they are. Your own character stays the separate toggle.

## Boarder corpse legs explode into spikes (seen 2026-11-14, fixed 2026-11-20, #10)
A Rusty Mule boarder killed on your ship (Space_Alpha, MG42) lay with its legs/feet stretched into a fan of black spikes
(skinned mesh blowing up on the ragdoll). Torso, pack and helmet fine. Probably a rival kit's lower-body part on a body
it doesn't fit, or the ragdoll of a pod-spawned body; check rollKit leg pieces vs the female/male body. Bad for footage.
The female skin weight damage found 2026-11-20 ("Vertex explosions on women's outfits"); the user confirmed it is this.

## Your look and voice in raids (2026-11-16, tested; nakama_standin.py write_cosmetics, main.lua applyLoadout)
Tester report: "no voices or cosmetics actually appear to change in raid". The lobby showed the chosen head, body and
voice (cosequipped), but raids always had Raider_Head_Skel_01, Raider_Body_Skel_01 and the English male voice.
- Online, the raid server gets them as it gets the loadout:
  SIGISPlayerController:Server_AwsN_EquippedplayerCosmeticsReturned(FString). Offline nobody calls it, so the
  controller's EquippedHead/Body/Voice stay "". The pawn's ActiveVoice stays "" too, and PlayEmoteVoice falls back
  to enM01 when GetInGameActiveVoice() is empty.
- Shape: a JSON array of {"key": "head"|"body"|"voice", "value": "<row>"}. Passing the stored string as it is
  ({"value":"20"}) put that whole string into EquippedHead. A {"collection",...} storage-list shape and a flat
  object did nothing.
- The call sets EquippedHead/Body/Voice and the pawn's ActiveVoice. It resolves the rows to meshes in the pawn's
  replicated R_FaceMesh / R_BodyMesh (head 20 = Hunter_Head_Red_Skel_01, body 48 = Raider_Body_RedWhite_Skel_01;
  R_HeadMesh stays null). Nothing replicates offline, so the character only changes after pawn:OnRep_SetHead(), which
  applies both.
- The stand-in writes backend/cosmetics.json (gitignored) next to loadout.json, on startup and every save. applyLoadout
  feeds it to the controller right after the loadout, then calls OnRep_SetHead, and logs "cosmetics: [...]".
- Tested: save set to head 20, body 48, voice frF01. The lobby showed the red Hunter head and the red/white body. On
  Space_Charlie, CharacterMesh0 = Hunter_Head_Red_Skel_01, CharacterBody0 = Raider_Body_RedWhite_Skel_01,
  ActiveVoice = frF01. A real F1 (Voice01) sent RunOnServerVoice with DT_VoiceSet_FrenchFemale01. Not watched in third
  person.

## The lobby flashed on every gear change (#233, 2026-11-20; lobbylabel.lua gearTick)
- Report (The Wang, Discord, with a clip): on LOADOUT the menu's panels blinked out and faded back in, sometimes, while
  moving items; after equipping something bought, not on the trader drag. Cause: the mod's own #29 fix. While LOADOUT
  is selected, a change in the equipped set "presses" LOADOUT again (SIGIS_MainOverlay_C:CoreMM_Tab_Pressed(1)) to
  redress the lobby character, and that press starts SIGIS_InventoryWidget_C's Anim_SwitchGearAppear (0.5 s) and
  Anim_RefreshOpenState (0.35 s), which hide the page's panels and fade them in, and the menu camera's switch, which
  fades the 3D backdrop up from dark. Pocket moves and moves into stash boxes don't change the equipped set (pockets are
  excluded, box contents have a GUID container), so it looked intermittent.
- Fix: right after the press, both animations get SetAnimationCurrentTime(anim, GetEndTime()) and the controller's
  PlayerCameraManager:StopCameraFade(), in the same frame. The press (the redress) itself is unchanged.
- Measured with bursts of window captures (PrintWindow ~ every 60 ms) and pixel sums over the panels and the backdrop:
  the press alone took the panels from ~1240 to 171 for 2-3 frames and the backdrop from its 504-1149 range (moving
  smoke) to 178-249; with the fix, a real gear change (Server_MoveItem into and out of "Sec") logged "2 page
  animation(s) skipped, camera fade stopped", panels min 1222, backdrop min 513.
- Learned on the way: UE4SS hooks on SIGIS_MasterMenu_C's Blueprint functions (SwitchToWidget, SwitchToInventory) never
  fire for Blueprint-to-Blueprint calls; IsAnimationPlaying from a tick hook didn't catch these animations either, but
  reading it straight after the press does. Synthetic drags (SetCursorPos + mouse_event) don't move items in the menu;
  Server_MoveItem from bridge/dir_eval.lua does, like a drag.
- Also verified: the helmet off the head (into the empty secondary slot) and back: the character lost it and got it
  back, each with the redress line, panels min 1223 / 1224, backdrop min 495 / 522.
- Not verified: the reporter's exact case by hand (a drag after buying from a trader).

## Hidden outfits: rows 57-60 (#229, 2026-11-20; outfits.lua, debugmenu.lua, stand-in FREE_COSMETICS)
- DT_PlayerAppearance rows 57-60 ("Pirate"/"Mod", cost 1) were left out of "unlock all" as dev placeholders. They're
  real: worn through cosequipped they're two outfits, 57 body + 58 head a long brown coat with a brass mask, 59 + 60 the
  same coat in black with a dark goggled mask (meshes Dev_Pirate_Body_Skel_01 / Dev_Pirate_Head_Skel_01 for 59/60, read
  off your pawn in a raid). Owned (UnlockedCustomisations had them), the Appearance pages still don't list them: they
  aren't in the menu's lists, so unlocking alone can't offer them. Rows 73-83 and 91 don't exist.
- Wearing them: SIGISPlayerController:SetPlayerCosBody(FName) / SetPlayerCosHead(FName) (one NameProperty each, read
  from the UFunction's ChildProperties at +0x50 with tools/offline-audit/kdis.py's reader: UE4SS ForEachProperty fails on
  functions). They PUT cosequipped like an Appearance click, but the lobby character only changes at the next page
  switch, so the selected tab is pressed again (CoreMM_Tab_Pressed with its Which_CoreMenuState).
- F9 in the lobby: "Hidden outfit: wear the brown/black coat" cycles the two. The stand-in owns 57-60 for every account
  (FREE_COSMETICS). Picking any listed look in Appearance changes back.
- The F9 menu was one column of 17 buttons (~1100 px): past the bottom of a 900 or 1080 px window, the last ones
  (ammo picker, this button) couldn't be reached. Over 10 buttons it now uses two columns; help lines over ~58
  characters ran into the second column and were shortened.
- Verified: real F9 clicks in the lobby (1600x900 window) put on each outfit, PUT cosequipped body and head, and showed
  it at once; a Spaceport_01 raid after that wore 59/60 (cosmetics.json -> applyLoadout).
- Not verified: the brown coat in a raid (only the black one was loaded), a woman's body with these rows, the crew
  stands in the lobby wearing them (they're dressed from a donor).

## The Blood Raider, and listing the pak without its key (#228, #230, #231; 2026-11-20; outfits.lua, female.lua)
- **The pak's file list is in memory.** The game keeps its decrypted pak index loaded, so every packed path is plain
  ASCII in its memory, relative to Content (`Characters/MainPlayer/Meshes/Bodies/...`; a `/Game/` prefix finds
  nothing). `tools/offline-audit/paknames.py <pid> Characters/ out.txt` lists them: 4907 under Characters/, no pak key.
  The asset registry route crashed the game (`AssetRegistryImpl:GetAssetsByPath` with a Lua out table: out TArray of
  structs, same family as GetDataTableRowNames).
- **DT_PlayerAppearance rows carry their mesh** (`Cosmetic`, ObjectProperty at +24). `tools/offline-audit/approws.py`
  lists them. Every body and head mesh in the pak has a row (1-72, 84-95), except one:
  `Bodies/Steam/Raider_Body_Blood_Skel_01`, a bloodied Raider suit in a "Steam" folder, which matches row 72 "Nomad Blood
  Head" (cost 0, no unlock stat): a platform reward set, probably. No "Ranger", EA or pre-order meshes exist: the UA looks
  in the game are UA Marine (64-67), UA Medic (70-71) and UA Commander (94-95). The hangar crewman is
  Characters/Crewman (own skeleton, #227); traders Greybeard, Overlord, Rosie, Wolff, Pirate_Trader have their own too.
- **Wearing it:** F9 in the lobby, "Hidden outfit" now cycles brown coat, black coat, Blood Raider. The Blood Raider is
  rows 6 + 72 through the game's setters, and female.lua's `setPlayerSwap` puts the bloodied body over
  Raider_Body_Skel_01 on your own character only (lobby stand with isPlayer, your PlayerPawn_C), the women's copy
  (BodieF/Steam, already built) when F2 is on. In the lobby the SetSkeletalMesh hook does it; in a raid the game puts the
  body on natively (the hook never fires), so `Female.dress` applies the swap too and `playerDue()` is true while a swap
  is set: main.lua's per-update pass does it. Saved in `config/outfit_body.txt`. The swap holds while the controller's
  `EquippedBody`/`EquippedHead` read 6/72; empty values (start-up, before the look loads) count as unchanged (a first try
  switched itself off at start-up). The stand-in owns row 72 for everyone (FREE_COSMETICS).
- Verified: lobby (F9 action run through a director probe), after a restart, and in a Spaceport raid: CharacterBody0 and
  R_BodyMesh (what the corpse wears) both Raider_Body_Blood_Skel_01, head Nomad_Blood_Head. Switching (setters 6/1 and a
  tab press) logged "the Blood Raider is off" and saved none.
- Not verified: a real Appearance click (the setters were called from Lua), the women's version on screen, co-op (the
  hook swaps any PlayerPawn_C wearing row 6 on the host, as female.lua already does for every player pawn).
- Probe pitfalls hit: calling GetFName on an empty SkeletalMesh of a lobby stand crashed the game (check
  GetAddress() ~= 0 first); a bridge `raid` with no god mode ends in death after ~2 minutes in Spaceport (guards), which
  looks like the raid "bouncing" to the lobby.

## First-person mask: what it is, and a toggle for VR (#679, 2026-12-10; tested in game)
- The mask and goggles frame in raids is `PlayerPawn_C.FPSMask`: a StaticMeshComponent, mesh `FPS_Mask_Skel_01`, owner-only
  (`bOnlyOwnerSee`), attached to `CameraFP` at (-2.6, 0, -3.5), yaw -90, scale 0.8. Materials: `plaster_green`,
  `MI_DevGlass_FPS_Mask` (the glass), `plaster`. `SetVisibility(false, false)` hides the frame and nose cup and nothing else.
- Condensation (Discord: the fog sits top-left of the mask whatever the FOV, centred on the nose cup in the stock game):
  it is the glass material, `MI_DevGlass_FPS_Mask` (parent `M_Mask_Glass_MASTER`): Mask Position (0.50, 0.48),
  Mask UV (1.00, 2.17), Mask Radius 0.433, Condensation Tile 1, Wind Intensity/Speed/Weight 0.05/0.10/0.025, texture
  T_Clouds_01. Not looked at further: whether Mask Position is in screen or mesh UV space, and whether the mod's FOV
  (99.8 read in that raid) or the window's aspect moves it. The mod never touches the mask or its material.
- Toggle: features.lua `FP_MASK` (F10 > Features "First-person mask", 1 = shown, 0 = hidden), applied in fov.lua every
  0.5 s per pawn. Tested: 0 -> `FPSMask:IsVisible()` false in a raid; 1 -> true. Not tested under UEVR itself.
