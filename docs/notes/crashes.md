# Crashes

Crash investigations. Catalogue by hash: [../internals/UE4SS_GOTCHAS.md](../internals/UE4SS_GOTCHAS.md#crash-catalogue-by-pcallstackhash).

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Dead-bot crash (FIXED 2026-10-31)
- Cause (from disassembling the stack in tools/ue4ss/UE4SS.dll): 0x87b9d0 is the metamethod dispatcher, 0x37f6f0
  the UObject `__index`, 0x380a50 the property lookup, and 0x4bdd90 is `IsA(UClass)` walking the SuperStruct chain
  (0x516440 = GetSuperStruct). So Lua read a property of a FREED UObject, and its garbage class chain ended at -1. It
  was a hooked ReceiveTick (the director's onTick), so it came from per-frame code. Not a TArray marshalling problem.
- The culprit: dead bots stayed in `raid.bots` forever, with e.fighting / e.cover frozen from their last fight. The
  per-frame peek/hide in trackTargets checked `valid(e.ctrl) and e.bot.Health`, with no valid(e.bot), so it kept
  reading the corpse pawn. The pawn is destroyed ~3.2 s after death (pve_bodies) and freed at the next GC (~60 s
  later), which explains the 1-10 min delay and the link to kills. Even `IsValid` reads the object's memory, so
  holding the reference at all is unsafe.
- Fix (main.lua `reapDead`, run first in trackTargets and updateBots): an entry whose bot is invalid or at Health
  <= 0 drops bot/ctrl/hand plus its fight state and leaves raid.bots while the pawn is still intact. Rivals' c.bodies
  keep the entry, but `valid(nil)` is false there, so bodiesAlive still reports the member killed. An invalid
  controller is swapped for the bot's current one. Line 896 now checks valid(e.bot) too.
- Rule: never keep a reference to an actor that can die or be destroyed past the frame you notice it. Drop it as
  soon as it is dead or invalid, before GC frees it.
- Verified: Spaceport raid (13:56-14:04) with 4 scripted kills of bots fighting from cover, ~3 crossfire deaths and a
  forced GC (KismetSystemLibrary:CollectGarbage) every 20-30 s. No crash and no Lua errors. The user ended the soak
  at ~8 min, satisfied. Not done: a repro on the unfixed code. Test tools: bridge/t_crash.lua (_G.CR_PHASE
  hurt/kill/gc) and bridge/soak.sh.

## Airlock crash in UE4SS: IsValid() on a freed object (issue 53, build 6; pvepatch.c pve_alive, main.lua valid)
- Report (Taki, 17 Nov, public-test-20261117.6, Space_Beta): crash 1 s after `level effects: Asteriod_Mine_Large_01`, on
  going into the mine. `EXCEPTION_ACCESS_VIOLATION reading 0x1abccabc04c` in UE4SS: `+4baaaf` <- `+3b23fc` <- Lua
  (`+87a0d4`) <- lua_pcall <- UE4SS's ProcessEvent hook (`+555046`) under `RaidGame+1c3574e`, i.e. the director's tick.
  This is the first signature in #53; build 4's fix (#114) was the other one (Slate paint, `RaidGame+2bc825b`).
- UE4SS.dll disassembled: `+3b23c0` is a UObject method that takes the wrapper's pointer (`[ud+0x70]`), calls `+4baa20`
  (reads an int at a lazily resolved member offset from the object: InternalIndex) and looks it up in the object array:
  IsValid. So `o:IsValid()` dereferences the object; once the game has freed it and the allocator has given the page back
  (a station's contents streaming out), the check itself faults, and pcall can't catch an access violation.
- Fix: `pve_alive(address)` (pvepatch.c) reads InternalIndex only after VirtualQuery says the page is committed and
  readable, then checks the GUObjectArray item holds that pointer (+0, 24-byte items, NumElements at Objects+0x14) and
  isn't PendingKill (1<<29) or Unreachable (1<<28). It returns its result by pushing an integer onto the Lua stack (the
  first export that returns a value: pushInt). main.lua's valid() calls it before IsValid(); every module's X.valid is
  that. rivals.lua's `p.ship:IsValid()` (a kept reference) now goes through valid().
- Checked in game (menu): live controller 1, spawned actor 1, destroyed 0, after `obj gc` 0; Taki's fault address, 0,
  odd and pc+8 all 0 without a crash. 0.30 us per call, same as IsValid().
- Not covered: a direct `:IsValid()` or any other method on a kept reference elsewhere (shipnav/cover/killstats ones are
  CDOs or fresh reads). Not reproduced in a raid yet.
- 2026-11-25 (frame-time audit, perf/native-alive-cache): every check was a VirtualQuery syscall; pve_bot_read made ~8
  per bot per call. It now keeps a readable-region cache (8 entries) on its own stack for that one call only, so reads
  into the same actor/component region skip the syscall. Never cached across calls: the reads aren't under SEH (GCC, no
  __try), so a stale hit on a page freed since would crash; within one game-thread call nothing frees UObject memory.
  main.lua valid() no longer calls `o:IsValid()` after pve_alive says 1: UE4SS's IsValid is the same InternalIndex ->
  object array lookup (disassembly above) and pve_alive is stricter (says 0 right after K2_DestroyActor while IsValid
  still says true). IsValid is still the answer when there's no pvepatch.dll or no address. Built clean with WinLibs GCC
  (-Wall -Wextra); NOT tested in game, call savings not measured.

## Crash on leaving a raid: the lobby world leaked through a rooted portrait (issue 133, builds 6-7; crewlobby.lua photoStep)
- Reports (17 Nov, builds .6 and .7): pod extraction (Space_Delta), death (Space_Solo_01), Esc → quit to main menu
  (Space_Beta). All three have the same `PCallStackHash` 7952771C…, null read at 0x268 on the game thread.
- Static disassembly of the exe: `+30bca7b` is in UGameInstance::CreateGameModeForURL (references "GAME=",
  "LoadForAllGameModes"), reading `[WorldSettings + 0x268]` (DefaultGameMode) right after `World->GetWorldSettings(false,
  true)` (`+3502970`) returned null. The callers are UWorld::SetGameMode (`+350f8e0`, calling the game instance's virtual
  at +0x338) and UEngine::LoadMap. The UE4SS frame (`+554abd`) is UE4SS's LoadMap hook passing the call through: no Lua
  on the stack.
- Why WorldSettings was null: the main menu world loaded was the old one. d9a3ec1 rooted the crew portraits' render
  targets, made with `CreateRenderTarget2D(B.stand, …)`. That function makes its world context object the new object's
  outer, and a rooted object keeps its outer alive, so the photo stand, its level and the whole lobby world outlived the
  raid. Tearing a world down marks its actors for kill and the GC nulls UPROPERTY references to them (ULevel's
  WorldSettings among them). LoadMap then found the leaked package, and the shipping build has no stale-world check.
- Fix: the portraits are made inside the game instance (it lives for the session). Rule for anything passed to
  pve_root: its outer chain must not reach a world (assets, transient textures from ImportFileAsTexture2D and objects
  made inside the game instance are fine).
- Not checked in game yet.

## Crash after a turret dies in space (#191, 2026-11-20; rivals.lua nodeTurrets / nodeTurretAlive)
- Report: Space_Charlie, AV reading 0xffffffffffffffff, PCallStackHash 99326A2899B85B5ACD9EAF8A543913AFA3D2CCC2, 1 s
  after a moving flak turret died with "[crew] gunner's ordered target out of play: turret" just before. Same UE4SS
  frames as the dead-bot crash (+0x4bddae <- +0x380bb0 <- +0x37f6fe <- +0x87b9d0: Lua reading a property of a FREED
  UObject, from onTick).
- Cause: the gunner's list of stationary turrets (S.nodeTurrets) is built once and refreshed only on a click after
  60 s, so destroyed turrets stayed in it. nodeTurretAlive read `t.bIsDying` before `valid(t)`. A destroyed turret is
  harmless to read until the next GC frees it; then hostileShips (the gunner's look round, run at once after an order
  goes out of play) read freed memory. The first moving flak that died earlier in that raid was the one read.
- Note: right after K2_DestroyActor, pve_alive already says 0 while IsValid still says true; a CollectGarbage straight
  away doesn't free it (FindAllOf still lists it); a second GC a few seconds later does.
- Fix: valid(t) before any property in nodeTurretAlive; nodeTurrets drops invalid entries on every call; crew.lua
  clears S.gunTarget with the order when the ordered target goes out of play.
- Verified on Space_Beta from bridge/dir_eval.lua: cache the list (pickShip), K2_DestroyActor a Flak_NodeTurret_C, GC,
  wait, GC again (the flak count drops: freed), then R.hostileShips(). Old code: crashed with the reported hash
  99326A2899B85B5ACD9EAF8A543913AFA3D2CCC2. New code: 3 rounds of hostileShips + pickShip, no crash.
- Not verified: the reported path itself (a crew gunner ordered onto a moving flak turret on Space_Charlie).

## Lobby crash after a raid (#499): the raid summary's panel was owned by a widget (2026-11-26; fixed, tested in game)
- Crash: EXCEPTION_ACCESS_VIOLATION reading 0, hash 03C1C3FF..., on a GC worker thread (TFastReferenceCollector
  ProcessObjectArray at +1be1b67): a GC token for a TArray<UObject*> at +0xF8 read on memory that wasn't one. In the
  loaded classes only UWidget.NativeBindings and SIGISInventoryComponent.ShipItems are such arrays at 0xF8.
- Reproduced from the bridge alone: press the captain's launch button (Crew_LaunchToMatchBtn_SubWidget_C's
  BndEvt__Btn_Main_..._OnButtonPressedEvent, no params), bridge/debug_cmd "extract", repeat; crashed 2 of 2 runs, in
  the lobby within seconds of the first or second return. Bisected with Features switches (config/ai_tuning.txt
  Features:X=0): RAID_SUMMARY off -> survives; snapshot off -> still crashes; lobby panel off -> survives.
