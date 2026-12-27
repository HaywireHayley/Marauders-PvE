# Guide for AI agents

Start with [README.md](README.md) ("For developers": how it works, folder map, setup) and
[CONTRIBUTING.md](CONTRIBUTING.md) (ground rules). Everything else the project knows is in [docs/](docs/README.md):

| Where | What | When to read it, when to write it |
| --- | --- | --- |
| [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md) | Open bugs and investigations, what's known, the next step | Before working on a bug. Update it when you learn something or fix one. |
| [docs/DECISIONS.md](docs/DECISIONS.md) | What was decided in issue threads and why, rejected options | Before proposing a feature. Add a row when a thread settles something. |
| [docs/RELEASING.md](docs/RELEASING.md) | The release steps, and what to do when players report UP TO DATE or CAN'T CHECK | **Before building or publishing a release, or answering an update-button report.** Follow it in order; add any new failure to its table. |
| [docs/notes/](docs/notes/README.md) | The research log, one file per system (raids, ai, rivals, space, crew, weapons, performance, crashes...) | Before changing a system, read its file. After, add a dated section at its end: the issue number, what was verified and what wasn't. |
| [docs/internals/](docs/README.md) | Reference pages: call chains, number tables, engine layout, [UE4SS_GOTCHAS.md](docs/internals/UE4SS_GOTCHAS.md), [PERFORMANCE.md](docs/internals/PERFORMANCE.md) | Before probing the engine. Write one when a finding needs a table or diagram. |

Most sessions don't read the issue tracker: when an issue thread settles something, put it in one of these.
`NOTES.md` at the top of the repo is now only an index from old section titles to their files in docs/notes/.

## Ground rules (from CONTRIBUTING.md, restated because they're the ones that matter most)
- Offline only. Nothing here may touch live Marauders matches or servers.
- Never commit game files, extracted assets, the pak key, captures, logs, crash dumps or saves. `.gitignore` covers the
  usual paths; if `git status` shows one anyway, leave it unstaged and say so.
- Leave the game folder stock: closing the game through the launcher does it, otherwise
  `powershell -NoProfile -File scripts\mode.ps1 online`.

## Git and GitHub
- `upstream` is HaywireHayley/Marauders-PvE (the parent: PRs and issues go there); `origin` is the contributor's fork.
- Sync before starting: `git fetch upstream && git merge --ff-only upstream/master`, then push master to origin.
- One branch and one PR per issue (`fix/<issue>-<slug>`, `feat/<issue>-<slug>`), opened against upstream `master`
  with `Fixes #N`. The PR body says what was wrong, what changed, and how it was tested, including what was **not**
  tested in game.
