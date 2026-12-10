# Extinguisher test

A test tool for the fire extinguisher's hull repair (extinguisher.lua): it hurts your ship to a set share of its hull, you spray the
engine until the hull is full, and it hurts the ship again at the next level, back and forth, five rounds. It says what rate the hull
mended at and whether that is the 24 a second the mod aims for. Test installs only: it is not part of the shipped mod.

## What is here

| File | What it is |
| --- | --- |
| `extinguishertest.lua` | The test: hurts the ship (30, 60, 15, 45 and 75 percent of its hull in turn, never lower than 15), follows the hull while you spray, writes `bridge/extinguisher_test.txt` |
| `extinguishertest_hook.lua` | Gives the test its tick and its F9 buttons, from one line at the end of `botdamage.lua` |

## Run it

1. Copy both files into `mods/PvEDirector/Scripts` of the install and add `require("extinguishertest_hook")(B)` on the line before `return B` at
   the end of `botdamage.lua`. Switch the install to offline again (`scripts\mode.ps1 offline`) so the game gets the copy. If the install's
   `debuggive.lua` has `giveGun` the test gives you the extinguisher (row `FireExtinguisher`); otherwise bring one from the F9 give menu or loot.
2. Start a space raid and stand inside your ship, on foot. For the taken ship case, take a rival's ship first (board it, kill or drive off
   the crew, sit at the helm), then stand inside it.
3. Take the extinguisher out. Press F9 and click "Extinguisher test (hurt, mend, repeat)" (or "hurt my ship once" for a single round). Or leave
   a file `bridge/extinguisher_autostart` before the raid: the test starts 10 s after you are on foot, once.
4. The ship drops to the round's level (the on screen line says which). Aim at the engine room's repair spot and spray until the hull is
   full. A few seconds later the next round starts by itself.
5. Read `bridge/extinguisher_test.txt`: a `HURT` line per round, a `TICK` line a second while mending, and a `ROUND` line ending in
   `OK` (within 25 percent of 24 a second), `OFF` (it mended at another rate; the game's own repair alone is about 10) or `NO REPAIR`
   (the hull did not rise in 3 minutes).

What to look at: the rate on your own ship and on a taken one; that the `TICK` line says the charge dropped a moment ago while you spray (that is
how extinguisher.lua knows you are spraying); that the hull gauge, the lights and the smoke follow the hull (the fires on the hull
go out as it rises).

Because blowtorch.lua stretches a tool's charge three times (#438), a full bottle mends about 430 points, not 144.
