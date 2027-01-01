# Keeping a ship across a raid

How the ship you flew out of a raid gets back into your hangar, and why a ship you took over came home as the wrong ship,
or not at all. The code is `backend/nakama_standin.py` (`settle_ship`, `keep_ship`, the watcher in `watch_checkout`) and the
mod's `loadout.lua`, `rivalcombat.lua` and `main.lua`. The test is `tools/test_settle_ship.py`. The reasoning and the dead
ends are in NOTES.md under "Keeping a stolen ship (2026-11-06)" and "Ship damage, repair and keeping a taken ship
(2026-12-09)".

Every statement says where it came from:

| Source | Meaning |
| --- | --- |
| Measured | Read from the stand in log or the saved files after a raid. |
| Tested | Done in game and confirmed by the tester. |
| Not confirmed | Written, not seen working in game. |

## What this found that was not known before

1. The game saves your ship from the interior you were standing in, not from the hull you flew. Interceptors borrow the
   Light Scout interior (`FrigateInside_DefaultScout`), so a taken Galaxy Interceptor was saved as `FrigateScout_Ship`, a
   Light Scout. (Measured, stand in log 2026-12-09)
2. The same interior is not linked to any ship info, so the game rolls a name. A ship the raid showed as "Widowmaker" was
   saved as "The Deliverance". (Measured)
3. Only the gate's `Client_GetOutWithLootAndShip` saves a ship item. The plain `Client_GetOutWithLoot`, which the F9 Extract
   now button calls, saves none. The old hook treated that as the ship being lost, so extracting with F9 in a taken ship left
   the hangar empty. (Measured)
4. The hangar shows the game's own copy of the item until the next login, because the lobby lists the stash a second before
   the stand in rewrites the item. After a relaunch it shows the saved row. (Tested)
5. The saved item has no weapon field the stand in knows how to write. The hangar shows the stock turret of the row.
   (Not confirmed: how a hangar turret is attached to a ship item)
6. A ship placed in the level (the AI Fast Frigate you breach, a wreck on the map) is no rival crew's, so taking its helm
   registered nothing: no `ship_stolen.txt`, no "ship in play", and F9 saved nothing because `keep_ship` had no ship on
   record and returned without a word. Found after a 47 minute raid on 2026-12-10 that went in on the starter Rustbucket
   (no stash ship, so `ship_out` was empty too). (Measured, UE4SS.log and backend/server.log)

## The three ways out

```mermaid
flowchart TD
    A[Raid with a ship in play] --> B{How you leave}
    B -- gate in the ship --> C[Server_EnterEvacRaidVolume writes ship_gate 1]
    C --> D[Game saves a ship item with its own row and name]
    D --> E[settle_ship rewrites the row and the name]
    B -- F9 Extract now --> F[loadout.lua sets keepShip]
    F --> G[Client_GetOutWithLoot hook writes ship_keep]
    G --> H[Stand in ends the raid like a gate]
    H --> I[keep_ship puts the ship item in the stash]
    B -- on foot or by pod, or death --> J[Hook writes ship_lost]
    J --> K[ship_out cleared, the ship stays behind]
```

| Path | Who writes the ship item | Row | Name |
| --- | --- | --- | --- |
| Gate, your own ship | The game, then `settle_ship` swaps in the item as it went in | As it went in | As it went in |
| Gate, a taken ship | The game, then `settle_ship` rewrites it | The hull's real row | The name the mod showed |
| F9 Extract now, your own ship | `keep_ship` | As it went in | As it went in |
| F9 Extract now, a taken ship | `keep_ship` makes a new item with an eight digit key | The hull's real row | The name the mod showed |
| On foot, by pod, or death | Nobody | Not kept | Not kept |

## The files the mod and the stand in pass

| File | Written by | Means |
| --- | --- | --- |
| `ship_stolen.txt` | rivalcombat.lua when you take the helm of a rival's ship (`checkStolen`), or two seconds at the helm of a ship from the level | Line one: the hull's row. Line two: the name you saw. |
| `ship_gate.txt` | The gate hooks in loadout.lua | 1 in a space gate, 0 back out of it. Only then does `settle_ship` act. |
| `ship_keep.txt` | The Client_GetOutWithLoot hook while F9 extract is running | End the raid and keep the ship. |
| `ship_lost.txt` | The same hook otherwise, and the death hook | The ship you took in is not coming back. |

A ship item with `equip` true counts as gear: it leaves the stash at raid start (`checkout.txt`) and comes back only through
one of the paths above. Quitting a raid or crashing puts it back with the rest of the kit (`return_unfinished_raid`).

## Ships from the level

`checkStolen` in rivalcombat.lua has a second part for a ship pawn you possess that is neither your own ship (`S.playerShip`) nor
a rival's. After two seconds at its helm it reads `GetFrigateID()` (the row the breach cinematic already uses: the AI Fast
Frigate answers `FrigateFast_Ship`, which is the Light Interceptor), takes the name from `CFG.HULLS`, writes `ship_stolen.txt`
and logs "you took the helm of a ship from the level". From there it is the same as a taken rival: the gate rewrites the
game's item, F9 makes a new one. A dry run with stub objects (first sight records nothing, the third second records once, your
own ship and a walking body record nothing) and `tools/test_settle_ship.py` pass. (Not confirmed in game)

Not covered by that part:

- No key card is made for such a ship (`cardForShip` needs a rival's interior), so a station airlock can still refuse you.
- `S.playerShip` stays your own ship, so the turret, navmesh and hull effects code still follows that one.
- A ship you flew and then left still counts as taken: going back to your own ship does not clear it, the same as a rival's.
- With a stash ship in play (`ship_out` has an item), taking a second ship replaces it, as it does for a rival.

## What the stash did through all of it

After the gate extraction on 2026-12-09 all ten items taken in were back, with no duplicate places and no overlapping stash
cells. Upstream's raid_found.txt (#663, loot found in a raid goes to the gift box when the game crashes) is discarded on the
gate and F9 paths, the same as the game's own end handles that loot. (Measured)

## Still open

- Weapons on the saved ship: see item 5 above.
- A ship you took over comes back as the row it was, so a refitted turret on it is not carried.