- Release notes (CHANGELOG.md) come from `python scripts/changelog_prs.py`, not from memory: it lists every PR merged
  since the last release and flags the ones the changelog doesn't mention yet (by PR or issue number). Each bullet
  names its PR or issue, and work by anyone but the maintainers says "thanks <user>" (#199).
- CI (`.github/workflows/check.yml`) runs `scripts/luacheck.py` on every Lua file and compiles every Python file.

## Checks before a PR
- Lua: `python scripts/luacheck.py <files>` (needs `pip install lupa`). Syntax, and **headroom under Lua's 200-locals
  limit**: each file's top level must keep 20 locals to spare (it prints how many).
- Where new code goes: in the module that owns that system (`bots.lua` soldiers, `playareas.lua` where bots may go,
  `loadout.lua` your gear in and loot out, `launch.lua` matchmaking and the loading veil, `space.lua` space maps,
  `debugactions.lua` the F9 buttons; rival crews: `rivals.lua` the brain and public API, `rivalcrews.lua`, `rivalships.lua`,
  `rivalbodies.lua`, `rivalcombat.lua`; plus `crew.lua`, `minimap.lua`...), or a new module with
  the same shape (`local M = {}`, `M.init(ctx)` taking main's helpers, `M.setRaid(r)` if it reads the per-raid table
  and listed in main.lua's `shareRaid`, `return M`). `main.lua` keeps only the director: CFG, onTick, update, hooks and
  keys (121 of its 200 locals in use, 2026-11-22). No globals to dodge the limit.
- Python: `python -m py_compile <files>` and `python -m ruff check .` (`ruff.toml`: real mistakes, not layout; CI runs it). Launcher changes: `python launcher/test_ui.py [screenshot folder]` (Windows;
  temporary saves, every dialog, keyboard, 150 % scaling). Background threads in the launcher call `self.ui(fn)`,
  never Tk directly. Linux tooling: `python3 scripts/test_pvemode.py`.
- Updater (`launcher/update.py`, `tools/release/`): `python launcher/test_update.py`, and `check_updater.py --local` on a build.
  Its errors must reach the player as words: a bare None hid the cause of two outages.
- In game is the real test. Use a throwaway save (the launcher's new-save dialog, "lots of gear" for a cheat save),
  never the user's main save. The game copies `mods/` at launch, so Lua changes need a relaunch.

## Talking to the running game
- `scripts/send.sh "status"` / `"lua <code>"` (Git Bash) go through the PvEBridge mod; replies land in
  `bridge/out.txt`. `"lua"` code runs on the game thread.
- **A bad probe crashes the game.** Calling a method on a null or freed object wrapper faults natively inside UE4SS,
  and `pcall` can't catch it. Check `o ~= nil and o:IsValid()` before any method call, prefer plain property reads,
  and don't call `GetClass()` or `ForEachProperty` on function parameters.
- **A UFunction's FString return value is junk through UE4SS** (`GetPlayerName()`, even `Concat_StrStr`): read the
  property instead (`PlayerNamePrivate`, `TextBlock.Text`). It once passed for a "garbled names" bug (#200).
- Logs after a session: `backend/last_game.log` (the mod), `backend/server.log` (the Nakama stand-in).

## Engine pitfalls that already cost crashes
- **Offline the game is the authority.** Native `OnRep_*` callbacks and client-only branches never run, so Blueprint
  effects hung on them (doors, panels, prompts) silently don't happen. Call the `OnRep_*` yourself or patch the branch
  (examples: salvage, #134; salvage scan timer in `native/pvepatch.c`).
- **Kept references go stale.** Objects freed by map travel or streaming crash whatever touches them later; check
  through `valid()` (it uses `pve_alive` before `IsValid`) and drop per-world state on world change (#53). That includes
  pointers the game keeps in properties (`turret.ControllerHere`): `valid(x)`, never `x:IsValid()`, on those.
- **Never `pve_root` anything whose outer chain reaches a world.** A rooted object keeps its outer alive, and
  `CreateRenderTarget2D(ctx)` / `NewObject(ctx)` make the world context object the outer; a leaked world comes back
  broken on the next map load (#133). Use the game instance as the context for anything kept across maps. The
  director's `root(object)` (main.lua `pveRoot`) refuses and logs world-owned objects; pass it the object, not an address.

## Reading crash reports
- Player reports (`MaraudersOffline-report-*.zip`) hold `crash/CrashContext.runtime-xml`, the minidump and both logs.
  Extract each into its own empty folder. Compare `PCallStackHash` first: the same hash means the same crash however
  the players describe it.
- Frames are `module + offset`; disassemble `RaidGame-Win64-Shipping.exe` (path in `config/game_path.txt`) at that RVA
  with capstone. `tools/profile/disasm.py` reads live memory; static reads map the RVA through the PE section table.
  String references nearby (`"GAME="`, `"Salvage"`) usually name the engine function. A UE4SS frame with Lua frames
  above it is mod code; one with only game frames above it is UE4SS passing a hooked call through.
- Crash reports and logs can contain players' account IDs: don't paste those into issues.
