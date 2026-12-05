# How Marauders PvE differs from the original Marauders

A one-page tour of what this mod changes, for players deciding whether to try it and for anyone reviewing it. Details
and dates are in [CHANGELOG.md](../CHANGELOG.md); how to install is in the [README](../README.md#quick-start).

**In short:** the original game was online PvPvE. This mod runs it **entirely on your own PC**, with no live servers.
The other players are replaced by AI rival crews, and much of the game has been tuned and extended for playing alone, with a hired crew, or with a friend.

> Everything here is a fan mod, not affiliated with the developer or publisher. You need your own copy of Marauders on
> Steam. Nothing in the mod talks to the live Marauders servers.

---

## 1. It runs offline

| Original game | Marauders PvE |
|---|---|
| Needs the live servers (matchmaking, stash, contracts) | A local stand-in server runs on your PC; your stash, gear and progress live in local saves |
| One account, one stash | **Several saves**, with back up, import, and a "lots of gear" test save |
| Leaving a raid badly could lose gear | **Your gear comes back** if a raid ends without extraction or death (crash, Alt+F4, quitting) |
| Launched through the anti-cheat launcher | Its own **launcher** (PLAY, saves, settings, kits, reports) that also **updates itself** |
| Windows only | Windows; **Linux / Steam Deck** is experimental and still being worked on (#161) |

Your normal game is left untouched: closing the game through the launcher puts the game folder back to stock.

## 2. Who you fight

- **AI rival crews instead of other players.** They fly their own ships, dock at stations, fight each other in ship
  battles, chase and board you, and extract when the raid runs out. Survivors of a ship battle stay in the raid to be
  boarded (build 51).
- **Smarter soldiers.** They reload and heal behind cover, take head, body and leg damage, and their helmets and vests
  protect by quality. Shotgun volleys knock them back, and shotguns lose punch past about 15 m.
- **Guards react.** Kill a station's guard leader and the rest run for 25–40 s. Clear most of a station's guards and
  a **retake squad** may come for you (bigger and better kitted at harder stations).
- **Location difficulty tiers.** Stations are rated 1 to 5: the mines are lighter, while Navy Outpost, Capital Ship,
  Planet Killer and Fortress are heavier, with better-kitted backup guards.
- **Personality.** Cowards beg, Chads taunt, gunshots carry by calibre, and Red Baron impostors turn up alongside the
  real one.
- **Civilians:** unarmed miners, prisoners and port workers at the mines, the Penal Colony and the ports.
- **A short grace period** when you first spawn in space, so you aren't shot down before you reach the helm.

## 3. Your own crew

- **Hire crewmates** (F11 or the crew tab) who come on raids, fight beside you, follow simple orders, and man a turret
  as your gunner. Left click while flying picks the gunner's target.
- **Crew gear:** hand a crewmate a gun, helmet, armour and bag from your stash in the launcher.
- A **crew health readout** on screen during raids.

## 4. Raids you can shape

- **F10 AI tuning:** every enemy, rival and crew setting as a slider, with difficulty presets. The same settings are
  in the launcher's **PVE SETTINGS** before a raid. Save, export and share your own setups.
- **Raid conditions:** one-raid set-ups such as Baron hunt, Hunted, Busy sky, Capital ships and Minefield; make and
  share your own.
- **Loot density** from none to three times the usual, **raid length** from 15 minutes to no limit, and **pick your
  map** in the lobby.
- **Quick deploy and busy starts**, so you get into the action faster.
- **Feature switches:** most of the mod's changes can be turned off one by one in F10's Features tab.

## 5. New things to do in a raid

- **Board and steal rival ships**, and **repair ships with the blowtorch**, part by part, until they fly again.
- **Defuse mines** in a Minesweeper-style minigame: station mines, space mines from the helm, and **nuclear mines you
  tow home** and defuse in your hold.
- **Wrecks tell a story:** downed ships hold their crew as lootable bodies, and sometimes survivors who fight on.
- **Bullet holes**, explosions in space, and other effects that never showed offline now do.

## 6. Finding your way

- **A minimap** (N, M, B) with station floor plans, your tasks, locked doors and a route to them.
- Marks for the bots you killed, the items you dropped, and your crew.
- **Lore lines** on the loading screen and when you first reach a station or ship.

## 7. Inventory, traders and the lobby

- **Stash tools:** SORT, search, and SELL SHOWN at a trader. **K** moves and **J** discards the item under the mouse,
  in the lobby and while looting.
- **Traders sell most guns, armour, helmets and bags**, by faction and level.
- **Kits:** buy a preset loadout (Budget SMG, Rifleman, Shotgunner, Heavy, Medic) into a save between sessions.
- **Change your stash size**, set your level and trader XP, and give items or credits to a save, all from the launcher.
- **An offline guild** with its own shop, and an option to unlock every look and voice.
- **Play as a woman or a man**, with women's versions of every outfit and voices, plus a few hidden outfits.

## 8. After a raid

- **A death screen** saying who killed you, with what, from how far, and your last hits.
- **A raid summary** of kills and loot, shown on the game's own end screen.
- **Contract progress** that counts properly offline, and can be kept when you die if you choose.

## 9. Feel and comfort

- **Field of view** and aim-zoom sliders.
- **Recoil** follows each gun's own data, with separate hip-fire and aiming sliders.
- A **faster Rustbucket** with a boost (hold Shift at the helm).
- Many hitch and stutter fixes in the lobby, stations and space raids.

## 10. Co-op (early)

Host a raid and a friend can join you aboard your ship: fly, fight and extract together, each into your own save. See
[docs/COOP.md](COOP.md).

---

## What hasn't changed

- The maps, guns, ships, factions and lore are the original game's. The mod can't add whole new levels.
- PvP isn't here: every other crew is AI.
- Some of the original game's systems still don't work offline, or work differently. The current list is under
  [Known issues in the README](../README.md#known-issues) and on the
  [issue tracker](https://github.com/HaywireHayley/Marauders-PvE/issues).

## Where to go next

- **Play it:** [latest release](https://github.com/HaywireHayley/Marauders-PvE/releases/latest) and the
  [quick start](../README.md#quick-start).
- **Talk about it, report bugs:** [the Discord](https://discord.gg/nfEW8tFJ3b).
- **Help build it:** [CONTRIBUTING.md](../CONTRIBUTING.md).
