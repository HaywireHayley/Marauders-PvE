# Performance: how to measure, what things cost, what was decided

Frame time and load time, gathered from #2, #37, #105-#113, #336, #521, #543, #552, #601, #628, #650 and #664-#672.
The dated sections in the research log ([../notes/README.md](../notes/README.md)) hold the details ("Frame-time audit", "Steady 30-60 ms raid hitches", "Native census in
Rust", and others).

## Reading a "the game stutters" report

1. Read the `frames:` line in `UE4SS.log` (every 10 s): frames, worst gap, frames over 50/100/200 ms, the director's
   worst tick and average, the slowest sections, the object scans and their cost, and the Lua heap.
2. If the director's worst tick matches the worst gap, the mod caused it. The slowest section names the module. If the
   gap is much larger than the director's worst tick, it is the engine, a native call or the GPU.
3. Slow director updates log `[rivals] slow update N ms:` with the costly steps (at most once per 30 s).
4. For a full breakdown, create `bridge/profile_on` (polled every 3 s, so it works mid-raid). The output goes to
   `bridge/profile.txt`. Ask a player for that file when you can't reproduce the problem.
5. Lua's garbage collector pauses show up as a different step each time. Look for code that makes tables or UE4SS
   wrappers every frame.
6. `aboard after Ns` is the raid's load time.

Profiles in a test: [RESEARCH_LOOP.md](../RESEARCH_LOOP.md) shows how to launch, start a raid and spawn soldiers
from the bridge.

## What things cost (measured on the maintainer's PC)

| Call | Cost | Notes |
| --- | --- | --- |
| `FindAllOf` / `FindFirstOf` | 40-80 ms on space maps, 13-26 ms in the lobby | Walks every object and makes wrappers. Use census.lua. |
| `FindAllOf("MaterialInstanceConstant")` | ~300 ms | #601 |
| `StaticFindObject` / a path lookup that finds nothing | 15-28 ms | Walks every object. Forget paths that are gone (#112: 10 fps to 90 in raids). |
| `IsInputKeyDown` | ~0.9 ms a frame | #543 |
| A full stash grid read (424 cells) | up to 987 ms | #552: now sliced at 2 ms per frame |
| Out-param call without `Out.call` | leaks one Lua registry slot per call | #1 |
| PGOS friends timer (Steam friends list) | ~150 ms a second | #113: stubbed |
| Native census `pve_count` | 3-5 ms | Against 20-26 ms for FindAllOf (#668) |

Rules that follow:
- No `FindAllOf` in per-frame code. Use `census.lua`: lists kept per world, native-counted, and the WATCH classes kept
  current by `NotifyOnNewObject`.
- `NotifyOnNewObject` only works for classes loaded when it is registered. Register a native parent class
  (`RaidSpaceshipInside`, `RaidSubNodeActor`, `RaidRepActor`) to catch its Blueprint subclasses.
- No per-frame tables or wrappers for bots. `pve_bot_read` and `pve_anim_write` (pvefast.dll) exist for that reason.
  The garbage made the collector freeze the game for 100-230 ms about once a second in fights (#336).

## Profiles on record (#664, 2026-12-08)

| Run | Result |
| --- | --- |
| Space_Alpha, idle on your ship, ~200 s | 51-60 fps for the first 30 s, then 85-90. No gap over 100 ms after warm-up. Each section costs about 1 % of frame time or less. |
| A fight, 8 F9 soldiers, ~130 s | 76-88 fps, one gap over 100 ms. All the mod's per-frame code together is about 9 % of frame time. `aim` is the largest section at about 1.7 %. |
| DX11, DX12 and Special K, idle | The same hitch pattern on all three, so not rendering ([GRAPHICS.md](../GRAPHICS.md)) |

The "10 fps" reports from players have not been reproduced. A `bridge/profile.txt` from a player's PC is needed.

## Raid load time (#664, #669-#672)

The new-map step of the rivals update runs just before the loading screen lifts, so it adds to the load and doesn't
freeze play. `[rivals] slow update` splits it into `newMap:catalog`, `newMap:survey` and `newMap:pois`.

| Change | Before | After |
| --- | --- | --- |
| Looks catalog kept for the session (#670) | Raid 2: freeze 5208 ms, aboard after 26 s | 361 ms, 12 s |
| Lobby preloads the looks in ~11 s (#670) | First raid: `newMap:catalog` 4450 ms | 2 ms (if the lobby was open ~11 s) |
| Survey geometry kept per map (#672) | `newMap:survey` 296 ms | 108 ms (second raid on the map) |

Left: `damageFx` (140-180 ms) at raid start, and three ~50 ms object walks in the survey.

## Rust and native code: what was decided (#664)

- The cost is in crossing from Lua into the engine through UE4SS (object scans, wrappers, garbage), not in running Lua.
  A full rewrite in Rust would win back at most the mod's ~9 % of frame time. Dropping Lua is not justified.
- Port a section only when a profile shows it above about 2 %. Candidates today: `rivalsFrame`, `tags`.
- Moving the C helpers to Rust is safety work, not speed. Do it when touching them anyway.
- Lua can't turn an address back into an object, so native code can return counts, numbers and fingerprints, not
  objects. See [NATIVE_HELPERS.md](NATIVE_HELPERS.md) and [ENGINE_LAYOUT.md](ENGINE_LAYOUT.md).

## Open

- #514: a 54 s freeze on the Red Baron's frigate (build 37). The director's worst section was 944 ms, so the engine or
  a native call is the cause. No minidump.
- #369: after an inventory swap, the worst frame goes from ~15 ms to ~175 ms about once a second, outside every timed
  section. Loot-menu freezes were reported by 5+ players and never reproduced.
- #295: stutter every ~1.5 s while hurt (RTX 4060). Not reproduced twice. The crash-folder hang showed the render thread
  inside the NVIDIA D3D11 driver, probably waiting on the GPU (unconfirmed).
