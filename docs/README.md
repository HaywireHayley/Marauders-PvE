# Docs

Everything the project has learned, next to the code. The research log, with the reasoning, measurements and dead ends,
is in [notes/](notes/README.md), one file per system.

## Start here (state of the project)

Much of what was learned lives in issue threads. These pages pull it together, so you don't have to read the issues:

| File | What it covers |
| --- | --- |
| [KNOWN_ISSUES.md](KNOWN_ISSUES.md) | Open bugs and investigations, what is already known about each, and the next step. |
| [DECISIONS.md](DECISIONS.md) | Choices made in issue threads and why, rejected options, the co-op/server options, the wishlist. |
| [GRAPHICS.md](GRAPHICS.md) | DX12, upscaling (TAAU, sharpen), OptiScaler, ReShade, Special K: what was tested and what to tell players. |
| [RELEASING.md](RELEASING.md) | The release steps, the updater checks, and what to tell players whose update button fails. |
| [LINUX.md](LINUX.md) | Linux, Steam Deck and Proton: how it starts, the UE4SS fix, what's verified, collecting logs. |
| [notes/](notes/README.md) | The research log, one file per system: every finding with its reasoning, measurements and dead ends (it used to be NOTES.md). |

## internals/

How the game works inside, read out of the running game: chains of calls with flowcharts, number tables, what is still
unknown. Each file tags its facts by source: measured live, read from Blueprint bytecode, hooked, or a marked guess.
A reference here is for a chain or a table too big for a research-log section, written so the next person does not have to
probe the same system again.

| File | What it covers |
| --- | --- |
| [SALVAGE_CHAIN.md](internals/SALVAGE_CHAIN.md) | Salvage from wreck to hold to airlock, offline behaviour, docking, the purge guard, how a refusal is shown on screen. |
| [DAMAGE_REFERENCE.md](internals/DAMAGE_REFERENCE.md) | How a shot becomes damage on a bot: health, hit zones, every vest and helmet rating, base damage per gun, shotguns. |
| [SHIP_DAMAGE_AND_REPAIR.md](internals/SHIP_DAMAGE_AND_REPAIR.md) | How hull damage becomes the engine gauge, fires and alarm inside a ship, how the extinguisher and torch mend a hull, and why a taken ship got none of it. |
| [POD_BREACH.md](internals/POD_BREACH.md) | What the game runs when a pod breaches a ship or a static location, the cinematic that never plays offline, the pod's own breach animation, and what the mod adds. |
| [KEEPING_A_SHIP.md](internals/KEEPING_A_SHIP.md) | How the ship you flew gets back into the hangar: the gate, the F9 button and the other ways out, the saved row and name, and what the stash does through it. |
| [SPACE_GATE.md](internals/SPACE_GATE.md) | When the space gate arrives, why the on screen countdown disagreed with it, the launcher's Space gate setting, and the test record. |
| [LAUNCHERS.md](internals/LAUNCHERS.md) | The 40mm launchers: the twin round and the barrel burst, the China Lake direct hit, armour, the dead bot nudge, the quick fire flash, and the walking burst that is still not understood. |
| [BULLET_IMPACTS.md](internals/BULLET_IMPACTS.md) | How a shot becomes an impact effect: the pool of impact actors, why no bullet holes appeared offline, how the mod stamps them, surfaces, settings, cost. |
| [RECOIL.md](internals/RECOIL.md) | How the game kicks the view for every gun, hip and aimed, the measured numbers for the single shot guns and pistols, and how recoil.lua makes every gun kick what its data says. |
| [IMPACT_SOUNDS.md](internals/IMPACT_SOUNDS.md) | Why a shotgun's boom got cut at a close wall, the shared impact sound limit, the experiments, and the cap that fixes it. |
| [ENGINE_LAYOUT.md](internals/ENGINE_LAYOUT.md) | Addresses and struct offsets the helpers rely on: GUObjectArray, UObject and UStruct, UE4SS settings, the Lua stack layout native helpers use. |
| [PAKS.md](internals/PAKS.md) | The game's pak, signing, what loading our own content has tried, the test pak, and the open questions. |
| [PERFORMANCE.md](internals/PERFORMANCE.md) | Reading a stutter report, what engine calls cost, the profiles on record, raid load time, the Rust decision. |
| [UE4SS_GOTCHAS.md](internals/UE4SS_GOTCHAS.md) | Calls that crash or return junk, hook quirks, what can't be driven from Lua, the crash catalogue by hash, the offline-authority pattern. |
| [NATIVE_HELPERS.md](internals/NATIVE_HELPERS.md) | Every native DLL export the Lua side can call, and what it is for. |

## research/

[research/README.md](research/README.md): findings from contributors outside the core team, sent as an issue (the
"Research finding" template) or a pull request from [TEMPLATE.md](research/TEMPLATE.md). Confirmed findings move into
`internals/`. [RESEARCH_LOOP.md](RESEARCH_LOOP.md) covers how to test and probe the running game: the bridge, the switch
files, and which log lines to read.

## lore/

[lore/README.md](lore/README.md): the setting for anyone writing in-world text (notes, loading-screen lines, radio,
trader patter, contract briefings). It keeps what the game says, what fans have guessed and what this project adds
apart. `fragments/` holds short in-world documents, plus `loading_lines.md` and `contracts.md`. None of it is in the game
yet: how to show it is the lore proposal issue.

## Players

- [VR.md](VR.md): playing in VR with UEVR (community, experimental): quick start, settings, known limits.
- [COOP.md](COOP.md): co-op setup and troubleshooting.

## Older references

Two older references still sit at the top of the repo, written by the maintainers: [OFFLINE_AUDIT.md](../OFFLINE_AUDIT.md)
(code that never runs offline) and [AI_DESIGN.md](../AI_DESIGN.md). They can move into `internals/` when the maintainers
want that.

Adding one: give it its own file in `internals/` when a finding needs a diagram or a table, tag each fact with its
source, add it to the table above and link it from the research-log section in `notes/` that explains why. Game files, decompiled
output, bytecode dumps and the pak key never go in here (see CONTRIBUTING.md); describe what was found instead of
pasting the dump.
