# Ship damage and repair reference

How a ship's hull damage becomes the engine gauge, the fires and the alarm on the inside, how the fire extinguisher and the
blow torch mend a hull, and why none of it worked on a ship you took over until 2026-12-09. The mod code is `rivals.lua`
(`R.setPipe`, `wreckInterior`), `blowtorch.lua`, `extinguisher.lua` and `rivalcombat.lua` (the take over block). The reasoning,
the dead ends and the test record are in NOTES.md under "Ship damage, repair and keeping a taken ship (2026-12-09)". This
file is the lookup for the chain itself.

Every statement says where it came from:

| Source | Meaning |
| --- | --- |
| Measured | Read or watched live in game on a test install. |
| Bytecode | Read from the Blueprint's compiled script with `tools/offline-audit/kdis.py`. |
| Tested | Done in game and confirmed by the tester. |
| Not confirmed | Written and installed, not yet seen working in game. Do not build on it. |

## What this found that was not known before

1. The interior's `ShipHullHealthChangeEvent(OldAmount, NewAmount)` takes the hull as a share from 0 to 1, not in points.
   Given 525 it drew 52,500 percent on the systems bar. (Measured)
2. That event, not the life support pipe's own `PartHealthChange_LifeSupport`, is what drives the engine gauge, the engine
   animation, the life support flames and the broken part sound. Its ubergraph reads the pipe's damage percent
   (`GetPipeNumberDamagePercent`) and then calls `SetEngineAnimationBasedOnHealth`, switches `P_Damage_LifeSupportComp` and
   plays `SoundForBrokenPart`. So a wreck needs both the pipe set and the event fired. (Bytecode, ubergraph 16596 to 13734,
   block 12636)
3. The interior carries the damage display, the pawn carries the hull number, and nothing offline copies one to the other.
   A ship shot down in play boards with an interior reading 100 percent. (Measured)
4. The interiors the mod uses for the Rustbucket (`FrigateInside_Starter_C`) and for the Light Scout and every Interceptor
   (`FrigateInside_DefaultScout_C`) have no `ShipEngineRepairInteractArea`. Both have a `SkeletalMesh_Engine`, the engine
   block in the engine room, which is where players aim the extinguisher. (Measured, 2026-12-09)
5. The extinguisher's spray cannot be hooked. It shows only as the tool's charge dropping, so the mod reads the drop.
   (Measured, bridge/fire_probe.txt 2026-11-18)

6. The pawn's `DamageEffects_ShipHull(DamageAmount_Percent)` takes the hull as a share from 0 to 1: its `MapRangeClamped` runs 1 to 0
   onto 0 to 5 for the hull material's `DamageAmount`, and the game calls it with `GetHullHealth()`. The mod gave it 0 to 100, so the
   damaged look stayed at nothing above 1 percent. It now gets the share, and the first four hull changes log
   "hull read: GetHullHealth=... MainHullHealth=..." so the scale is checked against the game's own number. (Bytecode, Ship_FastFrigate01_Pawn
   ubergraph 4426; scale of `GetHullHealth` Not confirmed)

## Engine gauge and fire on a wreck

```mermaid
flowchart TD
    A[Rival hull reaches 0] --> B[wreckInterior in rivals.lua]
    B --> C[Copy the hull share and the four Destroyed flags to the interior]
    B --> D[R.setPipe ins 0]
    D --> E[Write the life support pipe Health]
    E --> F[Onrep_HealthChange on the pipe]
    F --> G[ins ShipHullHealthChangeEvent with a share from 0 to 1]
    G --> H[Ubergraph reads GetPipeNumberDamagePercent]
    H --> I[SetEngineAnimationBasedOnHealth]
    H --> J[P_Damage_LifeSupportComp flames]
    H --> K[SoundForBrokenPart]
    L[You take the ship over] --> M[TotalShipHullHealth 1 and the Destroyed flags cleared]
    M --> N[R.setPipe ins 1]
    N --> G
```

- Wreck: `R.setPipe(ins, 0)` after the hull and flags are copied. Take over: `R.setPipe(ins, 1)` puts it all back.
  (Not confirmed in game after the 2026-12-09 relaunch)
- The event is told the share, rounded to whole percents. A fraction shows as decimals on the engine display. (Tested)

## Mending a hull

```mermaid
flowchart TD
    A[You hold the extinguisher or torch] --> B{Charge dropped within 0.2 s}
    B -- no --> Z[Nothing]
    B -- yes --> C{Aimed at a repair spot}
    C -- no --> Z
    C -- yes --> D[Hull rises 24 points a second]
    D --> E[Hull and interior event told the share]
    S1[ShipEngineRepairInteractArea if the interior has one] --> C
    S2[Otherwise SkeletalMesh_Engine and the LifeSupport part] --> C
```

| Number | Value | Source |
| --- | --- | --- |
| Heal rate while spraying | 24 hull points a second | Tested |
| One bottle | about 6 s, 144 points | The TechRaptor ship guide: 25 percent of a Rustbucket's 575 hull |
| On a 700 hull Interceptor | about 20.6 percent a bottle | The tester saw about 20 percent |
| Spray detected | charge dropped within `SPRAY_FOR`, 0.2 s | Tested |
| Torch charge stretch | `TOOL_CHARGE`, 3 times | Tested |
| Extinguisher charge stretch | `EXTINGUISHER_CHARGE`, 1 (empties in the game's own time) | Tested |

- The charge stretch puts back part of what a tool spent. It runs every frame. Run only every 0.1 s, the bar fell, jumped
  back and fell again. (Tested)
- A native rise in hull counts toward the 24 a second, so it is never doubled.
- The repair spot is found once per interior and kept. Aim is within 80 cm of your aim line, 3 m out.

## Two flags that looked like damage bugs

- God mode (F9) writes `bCanBeDamaged` false on whatever you control. At the helm that is the ship, and the flag stayed on
  it when you left. The ship left behind took no damage from anything. It is now set back on the pawn you leave.
  (Tested, 2026-12-09)
- A rival spawned by a test with its whole crew marked dead and the hull at 0 is dropped as `gone`, not made a wreck, so it
  cannot be boarded. A wreck needs a living crew and hull 0: the update then logs "went down with their ship". (Measured)

## Still open

- The wreck engine gauge and flames after the pipe change are written, not yet watched in game.
- Interiors other than Starter and DefaultScout have not been checked for a repair spot.
