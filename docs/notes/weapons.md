# Weapons, damage and tools

Guns firing offline, damage and armour, recoil, shotguns, 40mm launchers, bullet holes, the blowtorch. References: [../internals/DAMAGE_REFERENCE.md](../internals/DAMAGE_REFERENCE.md), [../internals/RECOIL.md](../internals/RECOIL.md), [../internals/LAUNCHERS.md](../internals/LAUNCHERS.md).

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Player gun fires — FIXED (2026-10-30, session 4)
- Root cause (disassembled from live memory): ServerHandleFiring_Implementation (RVA 0x1896b70) = `if (AmmoInClip() > 0
  && CanFire()) HandleFiring+UseAmmo`. The ammo getter (RVA 0x18875a0): ShipGun → 100; infinite-ammo check → 999; if
  MyPawn's controller is a player controller and MyPawn.EquipmentComp exists → returns the **StackAmount of the SIGIS
  item whose UniqueItemGUID == weapon.UUIDSIGIS** (0 if no such item, or if its item type byte > 1); otherwise
  CurrentAmmoInClip. Bots take the last branch, the player the SIGIS one → 0 → never shot. CanFire (0x187aa60) was fine.
- Fix (PvEDirector `loadGun`): Server_AddItem a weapon row with the gun's UUIDSIGIS into container "Equipment", stack =
  magazine size; R refills both. Firing drains the item stack in step with CurrentAmmoInClip. Verified: 17 shots/1 s held.
- Tools: `pc:SimulateInputKey({KeyName=FName("LeftMouseButton")}, true/false)` presses the trigger from Lua (no
  window focus needed). Original native thunks survive UE4SS hooks in UClass NativeFunctionLookupTable (RaidWeapon
  class +0x220, entries {FName, fn}); `_Validate`/`_Implementation` are vtable +0x660/+0x668 for ServerHandleFiring.
  Capstone disassembly of live code works (scratch dis.py pattern: procmem.read + capstone).
- Weapon hidden fields: +0x6D0 bit 0x04 = bWantsToFire, +0x6DC = weapon state (1 firing); pawn +0x8D4 bit 0x04 = wants to fire.
- Not yet checked: bullet damage on bots from the player's gun (no Server* trace RPC fires for the player in standalone;
  the shot path is native). Test by shooting a soldier.

## Player damage, fire effects, native reload — WORKING (2026-10-30, session 4b; fresh-launch tested)
- **native/pvepatch.dll** (pvepatch.c, built with the build.sh gcc line), loaded by PvEDirector at mod load via
  package.loadlib. Patches 3 role checks in memory (original bytes verified first; report in bridge/patch_out.txt):
  1. FireWeapon (vtable +0x7d0, RVA 0x1884b80) @0x1885c1a `jae` → 6-byte NOP (66 0F 1F 44 00 00): trace guns now
     send ServerTraceFireProjectile even as Authority. Standalone RPCs run Local, so the game's own server half
     (lag compensation, hit areas, damage) runs with the client's real trace. Without it shots never hurt anything.
  2. same for projectile guns (ServerFireProjectile) @0x1885d63 `73 28` → `66 90`.
  3. SimulateWeaponFire (vtable +0x7c0, RVA 0x189a490) @0x189a4a3 `je return` → NOP: it skipped all cosmetics
     (muzzle flash, OnFiringSound, shake, fire anim) for Authority weapons = everything offline. Bots get the real
     effects too now, so the director's bot flash/sound hook is off when this patch reports applied.
  A Lua-side alternative (calling the Server* RPCs with hand-made args) never did damage. A role change can't
  work either: standalone absorbs server RPCs from non-Authority actors.
- Firing needs the SIGIS HUD overlay: UseAmmo (vtable +0x748) refreshes the item's widget; no overlay = crash
  (null getter 0x9f2e80). Director `ensureHud` creates SIGIS_HUDOverlay_C and sets MatchHUD_C.InGameOverlay.
- Gun item: director gives the gun a FRESH UUIDSIGIS + item in "Equipment" (the donor soldier owns an item under the
  gun's original id; it was found instead of creating one, then died with the donor → gun had no item, couldn't
  fire). `keepGunLoaded` re-creates it if it ever vanishes.
- Ammo: EBulletType → row: 0 12Gauge, 1 300, 2 32, 3 45, 4 9mm, 5 10mm, 6 762, 7 54R, 8 556, 9 40mm, 10 Flare,
  11 FlameFuel, 12 Dart (row AmmoType byte at +0x1C0, ItemType +0x8 = 18 for ammo; read from the
  SIGIS_ExampleItemData RowMap). Director puts START_MAGS (4) magazines in PocketLeft (stacks of 60). The native
  reload (R, or automatic when empty) pulls from them into the gun item; loot from bodies (LootCon) works too.
  The old R refill hack is gone.
- Verified from a clean launch: 3/3 patches, HUD created, M712 + 2 stacks 10mm, fire drains the gun item, R moved
  10 rounds pocket → gun, soldier 80 → 58 HP, Muzzle_Flash_Small spawned. Gunshot audio not confirmed by ear yet.
- Testing from the bridge: `pc:SimulateInputKey({KeyName=FName("LeftMouseButton"|"R")}, true/false)`; after a
  bridge `raid` load call WidgetBlueprintLibrary:SetInputMode_GameOnly(pc) first (cursor/UI mode eats the input).
  scripts/gbase.py reads the module base from UE4SS.log (it moves between launches).

## Recoil, bullet impacts, gore (2026-10-31)
- **Recoil (fixed, pvepatch "Weapon recoil ammo gate")**: gun configs are fine (Bren VerticalRecoil 2.25, H +-0.75).
  The per-tick recoil (0x189f890, ARaidWeapon) needs weapon +0x26c > 0, the client's copy of the clip count, which
  is only written when Role < Authority (0x188c27f in the fire loop, 0x189c100 in StartFire; don't un-gate those:
  they then call the Server* RPCs, which run locally standalone). NOP of that `jle` -> verified: one ADS shot raised
  the aim 2.2 deg. By design the aim kick (pawn vtable +0x748 pitch / +0x740 yaw) only applies while
  bIsTargeting (pawn +0x9e8, ADS); hip fire only gets the control-rig arm shake (rc_FPS_AnimBP Recoil_*, which
  worked all along, camera wobble ~0.1 deg). The base FireWeapon (0x1884b80, all Weapon_Master guns) never touches
  currentRecoil/currentBulletSpread (+0x84c/+0x854): those are only used by subclass FireWeapons 0x1885ee0/0x18868b0.
