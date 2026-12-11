# Pod breaching: what the game runs, what offline skips, what the mod adds

How a drop pod breaches a ship or a static location (the merchant ship, the colony cruiser, other nodes), which part of that
never runs offline, and what the mod does about it. The code is in `rivalcombat.lua` (`breachMovie`, `podHit`, `flyPods`,
`playerBoarding`). The reasoning and the test record are in NOTES.md under "Pod breach cinematic and the pod's own animation
(2026-12-10)". This file is the lookup for the chain itself.

| Source | Meaning |
| --- | --- |
| Bytecode | Read from the compiled Blueprint in the pak dump (`dumps/pak`), with a static reader of the cooked bytecode. |
| Measured | Read or watched live in game. |
| Tested | Done in game and confirmed by the tester. |
| Not confirmed | Written and installed, not yet seen working in game. Do not build on it. |

## The chain when your pod breaches (Bytecode)

```mermaid
flowchart TD
    A[Pod nose on a hull in range: F, or flying into it] --> B[Native ServerSetFrigateBreaching]
    B --> C[Ability_DropPod_Breach starts]
    C --> D[Pod IsBreaching: DropIsBreaching true, gear -1]
    D --> E[Trigger_HudFade true]
    E --> F{ActivationMode}
    F -- Authority, the only one offline --> G[RotateToFace and MoveToLocation to the target socket]
    G --> H[Attach sound, wait EndDelayTimeAmount 1.3 s]
    H --> I[Player controller ShipBreaching]
    I --> J[Body parked at 0,0,0, then put at a breach point]
    J --> K[Ability_HumanBreachedIn: ForceStopSequnce, montage Mon_rc_BreachInFromPod]
    F -- Not authority, a client copy, never offline --> L[PlayBreachMovie id, target]
    L --> M[Level sequence: DropPodBreach, the Seq_ stand in for the target, hull decal, explosion, sound]
    L --> N[Wait 1.3 s, end ability]
```

- The ability is ServerInitiated. Offline there is no remote copy, so the right hand branch never runs and the cinematic is
  never started. What you saw was the HUD fade, then the dark while the body waited at 0,0,0. (Bytecode)
- `PlayBreachMovie` takes an id and the target actor. For a ship the ability passes `GetFrigateID`, for a node actor
  `GetNodeSequenceTypeID`, and for the colony cruiser its own `GetNodeSequenceTypeID`. (Bytecode, ubergraph 2317 to 3021)
- `FrigateID` is a name: the ship info row. Measured on the class defaults: Ship_FastFrigate01_Pawn is `FrigateFast_Ship`,
  Ship_ScoutFrigate01_Pawn is `FrigateScout_Ship`, Ship_Frigate01_Pawn is `FrigateHeavy_Ship`, Ship_CapitalShipFrigate01_Pawn is
  `FrigateCapitalShip_Ship`. The mod's rival hulls are those base pawns with another mesh, so a Galaxy Interceptor reports the
  generic Interceptor id. The game has one stand in actor per ship type under `Blueprints/Sequences/FriagateActors`
  (`Seq_GalaxyInterceptor`, `Seq_HeavyFrig`, `Seq_DerilictTrader`, `Seq_Fortress`, `Seq_MiniMine` and more). (Bytecode, Measured)
- Whether `PlayBreachMovie` picks its sequence from the id by name, and what it does with an id it does not know, is native code
  and was not read. (Not confirmed)

## What the mod adds

| Case | What it does | State |
| --- | --- | --- |
| Your pod breaches anything | Each frame in a pod, `DropIsBreaching` going true on the pod starts `PlayBreachMovie(id, target)`. The target comes from the pod's `GetBreacingToAttachingTo`. The id is the rival design's row for a rival hull, else `GetFrigateID`, else `GetNodeSequenceTypeID` (static locations). Logs "breach cinematic: PlayBreachMovie(...)" | Tested: a Light Interceptor wreck (`FrigateFast_Ship`) and a Light Scout wreck (`FrigateScout_Ship`) by the design row, your own rustbucket (`FrigateStarter_Ship`) by the ship id, the merchant ship (`Merchant_Ship`, `Node_MerchantWhitebox_01_C`) by the node sequence type, and the map's AI placed Fast Frigate (`FrigateFast_Ship`, `Ship_FastFrigate01_Pawn_Ai_Child_C`) by the ship id. Played, user report. Not tried: Fortress, Spaceport, colony cruiser, the other rival hulls |
| The cinematic's end | The game ends it in HumanBreachedIn. The mod also calls `ForceStopSequnce` once you are clear of the dark for 1 s, or after `VOID_BOARD_WAIT`, so it cannot hold the camera. Logs "breach cinematic stopped" | Tested: logged about 1 s after each start, camera came back each time |
| Void camera | Not set while the cinematic runs (it would fight the sequence's camera) | Tested with the above |
| A rival's pod hits a hull | The pod is attached to the hull and runs `IsBreaching` and `BreachingEffects_Part1_Movement(false)`, which tells its anim instance `DropPodisBreaching(true)`. It goes after `POD_BREACH_HOLD` (1.6 s). Off with `POD_BREACH_ANIM = false` | Not confirmed |

- `BreachingEffects_Part1_Movement(true)` is the boosting visuals and `false` is the breach animation. NOTES (2026-11 pods) had
  them the other way round. (Bytecode, Ship_DropPod_Pawn ubergraph 10074)
- Nothing in the game's Blueprints calls `BreachingEffects_Part1_Movement`, `ForceDropBoostingEffectForBreach` or
  `AttachDropPodToShip`; they are called from native code, which an AI pod never reaches. (Bytecode: no caller in any dumped asset)
- The pod's animation Blueprint (`AnimBP_DropPod01`) is not in the dump, and the offline audit says it calls `IsServer` without
  saying which way it goes. If the pod's breach pose does not show after this, that is the next thing to read. (Not confirmed)

## Breaching your own ship (found in game 2026-12-10; the fix is Not confirmed)

The pod will breach your own rustbucket. The game's breach then puts the body at one of the home interior's own breach points, which for
the Starter interior is in the top corner of the interior's box, inside the hull shell (read live: ceiling 20 units above, a wall 10
units away, floor 98 below). The pod exit check finds no floor there and moves you 20 units to the top of that gap, so you walk in
a crevice and are not in a room. Rival ships do not have this: the mod brings you in at a floor of their interior (breachInto). The
void rescue's own spot for the home interior (`breachLanding(S.homeInside)`) was a real floor. The fix (`intoHome`, rivalcombat.lua): when
the pod's target is your own ship (`S.breachOwnAt`, set in `breachMovie`), the exit check puts you on that spot instead of running
`podExitCheck`. Logs "you breached your own ship: out of the pod at ..., put on its floor at ...". The merchant breach logged the same "no floor under you, moved to the floor" line but landed you fine. The AI placed Fast Frigate's own interior did too, but the exit check dropped you 714 units to its floor (z -537 to -1251) with its guards 5 to 8 m away: Not confirmed that this is the room the game intends.

## Switches

`CFG.BREACH_MOVIE` (rivals.lua) turns off the cinematic. `CFG.POD_BREACH_ANIM` and `CFG.POD_BREACH_HOLD` control the rival pod.