- Cause: main.lua called RaidSummary.lobby(ctx:get()) in the lobby, and there only the MM_CoreMissions_C widget's tick
  reaches that line (the controller's returns earlier). So ui.lua made the panel with
  WidgetBlueprintLibrary:Create(widget, cls, widget): a widget as the owning PlayerController.
- Fix: the summary gets cache.menuPc(); ui.lua host() refuses anything that isn't a PlayerController (every panel).
  Tested: 3 raids and returns with everything on, no crash; the panel showed, owned by MenuPlayerController_C.
- Rule: anything driven from onTick gets `ctx:get()`, which in the lobby can be a widget, not a controller.

## Crash after a rival ship sinks (#584, 2026-11-27)
- Build 46, Space_Beta: a rival sank in a 1v1 ("went down with their ship"), the winner broke off and extracted, and the
  game crashed 1-2 s later with the #191 hash (freed UObject read from Lua, onTick).
- Audit of what still held the wreck's actors. Already guarded: shipOk, hullThere, stillTurrets, disengage, fireTurrets
  (valid(t.actor)), swingAimed (AIMED entries), navIgnore, hostileShips/pickShip/shipInPlay (flyingShip), gunnerFire
  (valid(S.gunTarget)), glideShips, playerBoarding/rescueFromVoid (hullThere).
- Fixed (no single clear culprit found):
  - rivalcombat.lua fireControl called `c.gun:ServerStartFire/StopFire` on the kept gun with no valid() (only pcall,
    which can't catch a native fault); a sunk crew with `c.firing` set hit it. Now valid(c.gun) first.
  - rivals.lua, when a ship sinks: its gun is stopped (if valid) and dropped, with c.firing/fireAt/target/aim; other
    crews' `target.crew`, `shotBy` and `fireAt` pointing at it are cleared.
  - shipnav.lua blocked(): ignore-list entries checked with `i:IsValid()`, now X.valid(i).
- Not verified in game; luacheck only. If it recurs, look outside the rival modules (salvage airlock scan, node turrets).

## Crash while quitting: the hook-waiting threads (2026-12-31, #734, from Zer0ardiance's fork)
- Found and fixed by Zer0ardiance (their c6c6fbb, 2026-12-28): two crash dumps fault inside UE4SS, in the InternalIndex getter
  under StaticFindObject, on one of UE4SS's own threads with no game frames. Our LoopAsync loops polled once a second for
  the raid controller's class until a raid loaded it, so quitting before the first raid left them searching objects while
  the engine destroyed them.
- `hookwhen.lua` (one copy per mod; they don't share a Scripts folder) now places both mods' hooks. With SAFE_QUIT 1 (F10 >
  Features > Quit crash fix) it looks when a UserWidget or PlayerController is made, on the game thread, and stops once every
  hook is in. With SAFE_QUIT 0, the default, it polls with LoopAsync exactly as before.
- Seen working in Zer0ardiance's fork on Linux. In game on Windows with it on, 2026-12-31: all four hooks went
  in at the title screen, the lobby and five raids ticked, and closing the window from the lobby before any raid left no
  crash file and no Windows error, once. The crash was NOT reproduced with it off, so one clean exit isn't proof. To turn it
  on for everyone: several more clean exits before a raid, from players who get the crash.
