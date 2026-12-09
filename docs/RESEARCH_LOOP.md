# Testing and probing the running game

How the maintainers test changes and read things out of the running game, so contributors can reproduce findings. The
setup is in [README.md](../README.md#setup). Use a throwaway save for tests, and put the game folder back to stock when
you're done: `powershell -NoProfile -File scripts\mode.ps1 online`.

## Start and stop

```powershell
powershell -NoProfile -File scripts\mode.ps1 offline
powershell -NoProfile -File scripts\launch-offline.ps1
```

`bash scripts/waitfor.sh "<regex>" <seconds>` waits for the bridge to report a matching status line (for example
`MainMenu` or `pawn=PlayerPawn`).

## The bridge (mods/PvEBridge)

`bash scripts/send.sh "<command>"` writes `bridge/cmd.txt`. The reply lands in `bridge/out.txt`.

| Command | What it does |
| --- | --- |
| `status` | World, game mode, player controller and pawn |
| `find <Class>`, `get <Class> <Prop..>` | List objects and read properties |
| `spawn <ClassPath> [dist]` | Spawn an actor in front of you |
| `dump`, `sdk`, `usmap`, `actors` | UE4SS dumps (they stay local: never commit them) |
| `lua <code>` | Run Lua in the bridge's own state. End with `return`, or the reply is an error. It can't see PvEDirector's modules |
| anything else | Runs as a console command |

## Switch files in `bridge/` (PvEDirector reads them)

| File | Effect |
| --- | --- |
| `god.txt` | God mode while the file exists |
| `debug_cmd` | Runs an F9 debug-menu action by id (`soldier`, `extract`, `gates`, `attack`, ...; see debugactions.lua) |
| `profile_on` | Full per-section profiler, written to `bridge/profile.txt` |

## Logs worth reading

Everything goes to `UE4SS.log` in `<game>/RaidGame/Binaries/Win64/`:
- `frames:` every 10 s: frame count, worst gap, and the mod's slowest sections.
- `[rivals] slow update`: a long director update, split into steps (for example `newMap:catalog`).
- `aboard after Ns`: how long a raid took to load.

Logs can hold account IDs from the live game. Read them, but quote only the lines you need, and never attach a whole log
to an issue.
