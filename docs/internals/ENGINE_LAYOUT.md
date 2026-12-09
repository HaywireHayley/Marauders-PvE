# Engine layout reference (RaidGame-Win64-Shipping, UE 4.26.2)

The addresses and struct offsets the native helpers and the Lua mods rely on, in one place. Before probing the engine,
check here first. Before you trust an entry, check its source tag. Everything here is for the current Steam build. After a
game update, re-check each RVA (the native patches check the original bytes and skip themselves when they differ).

| Source | Meaning |
| --- | --- |
| Measured | Read live from the running game (procmem.py, the bridge, a native helper) and cross-checked. |
| Code | Used by committed code that works in game today (the file is named). |
| Guess | Inferred, not shown. Don't build on it without checking. |

RVA = offset from the exe's base (`GetModuleHandleW(NULL)`). The exe is Denuvo-protected: the code is readable in
memory, but static scans of the file on disk miss things.

## UE4SS settings this game needs

- Override the engine version to **4.26**, not 4.27. With 4.27, UE4SS calls vtable slot 68 (a stub that returns 2) for
  ProcessEvent, so every UFunction call from Lua does nothing and returns zeros. (Measured)
- `UObject::ProcessEvent` is vtable slot 67 (+0x218), at RVA 0x1c35330. ProcessInternal is at RVA 0x1c356e0. (Measured)
- `ExecuteInGameThread` never runs, because the ProcessEvent hook fails ("unable to resolve JMP"). Game-thread work is
  queued and run from hooked Blueprint `ReceiveTick`s instead (`MainPlayerController_C` in raids, `MM_CoreMissions_C` in
  the menu). (Measured)
- UE4SS exports no Lua C API, and Lua can't turn an address back into an object. (Code: `native/pvefast`, `native/pvepatch.c`)

## Global tables

| What | RVA | Notes | Source |
| --- | --- | --- | --- |
| GUObjectArray chunk table | 0x58e7538 | `FChunkedFixedUObjectArray`: chunk pointer table at +0, NumElements at +0x14; 65536 items per chunk | Code: pvefast, pvepatch.c |
| FName pool | 0x58ceb40 | 4.26 FNameEntry header: length = hdr >> 6 | Code: tools/offline-audit/fname.py |
| GMalloc | 0x58aee70 | "binned2" (vtable[18] returns the name); Malloc = vtable[2], Free = vtable[6] | Code: pvenative.c |

## FUObjectItem (24 bytes)

| Offset | Field | Source |
| --- | --- | --- |
| +0x0 | `UObject*` Object | Code |
| +0x8 | int32 Flags: PendingKill 1<<29, Unreachable 1<<28, RootSet 1<<30 | Code (`pve_root` sets RootSet) |

An object is live when its InternalIndex slot holds the same pointer and the flags aren't PendingKill or Unreachable.
Every native helper checks this before it touches an object Lua passed in.

Anything you load and keep for later has to be **rooted**. Lua tables are no GC roots, and a preloaded sound that
wasn't rooted was freed and crashed the game.

## UObjectBase and UStruct

| Offset | Field | Source |
| --- | --- | --- |
| +0x08 | EObjectFlags (ClassDefaultObject 0x10, ArchetypeObject 0x20) | Code: pvefast |
| +0x0C | InternalIndex | Code |
| +0x10 | ClassPrivate | Code |
| +0x18 | NamePrivate (ComparisonIndex u32, then Number) | Code |
| +0x20 | OuterPrivate | Code |
| UStruct +0x40 | SuperStruct (shipping: struct-array IsChildOf, so it sits after UField and FStructBaseChain) | Code: pvefast `is_a` |

`FindAllOf` leaves out class default objects, archetypes, and anything whose outer chain is one of those. A native
count has to skip the same objects to match it (#664).

## Property offsets

Look them up through reflection once (`cls:ForEachProperty`, `GetOffset_Internal`), never hard-code them. See
`propOffset` in `mods/PvEDirector/Scripts/bots.lua`. The offsets read that way today include Actor.RootComponent,
SceneComponent.ComponentVelocity and RelativeLocation, SkeletalMeshComponent.AnimScriptInstance and
GlobalAnimRateScale, and CharacterMovementComponent.MaxWalkSpeed. (Code)

Fixed offsets that are used and aren't reflected:
- `USIGISInventoryComponent::InventoryContainerSizes` +0x128 (Code: pvenative.c)
- `FPakPlatformFile.ExcludedNonPakExtensions` TSet at +0x60, Data.Num at +0x68 (Code: `pve_loose_assets`, see [PAKS.md](PAKS.md))

## Calling Lua from a DLL without a Lua API

The helpers are loaded with `package.loadlib(path, "<export>")` and called as Lua C functions. They read and write the
Lua 5.4 stack directly:

| Field | Offset | Source |
| --- | --- | --- |
| `lua_State.top` | +0x10 | Code |
| `lua_State.ci` (its first field is the called function's slot) | +0x20 | Code |
| StackValue size | 16 (8-byte value, then the type tag) | Code |
| Integer type tag | 3 (`LUA_VNUMINT`) | Code |

Only integers cross the boundary: floats are passed scaled (x100, x10000). A C function always has LUA_MINSTACK free
slots, so pushing a few results needs no stack check. (Code: `push_int` in pvefast, `pushInt` in pvepatch.c)
