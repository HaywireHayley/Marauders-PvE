# Engine and tooling

UE4SS in this game, the native helpers' beginnings, reading the exe, bridge probing technique and its hazards. Reference: [../internals/ENGINE_LAYOUT.md](../internals/ENGINE_LAYOUT.md), [../internals/UE4SS_GOTCHAS.md](../internals/UE4SS_GOTCHAS.md).

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## UE4SS quirks in this game
- Engine version auto-detect fails → override in settings to **4.26** (NOT 4.27: UE4SS picks the ProcessEvent vtable
  slot by version; with 4.27 it calls slot 68, a stub returning 2, so every UFunction call from Lua silently did
  nothing and returned zeros). Real UObject::ProcessEvent = vtable slot 67 (offset 0x218), RVA 0x1c35330,
  prologue `40 55 56 57 41 54 41 55 41 56 41 57 48 81 EC F0 00 00 00 48 8D 6C 24 30`; ProcessInternal RVA 0x1c356e0.
- "unable to resolve JMP @ ...300483" is UE4SS failing to hook ULocalPlayer::Exec (harmless).
- `scripts/procmem.py` reads the live process (read-only) for this kind of check.
- `ExecuteInGameThread` never runs (ProcessEvent hook fails: "unable to resolve JMP"). Game-thread work is queued and
  drained from RegisterHook'd blueprint ReceiveTick functions (MainPlayerController_C in raids, MM_CoreMissions_C in menu).
- In-game console: F10 (ConsoleEnablerMod).

## Pak key (not found yet; may not be needed)
- Static exe scan for the `mov [reg+off], imm32` key pattern: nothing (Denuvo).
- Memory scan (`scripts/find_aes_mem.py`, 8-aligned windows in RW memory, 2.9 GB, 112M candidates): nothing.
- Plan B: list content at runtime through the AssetRegistry from Lua, load assets with StaticLoadObject.
  Note the pak has a .sig file (signing) — check whether extra unsigned paks (LogicMods) mount before relying on them.

## Native helper (native/pvenative.c, built by native/build.sh with WinLibs MinGW) — 2026-10-30
- Why not a UE4SS C++ mod: no MSVC installed, SDK needs a linked Epic/GitHub account and a matching UE4SS rebuild.
  Instead `package.loadlib(<dll>,"*")` from the bridge (`luaq`) loads a plain DLL whose thread polls
  bridge/native_cmd.txt -> native_out.txt (rebuilt copies: `build.sh 2` -> pvenative2.dll / native2_cmd.txt; a loaded
  DLL is locked). Commands: info, alloctest, dumpmap <addr>, merge <addr>, fill <addr>.
- Engine allocator: GMalloc = exe base + 0x58aee70, "binned2" (vtable[18] returns the name), Malloc = vtable[2], Free = [6].
  TMap<FString,FInventoryGridPair> layout verified (TSet: elements 32 B, inline bits, 1 inline hash bucket; HashSize=1
  chain works regardless of hash function).
- **CORRECTION of the earlier theory**: InventoryContainerSizes is NOT empty offline: the player's component holds 9
  defaults (Stash 10x15, PocketLeft 2x2, LootPocketLeft, Shop, Buy, Sell, Gift, unlock, scrap). "0 grid cells" came from
  never-built widget templates (WidgetTree.*). Missing keys PocketRight/LootCon/Lobby/RigSlot1-4 were merged in.
- Real finding: in an offline raid NO live SIGIS_HUDOverlay_C / MainOverlay exists. Creating it
  (WidgetBlueprintLibrary:Create(pc, /SIGISPlugin/Widgets/HUD/SIGIS_HUDOverlay.SIGIS_HUDOverlay_C, pc) + AddToViewport)
  works without a crash and gives live InventoryContainerWidgets; InitializeGrid then builds cells (call it once only,
  it appends). Needed for PocketRight/Lobby/LootCon.
