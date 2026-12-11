# Known issues and open investigations

Open problems, with what has already been learned, so a new session doesn't start from zero. The issue is the place
for new reports. When one is fixed, delete its row here and add a dated section to the research log ([notes/README.md](notes/README.md)). Last reviewed 2026-12-10,
from issues and PRs updated since 2026-11-10.

## Inventory and saves

| Issue | Symptom | What is known | Next step |
| --- | --- | --- | --- |
| #308, #307, #400 | "NOT ENOUGH SPACE" with room free; dropped items that can't be picked up; one bag in two slots | The stuck cell is a stale slot-widget `Item` pointer (#249/#250), cleared by `invsync.lua`. The game itself leaves stale cells (7 in a fresh lobby). `Server_ValidateEquippedInventory` doesn't clear them. Not required: a co-op host (a non-host reported it too). On a clean save, Discard, DropInHud, SwapItem, MoveItem and the LOADOUT redress stacked nothing. A relaunch refreshes the lobby view. | The refusal log added by #310 (standalone/server, duplicate GUIDs, items per container). Hook `Client_NoSpaceInInventory`, `Client_Remove*Loot*`. |
| #370, #554 | After a space-gate extraction, stash rewritten or a stolen ship and its cargo gone | The game wrote 386 inventory objects in one PUT (duplicates of stash contents). The stand-in now refuses exact twins, drops twins at start-up and lists parents before contents (#373, [backend/README.md](../backend/README.md)). Why ExtractedLoot carries the stash is unknown. | `server.log` PUT lines and `last_game.log` from a gate extraction with full bags. For #554: steal a ship, store items, gate out, take it into a second raid, gate out. |
| #555 | DAMAGED save | Recovery works (#562, #565, #618). Cause unknown; a game-thread hang on quit (hash 00C4D71F...) happened just before. | Get the player's save folder, not only the report zip. |
| #594, #595, #607, #608 | Worn bags can't be folded or stacked | Unknown whether the item table has a stack-size field and whether the backend round-trips it. | Probe the item row. |
| #575 | Stash above 25 rows | 25 is the game's cap; the launcher clamps to 10-25. The grid wraps past 256 cells (NOTES). | Check whether the widget and backend accept more. |
| #662 | A bought ship made active still launches the Rustbucket | Buy and SET AS ACTIVE SHIP verified working (equip true, in loadout.json, the mod picks it). Two ships active at once now launches the newest (build 63); the launch logs `your ship: <row>`. | The reporter's `last_game.log` (`your ship:` line) and `server.log` (`ships are set active`). |

## Combat and AI

| Issue | Symptom | What is known | Next step |
| --- | --- | --- | --- |
| #556 | Shotgun falloff | Player pellets: 100 % to 15 m, linear to 30 % at 40 m (#583). Bot pellets use the native trace. A bot shot traces its 10 pellets one per frame, spread wide when not aiming (docs/notes/weapons.md, 11 Dec). | Probe an AI-fired shotgun at 10, 30 and 60 m. |
| #509 | MG42 sounds like a burst per bullet | One shot plays `Shoot_Burst_MG42_Cue` (a multi-shot recording) because pvepatch NOPs the Authority check in `SimulateWeaponFire`. A flag exists, off by default. | Test the flag in game; check Bren and DP28. |
| #519 | Everyone but the player dies after a second crew breaches | Repro was negative: the boarders only damaged each other, no vacuum damage. Likely a three-way fight. | A report zip. |
| #520 | Can't aim a manned ship turret | Probably a client-only branch or `OnRep` offline. | A report zip. |
| #514 | 54 s freeze on the Red Baron's frigate | Director's worst section 944 ms, so engine or native. | A minidump. |

## Space, ships and maps

| Issue | Symptom | What is known |
| --- | --- | --- |
| #32 | Planet Killer airlock doesn't transfer | `pc.DockedVolume` empty, `CanUseComp` true; the docking node was missing on 1 of 3 loads. Needs a real dock, then read `DockedVolume`, `CurrentDockingVolume`, `PendingShipTransfer`. |
| #70 | Boardable ships | The map's own AI patrol ships have no interior offline (pods bounce). A captured hull's gunner mans no turrets. Items vanish inside taken ships. |
| #15 | Mines, turrets and radars don't show explosions offline | Theory: `OnRep_*` and non-server timers. Grenade, 40mm and ship shell explosions are fine. |
| #612 | The downed Capital Ship appears in ~10 % of Penal/Asteroid raids | Found (2026-12-11): the map's RaidWorldProcManager rolls each NodePoint_C from its SpawnTable (LootList rows, Weighting +8). Space_Beta: 9 NodePoint_Beta_Table_01 spots, CapitalShip 5/215 each (~19 % a raid). Tables reload per map, so a pre-load write is lost. Next: a native hook after the table loads, before the roll (TimedSpawning isn't called through ProcessEvent). Space_Solo_02 tables not read yet. See notes/space.md. |
| #574 | Marauder key cards don't work (build 46) | Needs which card and which door. |

## Platform

| Issue | Symptom | What is known |
| --- | --- | --- |
| #161 | The mod doesn't start under Proton | See [LINUX.md](LINUX.md). |
| #603 | Borderless window possibly causes desync (fullscreen fixed it for one player) | Unconfirmed. |
| #295, #369 | Stutter while hurt; freezes after inventory swaps | See [internals/PERFORMANCE.md](internals/PERFORMANCE.md). |
