# UE4SS and engine gotchas

A one-page list of the traps found so far, so they aren't found again by crashing the game. AGENTS.md has the rules
that matter most. This page has the full list, with the issue each came from. Details are in the research log ([../notes/README.md](../notes/README.md)).

## Calls that crash, or that return nonsense

| Trap | What happens | Do this instead | From |
| --- | --- | --- | --- |
| A method on a null or freed object | Native fault inside UE4SS. `pcall` can't catch it. | `valid(x)` (it uses `pve_alive`) before any call. Prefer property reads. | #23, #53, #79, #515 |
| `IsValid()` on a freed object | Reads the freed memory, so it can fault | `valid()` | #53, #128 |
| A UFunction that returns an FString | Junk text (even `Concat_StrStr`) | Read the property (`PlayerNamePrivate`, `TextBlock.Text`) | #200, #268 |
| `GetDataTableRowNames` | Crashes in its out-param write-back | Read rows another way | #232 |
| Out-param calls without `Out.call` | Leaks one Lua registry slot per call | `Out.call` | #1 |
| `Server_MoveLobbyItem`; `GetItemName` from the menu | Crash | `Server_MenuMoveLobbyItem` does nothing; avoid both | the research log ([../notes/README.md](../notes/README.md)) |
| `Interact` on `RaidUseableComp_DropPod01` | Crash | | #251 |
| Hooking `PlaySound2D` | Crash | `SpawnSoundAtLocation` is audible from Lua | #20 |
| Building a TMap struct from Lua | Not possible in UE4SS 3.0.1 | Set the widget fields directly | #85 |
| Growing a TArray from Lua | Unsafe | A native helper (`pve_array_grow`, `pve_shop_add`) | #384 |
| `SetColorAndOpacity` from Lua | The FSlateColor arrives as zeros, so text goes transparent | Set colours before the widget is shown | #301 |
| `InsertChildAt`, `ShiftChild` | Not callable (not Blueprint functions). Reordering children broke PLAY | Add at the end | #296 |
| A widget whose owner isn't a PlayerController | Engine GC crash (hash 03C1C3FF) | `ui.host()` refuses other owners | #499, #545 |
| A UMG card at default visibility | Takes every click | `SetVisibility(4)` (HitTestInvisible) before `AddToViewport` | #568 |
| `PlayerController:ClientMessage` | Never shows on screen in this game | `hints.note`, `hints.flash` | #656 |
| `bIsDying` compared with `== 0` | UE4SS returns a boolean, so it's always false | Test it as a boolean | #45 |
| An empty inventory cell | Reads as a null wrapper that Lua treats as true | `valid()` | #250 |
| FName case | An FName keeps the case it was first created with in a session ("ToolKit" / "Toolkit") | Compare case-insensitively | #243 |
| `GetCash()` at launch | Reads $0 until the profile has loaded | Wait for the profile | #653 |
| `tostring(actor)` | A wrapper's text, not the address | `GetAddress()`. It returns 0 for a hook's `self` | #26 |

## Hooks

- Post-callbacks never run on `ExitMenu_Open`. The input-event pre-callback runs after the Blueprint body (#41, #64).
- Hooks on RPCs with FText parameters never run (#8).
- A hook placed in the lobby doesn't fire in a raid: register it again when the function changes (#64).
- A hook registered from a bridge probe lives until the game restarts.
- `ExecuteInGameThread` never runs in this game. Game-thread work runs from hooked `ReceiveTick`s
  ([ENGINE_LAYOUT.md](ENGINE_LAYOUT.md)).
- `EnableHotReloadSystem = 0`: Ctrl+R reloaded the mods in the middle of fights (#106).

## Things that can't be driven from Lua or the bridge

- Synthetic mouse drags don't move inventory items. A synthetic F or `ServerInteract` doesn't pick items up. A real F
  at the helm is needed; tests use `pc:Possess(ship)`.
- Simulated clicks don't reach the game while another window has focus (#301).
- `FrigateDocking` from Lua errors. Teleporting a ship into a dock doesn't dock it (#70).
- Airlock `Interact` from Lua does nothing, and airlock chambers are not on the navmesh (#652).
- The game has no "inventory open" flag.
- `Force_RefreshPlayerLook`, `RefreshMenuPlayerActor` and `OPENED_GearMenu` do nothing. The lobby character redresses
  only through `SIGIS_MainOverlay_C:CoreMM_Tab_Pressed(1)` (#29).

## Crash catalogue (by PCallStackHash)

Compare a report's `PCallStackHash` with these first. [AGENTS.md](../../AGENTS.md) explains how to read a report.

| Hash | Cause | Fix |
| --- | --- | --- |
| 7952771C... | Null WorldSettings in `CreateGameModeForURL` during `LoadMap`: a rooted render target's outer chain kept the lobby world alive | Create it in the game instance; `pveRoot` refuses world-owned objects (#133) |
| 99326A28... | A freed turret read after GC (a destroyed actor stays valid until GC) | `valid()` before reads, prune cached lists (#191) |
| 5EB5779D... | LowLevelFatalError "Could not find SuperStruct FrigateInside_DefaultScout_C": a child interior loaded while its parent was mid background load | Load the parent package blocking first (`CFG.INSIDE_PARENTS`, #192) |
| 03C1C3FF... | Lobby GC crash after a raid: a freed `DebugInfo_Widget_C` still referenced by a mod panel | Build 41, #545. Reproduce with `obj gc` after landing (~65 %) |
| UE4SS `+4baaaf` | `IsValid` reading a freed object | `pve_alive` (#53) |

Bisecting a crash that happens in about half of runs needs 6-8 runs per commit. 1-3 runs gave wrong answers (#499).

## Offline, the game is the authority

Code written for a client never runs offline:
- Native `OnRep_*` callbacks don't run on the authority. Call the `OnRep_*` yourself (`OnRep_HasSpaceSavage`, the
  bolt door's `OnUnlocked`).
- BeginPlay timers on a "not HasAuthority" branch never start. Start them with `K2_SetTimer` (pod `Timed_BreachCheck`,
  rotating props `LoopThisActor`, broken machinery `DoAnEvent`, interior engine sound FadeIn).
- Role gates (`GetLocalRole() != 3`) aren't patched by `pve_bp_jump` and don't show in `bpbranch.py`. Search the dumped
  bytecode for `GetLocalRole`.
- Native hooks on `OnDeathEvent`, `HealthChanged` and `OnRep_Health` didn't fire for turrets. `NetOnDeathEvent` did.
- Native cosmetic paths patched in `pvepatch.c` (weapon fire, impacts, recoil) play on every shot, for example the MG42
  burst sound (#509).

Examples: [SALVAGE_CHAIN.md](SALVAGE_CHAIN.md), [SPACE_OBJECT_DEATH.md](SPACE_OBJECT_DEATH.md),
[OFFLINE_AUDIT.md](../../OFFLINE_AUDIT.md).