- Still crashing (null read at 0x260, same getter): Server_EquipItem after Server_AddItem(..., ToCon="Equipment"). The item
  has no DraggableItemWidget because "Equipment" is not a container widget. Next try: add the item into a LIVE container
  ("Lobby"/"LootCon"/"PocketLeft") so a draggable exists, then equip; also check whether pressing Tab crashes with the HUD.

- 2026-11-22 (build/native-ci): build.sh now builds every shipped DLL: `build.sh pvepatch|pvenet|pvenative|all
  [suffix] [outdir]` (`build.sh 2` still means pvenative2). pvepatch.dll and pvenet.dll had no recorded build line.
  Verified: WinLibs x86_64-w64-mingw32-gcc builds all three; the rebuilt pvepatch.dll (16 exports) and pvenet.dll (no
  exports, loaded with "*") have the same export and import-DLL lists as the committed ones (objdump -p); pvenet needs
  only `-lws2_32` (WinHTTP goes through the import tables it patches). Not verified: byte-identical output, or the
  rebuilt DLLs in game (the committed ones were not replaced). CI (check.yml) now cross-compiles all three on ubuntu.
- 2026-11-22 (refactor/native-audit, stacked on #375): audit of the shipped native files. Shared helpers moved to
  `native/pvecommon.h` (pve_readable, pve_project_dir, PVE_COUNT). pvenet: path/log snprintf truncation checked (the
  -Wformat-truncation warnings are gone), sprintf/strcpy replaced, malloc/realloc/calloc and VirtualProtect results
  checked (a failed allocation now passes the call through untracked instead of crashing), pvenet.log writes all go
  through the lock, EnumProcessModules count clamped, thread handle closed, start() stops early if the project or game
  folder path is unreadable (before: an empty game path matched every module). pvepatch: the bridge path no longer uses
  strcat, stub allocation/call writing deduplicated (allocNear, writeCall), duplicate constants merged, object-array
  layout named; patch table offsets and bytes unchanged (diff checked). pvenative: custom fill names no longer leak.
  Verified: all three build with -Wall -Wextra and no warnings; objdump -p export names and import DLLs equal the
  committed pvepatch.dll/pvenet.dll (and a build of the old pvenative.c), so the rebuilt pvepatch.dll and pvenet.dll
  were committed. Not verified: anything in game. Left: Conn/Cb lists in pvenet are never freed (closing callbacks
  arrive after WinHttpCloseHandle, so freeing them on close could lose the HANDLE_CLOSING callback; small and bounded).

## Stability fixes (2026-10-30)
- Raid -> same raid crashed: the director keyed its per-raid state on the world NAME, which is the same when the
  map loads again, so it validated the previous raid's freed soldiers (IsValid reads the object: access violation in
  UObjectBase::GetInternalIndex). Now keyed on name + world address + controller address, and the per-frame aim
  tracking only runs for the controller the state belongs to.
- A hang on raid load: a mod's print() blocked writing to the UE4SS debug console window (Output::send ->
  DebugConsoleDevice -> ucrtbase wait); console writes block while it is paused (text selected). ConsoleEnabled = 0
  in config/UE4SS-settings.ini; logs are in UE4SS.log.
- Crash reports: %LOCALAPPDATA%\RaidGame\Saved\Crashes\*\CrashContext.runtime-xml (PCallStack has module+offset;
  UE4SS offsets map to its exports, no PDB shipped). A crash leaves CrashReportClient holding the game folder's
  DLLs, so mode.ps1 can't copy until it is closed.
- Verified: 3 raid loads in a row, raid -> menu -> raid, all with the loadout and no crash.
- Next: real extraction points offline, loot pickup in raids, then contracts/quests.

