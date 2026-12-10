# Research from contributors

This folder is for findings from people outside the core team: reverse engineering, measurements, tests in game, and
comparisons with other projects. You don't need write access to the repository to contribute.

## Two ways to send research

- **An issue:** open one with the **Research finding** template. A maintainer files it here and credits you.
- **A pull request:** copy [TEMPLATE.md](TEMPLATE.md) to `research/<topic>.md`, fill it in, and open a PR
  (the ground rules are in [CONTRIBUTING.md](../../CONTRIBUTING.md)).

When a finding is confirmed and the mod uses it, it moves into `internals/` (or into an existing page there) and the
note here links to it.

## Rules

- **Offline only.** Nothing here may be used against live servers, Easy Anti-Cheat or other players.
- **No game files, decompiled dumps, the pak key, or account data.** Describe what you found (an address, a struct
  layout, a call chain) instead of pasting the dump.
- **Tag every fact with its source:** Measured, Code, Hooked, or Guess. A guess is welcome as long as it's labelled.
- **Give the game build** the finding was made on. RVAs change with updates.

## Wanted

- Pak signing: see the open questions in [PAKS.md](../internals/PAKS.md).
- Frame rate reports: a `bridge/profile.txt` from a PC that gets low fps (#664).
- Anything in [ENGINE_LAYOUT.md](../internals/ENGINE_LAYOUT.md) tagged Guess.

## Notes

| File | Topic | By | Status |
| --- | --- | --- | --- |
| (none yet) | | | |