- **Per-gun recoil scale (2026-11-24, #371, NOT tested in game)**: recoil.lua scales the held gun's
  WeaponConfig.VerticalRecoil (the per-burst climb cap, per spork) by fire rate: automatic Rifle_ classes faster than
  REF_INTERVAL 0.12 s get interval/0.12 (min MIN_SCALE 0.55; PPSh/MAC-10 0.72, Klobb 0.63, Uzi/Mat-49/M16 0.83), x
  RECOIL_MULT for all guns (settings tab "Recoil"). HorizontalRecoil and TimeBetweenShots are guessed property names;
  not verified that a write to the instance's WeaponConfig struct changes the climb (look for "recoil:" lines in the log).
  Superseded 2026-11-25: the scaling now happens on the kick recoil.lua adds, see "Merged over build 36" below.
- **ADS recoil setting (2026-11-24, #453, NOT tested in game)**: since the aim kick from VerticalRecoil/HorizontalRecoil
  only applies while bIsTargeting (above), hip "recoil" is the arm shake and VerticalRecoil is effectively the ADS
  recoil. Added RECOIL_ADS_MULT (Recoil tab) multiplied into the same scale, plus a one-time per-class log line
  "recoil fields:" of guessed WeaponConfig names (VerticalRecoilADS, RecoilRecovery... property reads only). Not
  determined: whether an ADS-only field is read, and whether the per-burst cap or the per-shot kick feels off.
- **Why recoil 0 still kicked (2026-11-25, #453, read from the game in the lobby):** the vertical recoil getter 0x188a260
  = WeaponConfig.VerticalRecoil (weapon +0x4c0) + MuzzleSlot (+0x8f8) and StockSlot (+0x920) attachments'
  VerticalRecoilAdjustment (RaidWeaponAttachment +0x234; HorizontalRecoilAdjustmentMin/Max +0x238/+0x23c). WeaponConfig
  @0x410: RecoilBlendSpeed +0xac, VerticalRecoil +0xb0, VerticalRecoilADS +0xb4, HorizontalRecoilMin/Max +0xb8/+0xbc,
  RecoilRecoveryDelay/Rate +0xcc/+0xd0; the per-tick 0x189f890 reads +0x4bc (blend) and +0x4e0 (recovery). recoil.lua
  scaled only VerticalRecoil, and wrote "HorizontalRecoil", which doesn't exist. Also checked: `local cfg =
  gun.WeaponConfig` is a live reference in UE4SS (a write through it reads back from a fresh gun.WeaponConfig; tested on
  Default__RaidWeapon, restored). Now the total (own + attachments) is scaled, horizontal through Min/Max. The hip
  arm-shake animation is still untouched. NOT tested on a held gun (no raid this session).

- **Bullet impacts (fixed, pvepatch "Bullet impact effects")**: FireWeapon calls the client hit simulation
  0x18a1c70, which starts `GetNetMode() == 3 (NM_Client)` else return: impact FX, hit reacts (OnProxyHitReact
  event via 0x18d4900) and the pooled impacts (RaidPlayerController.PooledImpactActors, 150, taken by 0x1832420)
  never ran offline. Verified: 9 shots into the floor = 9 pool actors in use with particle, sound and decal set.
  Projectile guns (TraceFireWeapon false) skip 0x18a1c70 (FireWeapon 0x1885b57 jumps to the projectile branch); their
  hits go RaidProjectile OnRealImpact/OnRealAnyHit -> 0x189bc80, same NM_Client gate: pvepatch "Projectile impact
  effects" (0x189bcbc). Every gun seen so far is a trace gun (Sten, M1 Para, MG42, Bren, 1911, M712).
  M712 verified 14:06 (13/13 patches): scoped shot raised aim ~2.5 deg, 3 shots = 3 pooled impacts, impact actors
  BasePoolHitEffect_C at the hit point with PS_BulletHit_Concrete, VfxComp active right after the shot. Their
  DecalComp is nil, so bullet-hole decals are unconfirmed. Not watched on screen (an overlay masked screenshots).
  Later found missing and added by the mod: see "Bullet holes (2026-11-18)" at the end.
- **Gore (as designed, not an offline bug)**: Mulit_Dismember_Implementation (0x180c4b0) only calls the BP
  DismemberEvent; BotPawn_C AddComponent's a BP_C_SimpleGoreSystem_C (SkeletalMesh = CharacterMesh0, e.g. bone
  lowerarm_l). Its bytecode (all 4 functions) spawns a BP_ChunkActor (generic static Mesh_Hand/Arm/Leg/Foot), blood
  emitters and a decal, and never calls HideBoneByName/BreakConstraint: the limb stays on the model. Fix idea: on
  DismemberEvent hide BrokenBone on the bot mesh, and on the death body's pose meshes after the director's body setup.
- Tools (scratchpad, rebuild if gone): scan.py (all instructions using a displacement), calls.py (numpy rel32
  callers), xref.py (vtable pointers), bpscan.py / bpfns.py (UFunctions a BP function's bytecode calls: Script
  TArray at UFunction +0x60, names via the object dump's [n:] FName indices), wpatch.py (test-write code bytes).
- Recurring crash, NOT caused by these probes (seen 3x, once with no test hooks): AV reading 0xffffffffffffffff in
  UE4SS (+0x4bddae <- +0x380bb0 <- +0x37f6fe <- +0x87b9d0, Lua call path) during/after fights, ~1-10 min into a raid.
  FIXED, see "Dead-bot crash" below.

## Bot-on-bot damage, armour, aiming walk speed, your gunner's arc (2026-11-08, pvepatch.c + main.lua + rivals.lua)
- Measured (bridge/t_bothit.lua = health drop between a bot's shots on its MyEnemy, t_phit.lua = the same on you with god
  mode off and 5000 hp): bots hit YOU for the gun's full damage (20 / 30 flat), bots hit BOTS for ~1/6 (Mac-10 24 -> 3.3
  x13 in a row, Grease Gun 25 -> 4.2 x12). Client_WeaponHit, PawnTakenDamage, ReceiveAny/PointDamage never fire offline.
- Why (disassembly, scratchpad vt.py / scan9f0.py): the character damage function 0x181a8a0 (health -= at 0x181baf4) first
  calls the game mode's ModifyDamage (vtable +0x940 = 0x17e1870), then armour. ModifyDamage zeroes a hit CanDealDamage
  (+0x950) refuses and x DamageSelfScale (0x4fc, 0.3) when the instigator controller's PlayerState == the victim pawn's.
  Bots have no PlayerState: bot on bot is null == null, so every bullet counted as self-damage.
- Armour (same function): per hit zone (hit capsule's AreaHitType +0x460), damage = clamp(damage - armour, 0, damage) for
  the equipped helmet (head, then x HeadDamageMulitplier 3.5 bots / 3.25 you) or chest piece (body); legs x
  LegDamageMulitplier 0.5, no armour. The armour amount is the item's ARaidArmourActor.ArmourDamageMitagation (+0x228;
  +0x22c concussion for blast damage, 0x181f570). FLAT, not a share: M1FlakVest 7, Helmet_Brodie 7 (CDO values). So 24 x
  0.3 = 7.2 minus a ~4 vest = 3.3. Applies to every shooter, bots included. EquipmentComp.EquipmentIDs reads empty on every
  pawn (the lookup 0x8fd2c0 goes by slot name elsewhere); TMap ForEach fails from Lua.
- Fix (pvepatch.c selfScaleFix, "Bot-on-bot self-damage scale @ +0x17e194a"): cmp rbx,rdi ; jne -> call to a stub near
  the game: same AND non-null PlayerState returns to the mulss, else skips it. Your own self-damage keeps 0.3.
  After (Space_Charlie, Colony Cruiser): a 30-damage gun at 0 m hit a soldier 19.0 x4 (30 - 11 armour), both crewmates
  died in the fight, soldiers 21 -> 19. The interim Lua x6 scaling (scaleBotHits) is gone: it scaled after armour.
- Armour health bonus removed: rival and crew bodies got BASE_HP + HELMET_HP 15 + CHEST_HP 45 ("armour isn't simulated on
  bots"), but their kit goes through the game's kit step (equipKit -> pve_roll_kit -> 0x17cae70) and the armour works.
  Measured with the patch on (bridge/t_vict.lua, hits between a bot's shots on its MyEnemy, Rebel Base): a 160 hp rival
  (helmet + chest bonus) took 14 from 24 x11, 11 / 21, 8 / 18 (chest ~10 a hit); a 115 hp one (helmet only) took 28 / 28
  x5 on the body. Now rivals' maxHp = BASE_HP 100, your crew 100 + HP_PER_LEVEL 10 per level above 1 (in game: level 3
  crew 120 hp, no errors). Rival bodies' 100 not seen in game (none near). A hand-made ApplyPointDamage on a hit capsule
  (bridge/t_ptdmg.lua) crashed the game (access violation 0x38, under UE4SS): don't use it as is.
- Aiming walk (t_fightmove.lua): the game runs an aiming bot at MaxWalkSpeed x 0.5 forward, x 0.5 x MaxMoveBackAndStrafeSpeed
  sideways (TargetingSpeedModifier reads 1.0 on bots, so it isn't that field). Fights were walked at 75-95 and strafed at
  114-143 (you walk 280). animate() now divides MaxWalkSpeed by AIM_SLOWDOWN 0.5 while targeting, standing, not running
  (crouch untouched); profile strafe caps up (rival .9, boss .85, guard .8, soldier .75). After: 226-343 moving, 257-309
  strafing, anim 1.4-2.2x.
- Your crew gunner's arc: rivals.lua GUNNER_ARC 120 deg either side of the nose (rivals stay TURRET_ARC 60); fireTurrets
  takes c.arc, R.gunnerFire passes it. F3 Ship guns "Your gunner's arc". bridge/t_turarc.lua: barrels follow a written
  Yaw_Delayed past their TurretMin/MaxYaw (60): rocket artillery reached 120 / 139 / -120 / -140. NOT seen in a helm fight.
- A launch from the menu by bridge (t_play + t_launch) right after the user's own raid crashed in UE4SS Lua during Space_Beta's
  load (EXCEPTION_ACCESS_VIOLATION 0xffff..., RaidGame+0x1a605d0 from a Lua call); the relaunch was fine. Cause not found.

- Gunner callouts (2026-11-16, issue #52): fireTurrets leaves the reason in c.held ("range" or "arc") when no turret
  of the hull can bear on the target at all (any turret in arc, reloading, swinging or pitching = nil). crew.lua
  heldCall: after HELD_SAY (3) s on the same target and reason, the gunner says it once: "<name>: the <target> is too
  far, close in" / "<name>: can't swing onto the <target>, turn us toward it". Tested on Space_Solo_01 at a flak node:
  11000 away facing it -> the range line; 5000 away facing away -> the arc line, each a few seconds after "engaging".
- Sniping station turrets (2026-11-16, issue #47, Hayley's option 2): CFG.TURRET_RANGE_STATION = 13500 (the node
  turrets' FireDistance). gunnerFire sets gun.reach for a target whose class has "NodeTurret" in its name, and
  fireTurrets uses max(type range, reach); ship-to-ship ranges (TURRET_TYPES) are unchanged, so rival duels behave as
  before. Tested on Space_Solo_01, starter hull 12000 from a Flak_NodeTurret facing it: "Noor: engaging the turret",
  150 -> 21 -> dying in ~15 s (the shells do carry that far). Two earlier test crashes (UE4SS, read of
  0xffffffffffffffff) were the bridge probe reading the turret after the gunner destroyed it: probe by path
  (StaticFindObject) and stop at bIsDying.

## Player shots: no hit zones on the mod's soldiers (issue 123; pvepatch.c pve_hit_capsule, hitzones.lua, ai.lua tuneBody)
- Reported: every STG44 hit on a BotPawn_C or BotPawnMilitary_C did a flat 34, helmet or not, head or not.
- Confirmed in game (Space_Solo_01): STG44 head shot on a helmeted BotPawnMilitary_C = 34.0; Mat 49, 10 hands-on hits
  anywhere on one = 22.0 each (the gun's flat damage).
- Cause: the damage function reads the hit capsule's AreaHitType (see "Bot-on-bot damage" above). PlayerPawn_C and the
  map's own node bots (GOAPNodeBot_Raider_C) have 17 RaidHitCapsuleComponents (head/neck 1, body 2, left arm 3, right arm 4,
  left leg 5, right leg 6). The pawns the mod spawns (BotPawn_C, BotPawnGuard_C, BotPawnMilitary_C: soldiers, guards,
  rivals, crew) have none, and their body mesh blocks channels 3 (Visibility) and 15, which the player's and node bots'
  meshes ignore so a trace reaches the capsules. So the bullet stops on the mesh with no zone: raw damage.
- Player capsules (measured): query only, object type Pawn, block only channels 3 and 9-15, attached to the mesh at the
  bone of the same name with an offset. Table (socket, area, radius, half height, rel. location, rel. rotation):
  head 1 10/14 (2.9,0.5,0) (90,-355,-695); neck_01 1 7/8.8 (6.1,-0.3,0) (90,0,0); spine_03 2 13/20 (18.8,-5.9,0.4) (0,10,0);
  spine_02 2 15.7/23.7 (9,-2.2,1.1) (39,91,93); pelvis 2 13/19.1 (-2.3,-1.1,0) (0,10,0); upperarm_r 4 6.5/16 (-16.2,0.3,-0.8)
  (81,-1,-6); lowerarm_r 4 5.7/16 (-14.5,-0.4,0.2) (86,-160,-163); Hand_R 4 4.9/7.9 (-6.2,0.7,1.6) (88,-24,-25);
  upperarm_l 3 6.5/16 (16.5,-0.3,0.6) (81,-1,-6); lowerarm_l 3 5.7/16 (15.1,0,-0.4) (85,-16,-15); hand_l 3 4.9/7.9
  (5.6,-0.6,-1.7) (88,-24,-22); thigh_r 6 8.8/23.1 (23.8,-0.2,-0.7) (90,-46,-54); calf_r 6 7.9/22.4 (21.5,2.4,0.1)
  (88,-171,-170); Foot_R 6 4.9/13.5 (6.7,-7,0.7) (86,82,166); thigh_l/calf_l/foot_l 5 as the right side with x negated
  (-24.1,0.4,0.6) (-21.6,-2.6,0.7) (-6.6,6.6,-0.4). BotPawn* meshes carry every bone named here.
  Mesh responses to channels 0-17: player 220022020222222022, node bot 220022020222222020, BotPawn* 220222020222222222.
- Fix: AI.tuneBody (every director bot passes through it once) calls hitzones.ensure, which calls pvepatch.dll's
  pve_hit_capsule once per capsule, then sets the body mesh to ignore channels 3 and 15. pve_hit_capsule does what the
  engine does for a component added at run time, all through ProcessEvent (vtable +0x218) with hand-built parameter blocks:
  AddComponentByClass deferred (Class @0, bManual @8, FTransform @0x10, bDeferred @0x40, return @0x48), SetupAttachment by
  writing AttachParent (+0xc0) and AttachSocketName (+0xc8), AreaHitType (+0x460, 1 byte), SetCapsuleSize and the
  collision setters, then FinishAddComponent (Component @0, bManual @8, FTransform @0x10) with the offset from the bone,
  which registers it; OnRegister attaches it to the socket. Layouts were read from the UFunctions' property chains in
  memory (UStruct.ChildProperties +0x50, FProperty.Next +0x20, Offset_Internal +0x4c, ElementSize +0x3c): UE4SS's
  ForEachProperty fails here. Bots that already have capsules (node bots) are left alone.
- Measured with the fix (Space_Solo_01, Mat 49 on a BotPawnMilitary_C): head 80.5 (23 x 3.5), body 23, legs 11.5 (x 0.5);
  the same gun on one without zones did 22 anywhere. STG44 body hits 34 on both. Bodies of zoned soldiers loot normally.
  Not yet seen through AI.tuneBody on a director soldier at a station (the tests called hitzones.ensure from the bridge).
- Why not from Lua (tried, failed): AddComponentByClass from Lua leaves the component unregistered (UActorComponent flags at
  +0x88 read 0; a registered one with physics reads 0x07), whatever bDeferredFinish says; FinishAddComponent from Lua
  registers it, but a capsule attached before that never follows its bone (the body stays where it was registered), and
  K2_DestroyComponent / AddComponentByClass(bManualAttachment false) from Lua crashed inside UE4SS twice.
- Testing traps: bots spawned with the bridge `bot` verb aren't the director's: it hides their mesh and unpossesses them
  (floating guns); loading a renamed test copy of pvepatch.dll re-points the bot-death hook to that copy, so no body can be
  looted until a restart; ShootingRangeGameMode (bridge `raid`, F9 test raid) applies no damage to bots at all; a FindAllOf
  every frame from a bridge hook took the game to 5 fps.
- More bridge notes: test in Space_Solo_01 (F9 "Give me the STG44"). An AI-controlled bot moved with K2_SetActorLocation is put back: UnPossess it
  first. SimulateInputKey fires only while the game window has focus, and setting CurrentAmmoInClip by hand left the gun
  refusing to fire (CurrentAmmo read -30). KismetSystemLibrary:LineTraceSingle's bool works from Lua (start the trace in
  front of the camera, the ignore list didn't seem to apply); its hit result doesn't come back.
- Not looked at: Liberator pellets doing no damage (the multi-pellet path, 0x18a1990).

## Your shots at bots: armour, shotguns, meshes (2026-11-18; botdamage.lua, issue #123 follow up to the hit zones)

- Shotgun range falloff (2026-11-27, #556): each pellet's damage is 100 % up to 15 m, falls linearly to 30 % at 40 m, and stays 30 % beyond (botdamage.lua FALL_NEAR/FALL_FAR/FALL_MIN, applied before armour). The numbers are a balance choice, not the game's. Before this, a pellet at 49 m hit as hard as one at 5 m. Bot pellets are untouched: they use the game's own native pellet trace. Checked with luacheck only, NOT tested in game.
- Every number below, and the full per piece tables (all 24 vests, all 30 helmets, damage per zone, base damage per gun, shotgun volleys, how it was measured, what is still unknown), is in docs/internals/DAMAGE_REFERENCE.md at the repo root. Update that file when a rating or a base damage changes.
- hitzones.lua gives a bot the player's capsules, so the game's damage function reads a zone. Three things were still missing on a bot, and botdamage.lua does them. main.lua requires it, passes it the raid's bots and calls `BotDamage.frame(ticker)` every frame after the aim section (profiler section "damage"). CFG.PLAYER_DAMAGE = false turns all of it off and leaves the game's flat damage.
- Armour. The function takes the victim's armour rating off each hit, flat, before the zone multiplier: ((shot damage minus armour) x projectiles) x limb multiplier. A bot has no armour items, only a helmet mesh (component "Helemt") and a vest mesh ("ChestSlot"), so every hit did the full damage. The game's own rifle damage cannot be changed from Lua, so a hit that did exactly a known gun's base damage times 4, 3.5 or 1 (tolerance 0.03) gets min(rating, base) x that multiplier handed back as health. Head is 3.5 on soldiers and raiders, 4.0 was seen on guards. A hit times 0.5 (a leg) is never refunded, see the zones below.
- Ratings were measured, not taken from guides (2026-11-18, test install). A raider dummy wearing ONE piece (dressed through the game's kit step, pve_roll_kit), 100000 health, 5 m ahead, shot with the STG44 (34 a hit) with the view locked on the part under test; only hits whose line trace met that zone counted, 5 per zone. Vest rating = 34 minus the torso damage; helmet rating = 34 minus the head damage divided by 3.5. Every set of 5 hits was identical and every rating came out a whole number. All 24 vests and 30 helmets in the item table were measured, and the table in botdamage.lua names each by the mesh it puts on (the row it comes from is the comment). A mesh that is not listed is matched by the longest listed name inside it, else counted as 0 and logged once. Vests: 13 (BAHeavyVest, Full Panzer chest and rig), 12 (Full Sherman, Heavy Pilot), 11 (Panzer, Sherman), 10 (CE Full Plate, Full Plate, Pilot Armour), 9 (CE Plate, Half Plate, Plate Rig), 8 (BA Flak, Mk3 Flak), 7 (M1 and M2 Flak), 6 (Leather Jerkin), 5 (Pouch Rig). Helmets run from 14 (Warden Riot) and 13 (Custom PSH) down to 3 (Cloth Cap). The community guide numbers this replaces were 9 for Panzer and 11 for Full Panzer (measured 11 and 13); Heavy Stahlhelm 12 and Security Helmet 7 matched. The raw test output (rows, hits, meshes) is the file armour_test.txt of the test install, not in the repo.
- Zones, measured the same way. A vest covers the torso and the arms (arm damage equalled torso damage for every vest). A helmet covers only the head. Nothing covers the legs: a leg hit did the same damage whatever was worn, so no armour is handed back for legs and pellets that hit a leg are not reduced. On these raider dummies a leg hit did 8.5 of 34 (x0.25), while the value dump lists LegDamageMulitplier 0.5 for BotPawn_C and the player pawn; ZONE in botdamage.lua still uses 0.5 for pellets and was not re-measured on soldiers. A bare head took 416.5 on every hit (34 x 3.5 x 3.5), so a head with no helmet seems to take the head multiplier twice, which makes an unarmoured headshot a one shot kill; a helmeted head takes it once (the only reading that gives whole ratings). An earlier run showed 119 (34 x 3.5) on some bare head hits; not explained.
- Base damage is per weapon class (BASE_DAMAGE), read off logged hits in testing, with a family match for variants of a gun (Thompson, Sterling, MG42, 1911, M712). A wrong or missing base means no refund, never a wrong one, because a refund needs the hit to be exactly base x a zone multiplier. A rifle or pistol with no base logs one line with its first hit. Shotguns, launchers, flares and melee are not refunded by this path. The F9 "Dump game values" run (192 rows, 2026-11-18) holds no damage, recoil, spread or pellet property for any gun, only fire rate, stamina, durability, ADS and ammo, so it cannot replace this table. Heavy MG42 and Heavy Thompson still use their base gun's number.
- Only a hit within 0.5 s of your gun's clip dropping is refunded, so damage from a crewmate or another bot is not. In the test logs 1278 of 1609 hits landed within 0.2 s of the shot.
- Not covered: a hit that killed the bot is not refunded (the death has run). Pistols and some SMGs lose damage with range, so a far hit is below base and gets no refund (SPP1: 32 at 127 to 616 cm, 22 at 1635 cm). The real fix is to read the hit zone from the damage function.
- Shotguns. Offline a shotgun's own pellets never reach the damage function (Liberator: 8 shots, 0 hits). Each shot (the clip dropping, up to 2 volleys a frame) fires 10 pellets of 18 from botdamage.lua: a line trace from 150 cm in front of the camera inside a cone, each hit dealt with GameplayStatics.ApplyDamage using the base DamageType class, with the armour taken off and the zone multiplier applied in the script (ApplyDamage carries no zone). The vest rating applies to the body and arms and the helmet to the head, as measured; legs get none. ApplyDamage was the one way of three that lowered health; point damage with and without a component both errored. A pellet that hits a mesh and not a capsule does 18 flat.
- Shotgun check, 2026-11-18: a Liberator fired at raider dummies 5 m away. The game's own part did 0.0 to them, so the pellets here are the only damage. On a bare torso a volley took 126 to 180 (7 to 10 pellets of 18), and in a Pouch Rig (rating 5) 91 to 130 (7 to 10 pellets of 13), so armour comes off each pellet as designed. The test's own per shot sums were mixed up with its health resets and are not used. The real pellet count and damage cannot be read this way; 10 x 18 is still the Guilds 1.0 notes.
- The cone half angles are guesses: Trench gun 2.0, Liberator 3.0, Sawed off 4.5, Jackhammer 3.0, Long double 1.5, Terminator 3.0, anything else 3.0 degrees. The weapon's own spread properties were looked for and not found. Not checked: if the game's own pellets ever do land now that bots have capsules, a shot would count twice.
- The throw. A volley throws the bots it hits: 900 cm/s base (x1.15 Terminator; the sawed off's x1.25 only for a dead or ragdolled bot, a live one gets the plain throw), scaled by the share of pellets that hit and falling to nothing at 1000 cm, over 14 steps 0.12 s apart. A ragdolled or dead bot gets the velocity on all bodies below the pelvis, a live one a nudge (30% sideways, 120 up, once). The numbers are a stand in: the exe has FireImpulse, DamageImpulse and bHasKnockback strings, but the properties read back empty.
- Meshes. A bot's helmet, vest and backpack are skeletal meshes of their own, and they block the weapon traces like the body does. hitzones.lua frees only the body mesh, on channels 3 and 15, so a bullet that met a helmet first, or a trace on another channel (projectile guns use 9 to 14), stopped on a mesh and did the flat damage: a guard in a Security helmet took 34 and 136 from the same shot. Once a bot has its capsules, every skeletal and static mesh on it ignores the channels the capsules block (3 and 9 to 15). Three bots a second at most; a bot that has no capsules after 5 looks is left alone.
- Raw findings, kept because they are odd. Bare head, STG44: 416.5 a hit, which is 34 x 3.5 x 3.5, so the head multiplier is applied twice when no helmet is worn (an earlier run mixed in 119, which is 34 x 3.5, never explained). A helmeted head applies it once, the only reading that gives whole number ratings. It may be deliberate (so an unarmoured headshot always kills) or a bug on our side. Bare leg: 8.5 of 34 on the raider dummies (x0.25), and every one of the 54 pieces left it at 8.5. Bare arm and bare torso: 34. Vest rating = 34 minus the torso damage (arm damage was identical); helmet rating = 34 minus the head damage divided by 3.5; arm and leg damage under a helmet matched the bare values.
- Rating tiers. Vests: 13 BAHeavyVest, FullPanzerChest, FullPanzerRig; 12 the Full Sherman pair and HeavyPilotArmourChest; 11 Panzer and Sherman chests and rigs; 10 CEFullPlate, FullPlateChest, PilotArmourChest; 9 CEPlate, HalfPlateChest, PlateRig; 8 BAFlakVest and the Mk3 flak pair; 7 M1 flak chest and rig, M2 flak chest; 6 LeatherJerkinChest; 5 PouchRig. Helmets run from 3 (Cloth Cap) to 14 (Warden Riot Helmet); the full list by mesh is in the VESTS and HELMETS tables of botdamage.lua and in docs/internals/DAMAGE_REFERENCE.md.
- How a bot's rating is found. The helmet is the skeletal mesh component named "Helemt" and the vest the one named "ChestSlot" (the game's own spelling). The mesh asset name is looked up in the exact tables, then by the longest listed name contained in it, else the piece is rated 0 and one line is logged. Some meshes carry a doubled name (Full_Plate_Skel_01_Full_Plate_Skel_01); the tables hold them as the game reports them. The result is cached per bot (e.armour).
- Health and head multipliers from the value dump: you 100 HP with head 3.25; BotPawn_C 80 HP, head 3.5; BotPawnMilitary_C 200 HP, head 3.5; guards 200 HP and head 4.0 (from logs, not the dump). Rival and crew bodies get 100 HP (crew plus 10 a level) from rivals.lua. The refund accepts 4, 3.5 and 1 as the multiplier because of the guards.
- What the value dump holds. The F9 dump of 192 rows is complete: fire rate, stamina, durability, ADS and ammo values per item, and attachment adjustments (all zero except two). It holds NO damage, recoil, spread or pellet property for any gun, which is why base damage comes from logged hits and the patch notes. The Terminator shotgun failed to spawn for the dump.
- The test method, so it can be repeated. An F9 test spawned a hidden GOAPNodeBot_Raider_C and dressed it with one item through pve_roll_kit(bot, itemTable, gun, pistol, helmet, armour, bag); 100000 health put back after every hit; hit capsules from hitzones.ensure; its AI and ticks off; the next dummy built 3 m to the side while the current one was shot, then swapped in. The view was locked onto the part under test (FindLookAtRotation and SetControlRotation, run before and after the game's frame, which removes recoil), only hits whose line trace met the wanted zone counted, 5 per zone, median kept. Every other AI was killed at the start and every 5 s. Bottomless mags were on and the STG44 was in slot 1, the Liberator in slot 2. A no shooting pass first read every piece's helmet and vest mesh off the dressed dummy. Each set of 5 hits came out identical. The test code lived only in a test install and is not in the repo.
- Still unknown: why a bare head takes the multiplier twice; the soldier's leg multiplier (0.5 in the dump, 0.25 on the raider dummies); the guard head multiplier from the dump; each shotgun's real pellet count, damage and spread (10 x 18 is from the Guilds 1.0 notes for all of them); range falloff for guns other than the SPP1; base damage of the Heavy MG42 and Heavy Thompson (they use their base gun's family number); explosions, fire and melee against armour. This code has not run in game on build 8 yet.
- Tested: the ratings, the zone coverage and the shotgun armour above were measured in game on a test install of an earlier build with the same logic as this file. This file is that logic without the test code, rebuilt on build 8's modules, and has passed scripts/luacheck.py and a stubbed load only. Not yet run in game on build 8: the first things to look at are a rifle hit on a helmeted soldier (the refund), shotguns counting twice, looting a body, and a helmet shot doing zone damage.
- Left out on purpose (a second pass): launchers and grenades (the 40mm shell explodes at the muzzle offline), mines, melee, shields, the blow torch, the fire extinguisher, and damage to the player from bots.
- 2026-11-25 (perf audit, luacheck only, NOT tested in game): B.frame caches the gun's class name by weapon address
  (was GetClass():GetFName():ToString() every frame), skips the Health read for parked bots unless you just fired
  (dmgH cleared so a stale value can't feed a refund), and calls launchers.frame through a hoisted function instead of
  a new closure each frame. To check: shotgun pellets/refunds and launcher blasts unchanged.

## Blowtorch locks: the vault door could not be opened (2026-11-18; blowtorch.lua, BLOWTORCH.md; reported on Discord, no issue)
- Symptom: the vault door says "F requires blowtorch"; firing the torch at its three metal pieces (top, middle, bottom lock)
  changes nothing. The torch does hurt soldiers.
- Cause (decompiled with tools/offline-audit/kdis.py, live logs from a test raid): `Base_BlowTorch_C` only plays flame, light and
  sound; its damage is native (`RaidWeapon_Tool`). `Door_BlowTorch_C` has no damage code: three `RaidLockVolumeComponent` boxes
  (`RaidLockVolume_Top / _Middle / _Bottom`, native Health 300, hidden, about 14 x 7 x 11 cm either side of the middle, 60 cm
  apart in a column) and the event `LockDamaged(LockName, HealthPercent)`, which the native weapon code is meant to call. Offline
  nothing reaches the boxes: no health change, no `LockDamaged`. When a lock reaches 0 the door waits `Delay(10)`, scales the
  latch down (about 5 s), and after the last latch the vault door opens.
- Fix: `blowtorch.lua` (`frame(pc)` from the director's per-frame section). While the torch fires (`BurstCounter` above 0), every
  0.1 s, on each door near you the lock whose box middle is nearest your aim line (camera, up to 3 m, within 30 cm) loses
  50 health a second of 300, and the door is told with its own `LockDamaged(FName, share 0 to 1)`. When a door's three locks are at 0
  it sets `bIsUnlocked`, which the "F requires blowtorch" prompt checks. State is `raid.torch`, new each raid. The boxes are looked
  for every 10 s while firing only.
- Also: the Blowtorch is in the F9 gun list (`debuggive.lua`, 250 charge), so it can be spawned for testing.
- Mistakes on the way: testing points along the aim against the boxes burned all three locks at once (the box test counted the
  camera as inside all three), so the nearest line to the aim is used. The door takes the share as 0 to 1 (it stored 0.9667 for
  290 of 300). The latch's fall starting exactly 10 s after its lock hits 0 is the door's own Delay, not lag.
- Verified (the test copy of this logic, 2026-11-18): the three locks burned one at a time, only the aimed one glowing and falling;
  the latches fell 10 s after each lock reached 0; `Door_OpenClose01` finished about 1 s after the last latch (the vault door
  opened). blowtorch.lua itself: [fill in after the test run].
- Not done: explosive barrels and gas cans. Their Blueprint (`00_UA_Exploder_Base`) only takes damage from a flamethrower or fire
  grenade area (`ReceiveAnyDamage`), from explosion damage as a radial hit (`ReceiveRadialDamage`), or from `GenTakenDamage(Amount)`,
  which looks like what a gun's hit calls. A plain damage hit and an explosion-type hit sent to a gas can (10 health) and a barrel
  (42) changed nothing. It is not known that the real torch sets them off, so they are left alone; if it does, calling
  `GenTakenDamage` from the burn loop is the likely fix (separate change). The decompiled flow is drawn in BLOWTORCH.md.
- 2026-11-23 (#374, reported not burning on build 24): not traced to a cause from code (the repair code runs after
  burn() and can't stop it). One weak spot fixed: findVolumes kept only the first 24 lock volumes in FindAllOf order,
  before the 15 m check, so on a map with more than 8 lock doors yours could be missing. Now keeps all. NOT tested in game.
- 2026-11-24 (#374, fuel and the storage crate): players measured over 100 fuel a lock; live, a whole vault was about 90.
  Fuel rate from the #70 repair test (250 charge ran dry after 14.4 s): about 17.3 a second, which matches 6 s x 17.3 = 104
  a lock at the old 50 DPS. DPS is now 175 (300 health: 1.7 s a lock, 5.1 s and about 89 fuel a vault). Storage crate door:
  no cause found from code; lock boxes whose names are not Top/Middle/Bottom are now burned too (LockDamaged gets the box's
  own name, guarded by pcall; bIsUnlocked when all of that door's boxes are down) and logged once as "lock box ... (not
  Top/Middle/Bottom)", so a test shows the crate's names if that was it. NOT tested in game.

## Blowtorch: single bolt doors on the merchant ship and colony cruiser (2026-11-23; blowtorch.lua, BLOWTORCH.md)
- Report: other torch locks exist (merchant ship, under the CE and at the full panzer rig crate; colony cruiser, inside the vault)
  and the torch did nothing to them.
- Cause: they are `Door_BlowTorchReq01_C` (parent `Base_LockedDoor_C`), not `Door_BlowTorch_C`. One lock volume,
  `RaidLockVolume_DoorBolt` (`UniquePartName` DoorBolt, Health 500, no TopLock/MiddleLock/BottomLock), and a `LockDamaged` that
  only switches on `'DoorBolt'`. `blowtorch.lua` matched volume names against Top/Middle/Bottom only, so it never saw them.
- Placed (cooked maps): Spaceport_01 one `Door_BlowTorch_C`; MerchantShip_01 two `Door_BlowTorchReq01_C` (one 38 cm from a
  `SIGIS_Container_Crate2`, one beside `SIGIS_Container_Vault5`, about 5 m below the `Door_LockedCE_C` passcode door);
  Colony_Cruiser_01 one `Door_BlowTorchReq01_C` among the vault containers, plus `Door_CruiserVault_C` (an unlocked `Base_Door_C`).
- Fix: the part name comes from each volume's `UniquePartName` (suffix table as fallback); the "all locks at 0" unlock already
  worked for one lock; a door with `SM_DoorBroken01` also gets its own `OnUnlocked` (shows the broken pieces; the game runs it
  from replication, never offline). Vault behaviour unchanged.
- Read statically from the cooked Blueprints and maps in the pak (a bytecode reader, not in the repo) because the game was
  not running. Not verified in game: that `c.UniquePartName` reads in Lua, the 10 s burn, the bolt falling and the door
  opening, the broken pieces. Probe: `bridge/t_locks.lua`.

## Bullet holes (2026-11-18; bulletholes.lua, docs/internals/BULLET_IMPACTS.md)
- Symptom: shots at walls and floors gave particles and sound but no bullet hole (a few marks on metal and blood on a bot
  came from the game itself). The earlier note above ("DecalComp is nil, so bullet-hole decals are unconfirmed") was right:
  all 500 pooled impact actors (`RaidPlayerController.PooledImpactActors`, `BasePoolHitEffect_C`) have no decal component, and the
  Blueprint's ubergraph is empty (kdis), so the pool can never draw one. The decal materials exist and are loaded (38
  `BulletImpactDecal_<family><n>_MIC`: Concrete, MetalSolid, MetalThin, Wood, Snow, Glass_BulletProof, Sandbag, Wall, Brick, Water,
  Blood).
- Not hookable: a Lua hook on `RaidPoolImpactEffect:OnPoolActive` saw 0 activations (native calls it directly). The pool actors
  carry a `bInUse` flag, so the mod reads that.
- Fix: `bulletholes.lua`, called every frame from main.lua (`BulletHoles.frame`). Every 0.1 s it looks at the pool; an actor
  that just became in use, or moved while in use, is a new impact. Its rotation faces along the surface normal, so a 15 cm line
  trace each side of it along that direction gives the exact point and normal. `GameplayStatics:SpawnDecalAtLocation` then puts a
  decal of the matching family there (size is half extents, `{ 12, 5, 5 }`, rotated to face into the surface, random roll and
  variant, 60 s). Surface comes from the name of the actor's `EffectForHit` (`PS_BulletHit_<name>`): Concrete, MetalSolid, Tinplate
  (MetalThin), Wood, Glass, Snow. Ground, Water, Fabric and Blood get none. Holes are kept in a list and the oldest are destroyed
  past `MAX_HOLES`. F3, tab "Effects": `BULLET_HOLES`, `HOLE_SECONDS`, `MAX_HOLES`, `HOLE_SIZE`. F9 has a "Bullet holes" on or off button (debugactions.lua).
- First attempt traced from the camera to the impact point and rejected everything (bots' shots are off your view line); the
  actor's own forward vector fixed it. First decals were too big (half extents, not full size).
- How it was tested: the live tracer listed the pool and its properties; a probe watched the actors and logged surface, normal
  and rotation; then stamped decals while the tester shot walls, floors, metal, wood and glass with a rifle and a shotgun (concrete
  221, metal 70, wood 30, glass 31, no errors); then the module itself from a harness: no hitch on the first shot, a cap of 10
  left about 10 holes with the oldest gone.
- Open: Tinplate, snow and ground impacts (no map tried; the log names any surface that has no hole once); whether the game's own
  marks double up with ours on some surface (none reported); some shotgun gunshot sounds are silent from one spot (the weapon's
  own sound, not looked at); the F3 Effects tab and the main.lua wiring are only checked by luacheck until the next restart.
- Adaptive poll (2026-11-25, perf/bulletholes-poll, frame-time audit): the pool was read every 0.1 s all raid (500 `bInUse`
  reads plus a `K2_GetActorLocation`, about 4 ms for 500, and a fresh table for every in-use actor, and offline the actors are
  never handed back so in-use only grows). Now every 0.1 s for 2 s after the last new impact, else every 0.5 s; the last location
  table is updated in place. Why 0.5 s can't skip an impact: offline `ReturnToPoolTime` never runs (IMPACT_SOUNDS.md), so a new
  impact is a never-used actor turning in use or a used one moving, and both persist until looked at; skipping one needs the same
  actor reused twice inside 0.5 s (500 impacts). Checked by luacheck only, NOT tested in game: holes on every surface, and the first
  shot after a quiet spell (hole up to 0.5 s late, not missing).

## 40mm round explodes in your hands (#360, 2026-11-25; tested in game)
- Mini Thumper on Spaceport_01 (bridge `raid`, throwaway cheat save). A post-hook on RaidWeapon:ServerFireProjectile
  sampling every Proj40mm_C showed a round at the muzzle BEFORE the RPC ran and two after, both with the same position
  and velocity: FireWeapon spawns the client-predicted round (call 0x1880200, behind `cmp [rdi+0x728],r15b; jne` at
  0x1885d32), then the RPC pvepatch runs locally spawns the server's. They detonated on each other (89 damage to you).
- pvepatch "FireWeapon no local projectile" (jne -> jmp at 0x1885d32): one round. It still burst in your hands (45).
- launchers.lua: after ServerFireProjectile, the new round's CollisionComp ignores the gun and the pawn
  (IgnoreActorWhenMoving). Tested: the round flies down the corridor and bursts on the far wall (hp 100 -> 95).
  Ignoring the pawn alone: not settled (the shot that tried it didn't go out). Rounds are pooled (PooledProjectile,
  MyPoolOwner), so they're collected by NotifyOnNewObject on RaidProjectile, not searched for per shot.
- Not tested: bots firing launchers (Skooma Dealer saw it too; they go through the same FireWeapon), other projectile
  guns (flare, darts), whether the hidden twin used to add to damage at the target.
- Seen on the way, NOT caused by this: dying in a bridge-opened raid (`raid Spaceport_01`) and landing in the lobby
  crashed the game ~25-60 s later, 5 times out of 5, also on master: PCallStackHash 03C1C3FF2A7E3D766A2301A764F7B5DE7EA33533,
  EXCEPTION_ACCESS_VIOLATION reading 0, only game frames. Not seen in any player report: maybe the standalone `open`
  raid only. To check: die in a raid started from START RAID.

## 40mm launcher blast: direct hit, armour, fire (2026-11-25; tested in game, walking burst NOT understood)
Reference with the diagrams and numbers: docs/internals/LAUNCHERS.md. Asked for: a China Lake direct hit should kill an unarmoured
bot, the blast should nudge a dying bot a little, the Mini Thumper stays near vanilla, and the fire should be a quick flash with no
damage.
- Fire patch (`00_UA_GrenadeFire_DamageArea`): its defaults are 25 s of burning at 6 damage a check (every 0.3 s); Proj40mm's bytecode
  sets 2.0 s and 5.0 on the spawned patch (EX_Let on HowLongFireLasts and DamagePerCheck after BeginDeferredActorSpawn). `TotalTimeFireActive`
  counts up 0.3 a check; at HowLongFireLasts it calls putOut, which plays the `FireTurnOff` timeline. The patch's timelines read in game:
  FireTurnOff 1.00, DecalSizeScale 1.49, Timeline_0 0.69, Timeline_1 5.00. launchers.lua zeroes DamagePerCheck, sets HowLongFireLasts
  0.3 and sets each timeline's play rate to length / 0.3 (FireTurnOff / 0.3 too): about 0.6 s start to finish. Patches are found with
  FindAllOf within 500 cm of a blast, once the frame after it and once 0.15 s later (a NotifyOnNewObject on the patch class never fired
  in a fresh session, the class is not loaded when the mod starts).
- Direct hit: a share of the bot's health before the blast (health sampled one and two frames back, so the game's own splash is
  not added on top); China Lake 1.5, Mini Thumper 0.9, less 5 percent a point of body armour. First version took a flat 5 off per point
  and a China Lake went through a vest of 13 in one shot; armour as a share fixed that. First version also used MaxHealth, which on a
  bot reads as an object, not a number; guards have 200 health, soldiers 80 or 200.
- Throw: a bot on its feet is not moved; a dead or ragdolled one (within 1.7 s) gets a flat 513 cm/s push on all its bodies. A first
  version launched live bots at 14 to 18 m/s and was too much. botdamage.lua: `B.throw(bot, v, live, dead)` and `B.armour`, called from
  its frame (`launchers.frame`).
- Hot reloading launchers.lua into a running raid (bridge/dir_eval.lua, `package.loaded` swap) works, but every reload leaves the old
  copy's post hook running (RegisterHook cannot be undone), with nothing left to tick or undo what it did. Two experiments left rounds
  with no collision for the rest of the session that way. Restart the game after any experiment that changes round collision.
- The China Lake going off at the muzzle while walking: seen only in sessions with hot reloaded copies, within 0.01 s at about 87 cm ahead,
  never with the Mini Thumper, never standing still. Traces found nothing in its way. Collision off for 0.03 s fixed it but let rounds
  through walls closer than 2 m; overlap events off for 0.15 s stopped walls working (walls are hit through overlap). Both removed. A clean
  session did not show it again. If it comes back in a clean session the first thing to read is the round's collision (method calls only:
  reading every property of a live round, `ForEachProperty`, crashed the game).
- Not tested: Mini Thumper against armour, rival crews' launchers, flare and dart guns, overlapping blasts.
- Test tool: tools/launcher_test/ (fires both launchers by itself and logs what each shot did; written and syntax checked, NOT run in game yet).

## Recoil as the weapon data says (2026-11-24, issue #371, redone 2026-11-25 on build 37)

Measured with tools/recoil_test on all 28 automatic guns, 14 single shot guns and 9 pistols, offline, 5 shots each with the view left free, with recoil.lua switched off:
- **Hip:** no kick to the view at all, for every gun.
- **Aimed:** a fixed climb per gun, the same every shot, whatever the mouse does, never `VerticalRecoilADS` (the Jackhammer, 0.3 aimed, kicks 2.5 degrees a shot). 1.25 degrees per point of `VerticalRecoil` on every automatic gun and on the Welrod, SPP 1, Obrez, De Lisle, Terminator; a fixed share of that on the other single shot guns and pistols (table in RECOIL.md, the `NATIVE` table in recoil.lua).
- `recoilModifier.Aiming` (6.0 on the Welrod and SPP 1, 3.0 on the Obrez and Sawed off) is not applied to the view.
- The weapon's own `currentRecoil` and `currentBulletSpread` stay 0.0 offline. The native code writes the view directly, so there is nothing to hook before it. The live WeaponConfig equals the pak.
- The earlier claims here that the single shot guns kick "weak" or "different every shot" (Liberators 0 to 3.8, Johnson 3.05 then 5.0) came from runs with an earlier version of the fix on and hand clicking; the clean runs give one fixed figure per gun.

How recoil.lua works now (merged over build 36's, which scaled WeaponConfig.VerticalRecoil and HorizontalRecoilMin/Max by fire rate; that cannot give the weapon data's recoil, because the hip never reads VerticalRecoil and the game ignores VerticalRecoilADS):
- It adds on the view only the difference the settings ask for, from the game's known aimed climb per gun (NATIVE). With the settings at their defaults it adds nothing: the game's own recoil. The fixes are opt in: `ADS_VALUES` 1 (aimed shots climb 1.25 * VerticalRecoilADS), `HIP_KICK` 1 (the hip kicks 1.25 * VerticalRecoil with crouch, moving and in air modifiers and a yaw). `RECOIL_MULT` and `RECOIL_ADS_MULT` scale what is there (the ADS one on top of the first, aimed only), `HIP_SCALE` the hip.
- Kept from build 36: the settings `RECOIL_MULT`, `RECOIL_ADS_MULT`, `REF_INTERVAL`, `MIN_SCALE` (same rows, saved settings carry over), its intervals table, the one time "recoil fields:" log per gun class. The fire rate share is applied to the kick this file adds. `MIN_SCALE` defaults to 1 (no fire rate share, the game's own) where build 36 had 0.55.
- Also from #453: the muzzle's and stock's recoil adjustments are part of the gun's recoil.
- A gun that is not in NATIVE has its aimed kick measured (view pitch around the shot, less what this file added) and only when a setting asks for a change.

Checked in game on 2026-11-25 against the raw baseline: defaults equal raw on all three sets (first shot noise only); with `ADS_VALUES` 1 and `HIP_KICK` 1 the automatics are exact and the single shot guns and pistols are within 0.006 of 1.25 * VerticalRecoilADS aimed and 1.25 * VerticalRecoil hip; with `RECOIL_MULT` 0.5 and `RECOIL_ADS_MULT` 1.5 the automatics and pistols hit hip * 0.5 and aimed * 0.75. NOT run: multipliers on the single shot set, attachments, `MIN_SCALE` under 1 in game, crouch and moving aimed, bolt actions. The raw aimed figures were measured with ServerSetTargeting(true) forced by the test, not a held right mouse button. The test needs the view put back by hand if the pitch reaches the 65 degree limit (it clamps and every later kick reads 0).
- **Sideways drift (2026-11-25, found by the tester):** `RECOIL_MULT` only scaled the climb, so at 0 the aimed automatics still drifted sideways. That drift is the game's own, random on every shot (a few tenths of a degree, 2.7 on the Krasa; also the M16, Custom Mat 49 and Terminator; none at the hip; none on the other single shots and pistols), and no figure in the weapon data gives it (the MG42 has 0.1 and drifts 0.6). So recoil.lua measures it: the view's yaw, less what it added, from 0.04 s before the shot to 0.12 s after, windows that never overlap, and the shot adds `(mult - 1)` times it. Capped at `1.5 + 0.1 * AngleMax` degrees a shot, and left alone when the view was turning faster than 30 degrees a second just before the shot, so the player's own aim is not eaten. Checked by hand in game by the tester ("it works"); the measured run was not repeated.
- **Fire rate (2026-11-25):** the game does not change its recoil with how fast you fire. Singles clicked 0.74 s apart and as fast as the game allows (0.24 s) climb the same per shot (Johnson 3.05 both ways, totals over 5 shots equal to 0.01), and the automatics at 30 to 975 rpm are constant over 5 shots. All 51 guns have `NoRecoilRecovery` true, so `RecoilRecoveryDelay` and `RecoilRecoveryRate` are unused; `RecoilBlendSpeed` only sets how fast a kick lands. One exception: the Trench Shotgun climbs 4.66 a shot slow and 8.125 (1.25 * 6.5) at its own rate limit (0.48 s), so a multiplier on it is short for rapid shots (`NATIVE` has the slow figure). The Liberators were not clean at the fast rate and are unresolved.
- Multipliers on the single shot guns (`RECOIL_MULT` 0.5, `RECOIL_ADS_MULT` 1.5, bottomless mags): all 14 within 0.006 of the target except the Long Double aimed (+0.108 on shot 2, a late kick; shots 3 to 5 exact).
- Not covered: bolt actions, attachments, the aimed crouch and moving modifiers. Every number is in [docs/internals/RECOIL.md](../internals/RECOIL.md).
- F3 "Recoil": the four build 36 rows, then on/off, aimed values, hip kick and the hip multiplier.

## Shotgun boom cut out by its own impact sounds (2026-11-24)
- Symptom (Jackhammer, Liberator): first shot sounds right, later shots lose part of the boom. Only at a close wall (a tunnel wall in Spaceport_01); the STG at the same wall was fine.
- Not the cause, each tried live and measured: the looped fire flag (`bLoopedFireSound`; FireSound and FireLoopSound are the same 2.3 s cue `Shotgun_Boom_102_Cue` on both, the STG too), the cue's own concurrency (`ConcurrencyOverrides` MaxCount 3, switched off; raised to 32, no change), reverb (the map has no audio volumes), the bot whizz code (bot shots only).
- Cause: every pellet that lands takes an impact actor from `PooledImpactActors` and plays its `SoundHitToUse` (`SFX_Bullet_Impact_*`, 0.84 s). A shotgun lands 10 per shot (the capture counts `impacts_live` +10 per shot), three shots a second, so about 25 impact sounds play at once beside the boom, past the engine's voice limit (32 by default); it drops the long quiet sound. Offline the actors are not handed back either (`ReturnToPoolTime` 5 s is client code), so the live count only rises while firing.
- Proof: with the four impact cues at volume 0 the boom did not clip; with the cues normal and `BaseHitSoundConcurrency` (the one limit all impact sounds share: MaxCount 20, rule 3, limit to owner) at 6 it did not clip either, and the impacts still sound right.
- Fix: `impactsound.lua` sets that MaxCount to F3 "Effects" > "Impact sounds playing at once" (default 6, 0 = the game's 20), read every 2 s from the director tick and written only when it differs. Clearing the SoundHitToUse of the pool actors did not silence the impacts (the game most likely sets it again on every impact).
- Not done: a lower cap for other pooled sounds (bullet whizz, blood), the pool never handing actors back offline (also eats particle systems; 511 actors, the live count reached 250 in 9 s).
- Confirmed in game by the tester: no clip with the cap at 6, the impacts still audible. Reference with the whole chain and the table of experiments: [docs/internals/IMPACT_SOUNDS.md](../internals/IMPACT_SOUNDS.md).

## Blowtorch: hits lost between bursts, and half the vanilla rate (2026-11-24)

- Report: the torch takes too long to break locks. Two causes, both in blowtorch.lua; the door's own timings (10 s Delay,
  about 5 s latch) are not ours and are unchanged.
- Lost hits: in the 2026-11-18 log (bridge/blowtorch.txt) the locks burned at 40 to 45 health a second while the trigger
  was held, at a set 50. Aim was fine (8 to 10 cm off a lock's middle, 30 allowed). The torch fires in bursts about 0.16 s
  apart with BurstCounter at 0 between them; P.frame looked every 0.1 s, burned nothing on a look in a gap and reset
  lastBurn, so the time was lost. The native torch's own hits never reach the volumes offline (its impact effects spawn at
  0 0 0), which is why the mod burns from the aim line at all. Fix: s.fireAt is the last time BurstCounter was above 0; the
  torch counts as firing for GRACE (0.2 s) after it, and burn gets dt up to fireAt + GRACE, so held fire burns the full rate
  and a tap stops with the burst.
- The rate was half of vanilla. A tester measured about 3 s a lock in the original game and 90 to 100 fuel for a whole
  vault (fuel drains about 13 a second, and only while a burst fires). The torch's data: Damage 15, TimeBetweenShots 0.075
  (200 a second raw) and bursts on about half the time, so about 100 a second lands. DPS is now 100: a lock 3 s, a vault
  about 9 s and 117 fuel held down. The earlier "50 matches the game via DamageDivide 4" was a guess and is withdrawn.
  A server side multiplier is not needed to explain the numbers.
- Tested: syntax check, then live in the game on 2026-11-24 through a hot swap of the module (bridge/dir_eval.lua): the vault
  door unlocked twice (last_game.log: "every lock of Door_BlowTorch2 is burned through, door unlocked"), and the locks and
  latches were put back on the door between runs by resetting Health and rewinding the latch timelines. Per lock time and
  fuel were not measured; worth a run with bridge/blowtorch.txt on.
- Not done: the single bolt doors on the merchant ship and colony cruiser (fix/blowtorch-door-bolts, unmerged, untested).

## Bullet-hole material search made cheaper (2026-11-29; bulletholes.lua; NOT tested in game)
- The FindAllOf("MaterialInstanceConstant") scan (~300 ms on a space map, the 327 ms spike in #514's log) ran up to 5
  times a raid, 30 s apart, whether or not anything was missing. Now: it rescans only while a family the pool's
  surfaces use (SURF) is missing; the found materials' paths are kept for the session, and later raids look them up
  with StaticFindObject (38 lookups) and scan only if one is gone. Only luacheck run.

## Far hits through cover, no gunshot (2026-12-01, #605, code reading only)
- Spotting needs sight within PERCEIVE_RANGE (70 m), but once engaged nothing capped range or sight: setEnemy set the
  BB Enemy / MyEnemy unconditionally and the tree "shoots at its Enemy regardless of sight". A fight ended only when
  the foe died. Bots whose gun was never ServerEquipWeapon'd shoot through native ShootEnemy with no sound or tracer
  (see the bot weapons section), which fits "no gunshot sound".
- Now (bots.lua): past CFG.FIRE_BLIND_MAX (40 m) a soldier sets its Enemy only with LineOfSightTo; combatHints holds
  fire when it loses sight of a far foe (e.blindHeld) and sets the Enemy again once it sees. When you're hurt while a
  soldier fights you from beyond CFG.FAR_HIT_LOG (150 m), the log gets a "[#605]" line (name, distance, los, gun,
  equipped = gun.MyPawn is the bot, rival), at most every 2 s. Not tested in game; 40 m is a guess.

## MG42 sound flag and climb height switched on (2026-12-01, #509, #330)
- #509: main.lua's ServerMultiSimulateWeaponFire hook, behind features MG42_SOUND_FIX (default 0), clears
  ShootSoundToUse once per looped weapon (bLoopedFireSound, FireLoopSound ~= FireSound) when pvepatch's fire FX are on.
  Logs "[#509] per-shot cue cleared". Not tried in game: a nil sound may fault natively, hence off by default.
- #330: climb.lua is now ticked from main.lua next to fov; features CLIMB_HEIGHT defaults to 1.5 (MaxStepHeight x1.5),
  F10 "Step height" 1-2. Not tested in game; doesn't change the native vault height.

## Weapon attachments deep dive (2026-12-10)
Full reference: `docs/internals/ATTACHMENTS.md` (slot offsets, what the game reads, all 97 Blueprints, what the mod does, test list).
- Bytecode: the weapon code reads numbers only from the muzzle (+0x8f8) and stock (+0x920) slots, and sums both: vertical recoil `+0x234` (RVA 0x188a260), horizontal `+0x238`/`+0x23c` (0x1884f44), and `DamageAdjustment` `+0x240` (0x1893ed0 and six more). Damage is the gun's int damage plus both adjustments, cut to a whole number, before the zone multiplier. The magazine and the sight are read natively too (below); the rail and special slots only for their mesh (+0x228).
- Files: 23 of the 26 muzzle Blueprints add 1.0 or 2.0 damage, so a suppressed or compensated gun hits 1 to 2 points harder than its listed base. `botdamage.refund` compared each hit with the bare base and so gave no armour back for these hits. Fixed: `attachDamage()` reads the fitted parts when you fire; both the bare base and base plus parts are tried (a variant's logged base may already include a part it spawns with). Checked on stubs only (`tools/test_attach_damage.py`).
- Fixed: `ai.suppressed` also reads the muzzle's `FireSocketOverride` (`Attach_MAC10_Barrel` uses `Soc_Muzzle_Suppressor`) and a gun class name naming a suppressor. Changed again 2026-12-11: `Attach_BAR_Compensator`, `Attach_FAL_Supressor01` (item row `FALCompensator`) and `Attach_MAC10_Barrel` have the suppressor socket but a normal shot sound (read in game from `AttachmentFireSound` and in the cooked files), so a muzzle on that socket whose own sound name is not a suppressed one counts as loud; an unreadable sound keeps the socket's verdict. The sound read is Tested in game; the verdict is stub tested only. Not confirmed: whether the game itself makes those three quiet.
- Not confirmed: the item row to Blueprint link (37 of 91 rows do not match by name; the mapping is in `SIGIS_ExampleItemData`, listed in `dumps/paklist.txt` but not extracted).
- Tools: `tools/attachments_table.py` (table, JSON and Blueprint list from the cooked files; `tools/offline-audit/ueprops.py` reads export size and offset at the wrong header field for these files, this one uses +28 and +36), `tools/t_attachments.lua` (read only live probe of the class defaults and the held gun's parts), `tools/attachments_check.py`, `tools/test_attach_damage.py`.
- Bytecode (mags and sights, 2026-12-10): clip capacity is the fitted magazine's `MagAmmoAmount` (+0x280) when MagSlot holds a magazine attachment, else the gun's own value at +0x418 (getter RVA 0x1887260, used by the reload 0x1894bc0 and the can reload check 0x187ac00). The aimed FOV is the gun's `AdsFOV` (+0x834) plus the sight's `FovModifier` (+0x2dc) (RVA 0x18870e0 area), and the sight's `AimOffset` (+0x28c) replaces the gun's own aim offset when the weapon's pawn passes a check (RVA 0x188a5b0). `AimZoomModifier` has no reader in the weapon code. Both work natively given a slot actor of the right class; whether the in raid attach path (`Server_AddAttachmentToWeaponInMatch` and friends in the SIGIS inventory component) runs offline and spawns it is Not confirmed (the mod never touches it). Property offsets come from the game's generated property tables (`/tmp` scripts, not kept).
- Tested (lobby, 2026-12-10): `tools/t_attachments.lua` read the default object of all 97 attachment Blueprints from the running game: 0 differences from the cooked files, so the F9 dump line above (adjustments all zero except two) does not hold. Class defaults: magazine 20 rounds, spread and recoil modifiers 1; sight FovModifier 0, AimZoomModifier 1. SVT 40 magazines 10, 20 and 40 rounds. `LoadAsset` alone loses the class again within a minute; `female.preload(classPath)` roots it.
- Tested (raid, 2026-12-10, `tools/t_attach_log.lua`): fitting in the lobby works (the part is removed from the inventory and the gun's string and slot actors carry into the raid; a reload filled a 6 round clip to the 20 round magazine). Taking a part off in a raid calls `Server_InMatchRemoveAttachmentFromWeapon(gun id, slot number)`: offline it clears the gun item's string and trims the rounds, but the part is never returned, the extra rounds are lost and the gun keeps the slot actor (Tested: string all zeros while both actors were still on the gun). Also Tested: every gun had two actors in `pawn.Inventory` (STG 44, SVT 40, Mosin, same item id), so pressing 2 swaps between two SVT copies, one with the parts and one bare; the cause is Not confirmed (deploy calls `Server_EquipItem` more than once per item). New `attachfix.lua` watches the held gun's string and finishes the job (part to pockets or ground, slot emptied, extra rounds back). Stub tests in `tools/test_attachfix.py`; not tested in game.
- Tested: the slot numbers are the game's attachment slot enum (muzzle 0, lower rail 1 unconfirmed, upper rail 2, magazine 3, stock 4, special 5, sight 6), which is the attachments string order. The old note that the string follows the memory order was wrong.
- Tested: item ids in a loadout must be digits only; the game splits the item string on dashes, so `pve-att-...` stash items were dropped at deploy and the stand in's checkout read their id as `pve`. The two spare parts were re-keyed in `state.json` (backup `backend/state.before-spares-fix.json`).
- Tested 2026-12-10 (`tools/t_weapon_census.lua`, `tools/t_attach_log.lua`): putting a part on in a raid (`Server_AddAttachmentToWeaponInMatch`) updates the gun item's string and takes the part item but builds no slot actor; unequipping and equipping the gun item builds a new gun with the parts. `attachfix.lua` now does that after a fit (stub tested, Not tested in game). Raid start: `Server_EquipItem` ran twice per item in two of three raids (two weapon actors per gun), once in the third; cause Not confirmed, see `docs/internals/ATTACHMENTS.md`.

## Bot shotgun pellets, a first probe (#556, 2026-12-11)
- Bots can be handed a shotgun from Lua: `LoadAsset("/Game/Blueprints/Weapons/Shotguns/Shotgun_Liberator_Child.Shotgun_Liberator_Child")`,
  `world:SpawnActor(cls, at, rot)`, `g:SetOwner(bot)`, append it to `bot.Inventory`, `bot:ServerEquipWeapon(g)`: MyPawn is set
  and the clip is full (30). But the soldier AI never fired it (about 2 minutes with F9 Attack); the director's own bots that
  rolled a gun kept firing theirs. Setting `WeaponToSpawn.RowName` on `Default__BotPawn_C` did nothing (those bots arm another way).
- `ServerStartFire()` on those guns (the bot not aiming): one shot calls `ServerTraceMultiFireProjectile` 10 times, **one per
  frame** (about 25 ms apart), and `ServerMultiSimulateWeaponFire` once, after the tenth. The ten directions were far apart
  (up to ~110 degrees), so the native code does spread the pellets, at least when the bot isn't aiming. Whether an aiming bot's
  pellets bunch up (the report's guess) is still open: it needs a bot that fires a shotgun on its own.
- Next: find a bot that rolled a shotgun naturally (Trench, Liberator), or what makes the AI fire a gun it was handed, and
  measure pellet spread and hits at 10, 30 and 60 m with god mode on.
- Tested 2026-12-11 (`tools/attach_test/`): 28 guns, 140 builds of every part and slot, one gun actor each, no crash; the aimed climb of 18 builds matched (V + adjustment) / V; magazine parts set the clip size; sights drop the aimed view to 60 (SVT 40 and M16 scopes) or 75 (Bren) from 80. The gun's own `AdsFOV` stays 80, and `fov.lua` reads a camera component whose `FieldOfView` stays 80 when aiming, so its ADS_ZOOM blend is Not confirmed to do anything.
- Tested 2026-12-11: three muzzle parts sit on the suppressor socket but play a normal shot (BAR compensator, FAL muzzle part, MAC10 barrel). Every real suppressor plays a Supressor or Suppressed cue. See `docs/internals/ATTACHMENTS.md`, "Muzzle parts: socket and sound".
- Tested 2026-12-11: the best known builds by recoil (climb against bare): M1 Para compensator 0.33, M50 Reising compensator 0.50, BAR compensator 0.57 (plus the 40 round magazine, 37 base damage +1, 0.141 s between shots), K1 compensator and wire stock 0.57, Johnson compensator 0.62. The player judged the BAR build the strongest to hold.