## Blueprint authority branches: bpbranch.py (issue 143, 2026-11-18; tools/offline-audit/bpbranch.py, kdis.py)
- kdis.py is importable now: `decode(code(func))` -> [(offset, text)]; the CLI is unchanged.
- bpbranch.py <out.json>: for each loaded Blueprint function, every `if not HasAuthority/IsServer/IsStandalone jump T`
  (and the Not_PreBool form) -> the side that never runs offline, walked through jumps, branches and push/pop, minus
  whatever the authority side also reaches; the calls there, flagged when they look visible. ~14 s for 988 classes.
  Results and triage: OFFLINE_AUDIT.md "Blueprint branches that never run offline". It found the pod breach timer (#77)
  by itself, and the same shape on every frigate pawn (ShipHealthCheck, 1 s: DamageEffects_ShipHull/Engine/Turret).
- ShipHealthCheck test (Space_Solo_01, your Starter hull cut to 25 %, timer started from the bridge, looked at from a
  pod 18 m off): no difference seen; the hull already trailed smoke before. Not shipped, and not needed: rivals.lua
  hullDamageFx (2026-11-14, "Rival hulls" above) already lights those emitters and calls DamageEffects_* itself.
- Gotcha: IsDedicatedServer is false offline (standalone), unlike IsServer; the first version of the scan had it the
  wrong way round.

## Reading this exe (2026-11-18)

- **The file is packed; only memory has code.** `.xtext`/`.xcode`/`.arch` are encrypted on disk:
  disassembling a known code RVA in the file gives nonsense (`and al,0x88`), the same RVA in the
  live process gives real code. All analysis must read the running process (or a dump of it).
- **`.data2` holds code too** - not just data. Small stubs like `ret 0` (0x7e0290, the shared empty
  override), `mov al,1; ret` (0x7e0320), `xor al,al; ret` (0x7e0330) live there, so "section name"
  does not tell you thunk vs body.
- **UFunction + 0xD8 is `Func`,** and it points at a `.data2` thunk (`jmp <abs>`) that jumps to the
  real implementation in `.xcode`. `HandleStartingNewPlayer`: UFunction -> 0x3588a80 -> **0xd7b8ab0**.
  UFunction objects are allocated 0xE0 apart, so +0xE0 is the *next* object's vtable, not a field.
  This converts "find a function in a 246 MB blob" into "read one pointer".
- **GameMode vtable map** (`ShootingRangeGameMode_C`, instance vtable RVA **0x4599ed8**, 420 slots):
  396 resolve; most are tiny `.data2` overrides. Only slots **0** (0xa0518f0) and **23** (0xc9f9b10)
  reach substantial `.xcode` code. `PreLogin`/`Login` are not identified yet; shape-matching by
  argument registers was inconclusive (a first pass gave a false positive at slot 96 because the
  scanner ran past the function's `ret` into the next function - bound the scan at `ret`/`int3`).
- **Tools fixed:** `tools/profile/refs.py` and `strfind.py` only scanned `.data2`/`.xcode` for
  references, so they found nothing on this build; both now include `.xtext` and `.arch`.
  `procmem` opens its process handle at import - reload it after the game restarts or reads fail at
  the old base. New: `tools/profile/dump_image.py` writes the live image to a PE (ImageBase patched
  to the runtime base) for Ghidra.

## Probing hazards that cost crashes (2026-11-18)

- **Do not dereference a fresh `UNetConnection`.** Reading `conn.State` / `conn.OwningActor` at the
  moment a client connects killed the host twice (crash dumps 15:16:09 and 15:18:56,
  `EXCEPTION_ACCESS_VIOLATION`, 37 UE4SS frames above the game's). `pcall` cannot catch it.
  Reading only array *lengths* (`ClientConnections:GetArrayNum()`, `GameState.PlayerArray:GetArrayNum()`)
  is safe and was enough for every measurement above.
- **Never assign a Lua table to a `TArray` UPROPERTY** (`gm.ConnectedPlayerIds = {...}` kills the
  game instantly). Filling such an array needs native code (`native/arrwrite.c` pattern: point the
  array's Data at a static block, set Num/Max).
- **A probe calling `FindFirstOf` at 1 Hz during a load kills or freezes the second client** (full
  object scan, 30-45 ms each). Re-run with the probe off before blaming the game.
- Harness: the host is shot by its own AI if left alone - `bridge/god.txt` makes it immune.
  `PvEBridge` goes permanently deaf after a world change (its LoopAsync stops after the first
  successful hook), and at the splash it only answers with PvEDirector enabled.

## Reading the bridge with the `lua` verb (2026-11-18)

A bridge line that is not a known verb is run as Lua and answered with `ran: <code>`, which hides
both the result and any error. The `lua <code>` verb is different: it runs the chunk on the game
thread and replies `= <return value>`. Use it for every query.

    bsend.sh bridge 'lua return #(FindAllOf("PlayerState") or {})'
    bsend.sh bridge 'lua local t=FindAllOf("PlayerState") or {} return #t'

`FindAllOf` and `FindFirstOf` work from there; `tostring(obj)` prints `UObject: 0x<address>`, which
is the object address, and the first qword at that address is its vtable - the cheap way to get a
class vtable in a process whose base you have not resolved.

Two probe bugs worth keeping: an empty `FString` is `Data=0 Num=0 Max=0`, so a filter that
requires `Num >= 1` never watches the error buffer it is meant to watch; and re-wrapping a vtable
whose slots still point at your own stubs fails the "does this look like a vtable" check until the
stubs are restored first.

### Client side: the GameInstance vtable is not where the bounce is decided (2026-11-18)

Same probe, pointed at the client (VTH_DIR per instance, because both copies share one DLL). The
client's GameInstance vtable was found without resolving a base: bridge2's `lua` returns
`UObject: 0x...` for `FindFirstOf("GameInstance")`, and the first qword at that address is the
vtable - 245 slots wrapped, 173 of them executable.

Only **12** virtual calls ran during the join, and none is a travel: slots 192/124 are the console
`open` command itself (they receive the URL string), and the rest are ordinary engine plumbing. So
the decision to return to MainMenu happens on another object - the client's PlayerController or
the engine - not on the GameInstance.

Decompiling those 12 targets without a full analysis does not work: Ghidra bounded three of them
as 46-50 KB blobs (no analysis means no function boundaries), so the output is unusable. Any
further client-side work wants either the analysed project or a different measurement, not more
targeted decompiles.

Two process facts learned the hard way: `Get-Process ... Modules[].BaseAddress` returned the
HOST's base for both PIDs, so RVAs computed from it were nonsense - `VirtualQueryEx`'s
`AllocationBase` gave the real one (`0x7FFF0BCF0000` for that client, versus the host's
`0x7FF765060000`, so ASLR really does differ per instance). And the probe's own module-range
check reads 0 "in module" in the client while still finding 173 executable entries, so the gate
now trusts executable pages and a two-thirds ratio rather than my range arithmetic.

## The address puzzle is solved: UE4SS's tostring() is not the UObject (2026-11-19)

`tostring(actor)` in this UE4SS build returns a **wrapper** object, not the UObject. Proof from one
live host, same process:

- `FindFirstOf("ShootingRangeGameMode_C")` and `FindFirstOf("MainPlayerController_C")` both
  stringify to distinct addresses, but **the first qword at both is the same value**
  (`0x7FFF0E766C80`), and `VirtualQueryEx` + `GetMappedFileNameW` put it in **UE4SS.dll**, not in
  the game. That is why every shape check reported "0 in module" and why `obj=` wraps of those
  addresses produced nonsense tables.
- `obj:GetAddress()` returns the real UObject. For the same PlayerController it gives a different
  address, whose first qword is `0x7FF769608738` - allocation base `0x7FF765060000`, file
  `RaidGame-Win64-Shipping.exe`. So the real class vtable is at **RVA 0x45A8738** and everything
  derived from `gbase + rva` was correct all along.

Rules that follow: use `GetAddress()` (or `obj=` with an address that came from `GetAddress`),
never `tostring()`, when a vtable is wanted. `GetClass()` stringifies as `UClass: 0x...` and is
fine for identity, not for addresses.

## Bridge chunks must be one line (2026-11-19)

`bsend`/the probe inbox read a single line, so a Lua chunk containing newlines is truncated at the
first one and the reply is just the echoed code. Multi-statement chunks have to be joined with
spaces. Replies are `HH:MM:SS = <value>`; match `=\s*(.+)$`, and remember actor `tostring` prints
`AActor: 0x...`.
