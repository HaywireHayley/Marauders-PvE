# Research log

The project's research log, split by system. It used to be one file, NOTES.md (6400 lines), which is now an index of where
each old section went. Each file keeps its sections in the order they were written: the reasoning, measurements, dead
ends and what was or wasn't tested.

Before changing a system, read its file. After, add a dated section at the end of the file it belongs to (issue
number, what was verified and what wasn't). When a finding is settled and needs a table or a diagram, write it up in
[../internals/](../internals/) and link it from the log.

| File | Covers | Sections |
| --- | --- | --- |
| [project.md](project.md) | Project: goals, rules, layout, structure, releases: The project's own history: goals and ground rules, the repository layout, code-structure refactors, release builds, the startup video and splash, and key bindings | 20 |
| [engine.md](engine.md) | Engine and tooling: UE4SS in this game, the native helpers' beginnings, reading the exe, bridge probing technique and its hazards | 10 |
| [backend.md](backend.md) | Backend: the Nakama stand-in: Capturing the live backend, the local stand-in, guilds, the gift box, save repairs and robustness | 11 |
| [launcher.md](launcher.md) | Launcher and settings: The launcher, saves, settings pages, window mode, raid length, stash size and crew gear | 8 |
| [linux.md](linux.md) | Linux, Steam Deck and Proton: Summary: [../LINUX.md](../LINUX.md) | 4 |
| [coop.md](coop.md) | Co-op: Hosting and joining: the long join investigation, the PNAME fix, joiner fixes | 15 |
| [raids.md](raids.md) | Raids, inventory, loot and progression: Raids offline, loadout and extraction, inventory and stash, key cards, quitting, contracts and missions, raid conditions and timers, traders, end screens, the F9 debug menu | 41 |
| [weapons.md](weapons.md) | Weapons, damage and tools: Guns firing offline, damage and armour, recoil, shotguns, 40mm launchers, bullet holes, the blowtorch | 17 |
| [ai.md](ai.md) | AI soldiers and guards: The director's soldiers: brain, animation, cover, factions, station guards, tuning and presets, civilians, barks | 36 |
| [rivals.md](rivals.md) | Rival crews and ships: Rival crews (rivals.lua and its modules): ship combat, docking, boarding, stealing and keeping ships, turrets and gunnery, ship speed and repair | 28 |
| [space.md](space.md) | Space maps, stations and interiors: Space raids: matchmaking into your ship, flying and docking, the space gate, loading, pods and breaching, stations and interiors, mines, salvage, the minimap, level props | 33 |
| [crew.md](crew.md) | Your crew: Hired AI teammates: hiring, the lobby, gunnery, orders, gear and dismissal | 12 |
| [looks.md](looks.md) | Looks: outfits, women's versions, voices: Cosmetics, the women's meshes, hidden outfits and the Blood Raider | 9 |
| [performance.md](performance.md) | Performance log: Every frame-time and hitch investigation, in order | 20 |
| [crashes.md](crashes.md) | Crashes: Crash investigations | 6 |
