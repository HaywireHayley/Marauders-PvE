# Decisions and the options behind them

Choices the maintainers made in issue threads, with the reason, so they aren't reopened by accident. Rejected and
not-yet options are listed too. Add a row when a thread settles something. Reviewed up to 2026-12-10.

## Project policy

| Decision | Reason | From |
| --- | --- | --- |
| Offline only. No headless or dedicated server, and no work on the packet transform. | The exe is Denuvo-protected with no dedicated build, and offline the game is the authority. Defeating anti-cheat or DRM is off limits. | #26, #636, #664 |
| Reading SPT mod source (SAIN, Questing Bots, Looting Bots and others) is fine | As long as we write our own version, the project stays free, and the mod is credited in CREDITS.md | #313-#332 (2026-11-21) |
| Gear comes back on an unfinished raid | "Protect players from softlock scenarios" (option 2) | NOTES |
| Unlock-all cosmetics is a toggle, not a default | | #43, #82 |
| No pre-order, Ranger or Early Access skins | They don't exist in the game files. The U.A. looks are rows 64-67, 70-71 and 94-95 and are in "Unlock all". `DT_PlayerAppearance` has rows 1-72 and 84-95. | #227-#231 |

## Gameplay

| Decision | Reason | From |
| --- | --- | --- |
| Guards run when their squad leader dies | | #313, #340 |
| Rebel Base guards stay neutral; the base gets a green recolour of a station look | Not built yet | #318 |
| Busy start is on by default (arrivals 0-15 s, first skirmish 5-15 s, provoke after 15 s) | The best of the "get into the action" options (#459). Teleporting a possessed frigate with its interior is risky; moving PoIs is not recommended; a no-ship skirmish mode is large and risky. | #459 |
| Mod keys are F9-F11, off F1-F8 | The game binds voice lines to F1-F8. F12 is Steam's screenshot key. | NOTES (2026-11-24) |
| The F10 tuning menu and the launcher SETTINGS page both stay | They write the same files | #324 |
| Kits are picked in the launcher, not by a lobby button | A stash re-sync in a live lobby is crash-prone, and Lua can't grow TArrays. Equipping stays manual; "save current kit" would be phase 2. | #386-#389, #462 |
| Recoil defaults add nothing; ADS values, hip kick and the recoil fix are opt-in | See [internals/RECOIL.md](internals/RECOIL.md) | #503 |
| Blowtorch damage 175 per second | So a vault costs about the live game's fuel (#374 calibration). 100 is vanilla. | #444, #512 |
| Shift boosts the Rustbucket | Space is the game's ship-up axis | #513 |

## Traders (#384, #464)

- Stock lives in `DT_FactionShops`, one list per faction level (levels 11-40 repeat 10). The shop UI is one fixed
  10x11 grid with no scroll, so the 107 rows we wanted to add fit as 27.
- Unlock tiers by price: under 2500 at level 1, 5000 at 3, 8000 at 5, 11000 at 7, the rest at 9. Discount 3 % per
  level, up to 30 %.
- Not sold (community consensus): heavy variants, Full Panzer and Sherman, boss gear, radios, barrel bags, the
  flamethrower. Looting stays cheaper than buying.

## Performance

See [internals/PERFORMANCE.md](internals/PERFORMANCE.md): no full Rust rewrite; port a section to native code only when a
profile shows it above about 2 %.

## Co-op and a server beside the game (#636, #661, #663-#666)

How Project Fika does it: its server holds profiles and the raid list, and the raid runs on a player's PC, as ours
does.

| Option | Status |
| --- | --- |
| Crash recovery: found loot goes to the gift box after a crash | Done (#663, #667) |
| A `/_coop/session` endpoint in the host's stand-in (raid state, map, mod build, crew id), host-set co-op rules, UPnP in the launcher, a ready check, a join code with several addresses, a settings hash check, a "test my connection" step | Proposed (#661) |
| Opt-in telemetry, a dockerised stand-in | Issues #665, #666 |
| A shared backend for profiles | Not now: plain HTTP, no auth |
| A headless host; our own hole-punch server | No: see project policy; privacy cost |
| Rejoining a raid; keeping stack and condition through a crash | Open |

Our joins can't happen before the host's listen raid exists, and there is no host migration.

## New content without a pak (#636)

Step 0, the smallest test of a new gun: clone an STG44 row in `SIGIS_ExampleItemData` with a native insert (like
`pve_shop_add`), and add it to `DT_FactionShops` and `AIWeaponTable`. Pass criteria: buy it, loot it, fire it,
extract with it, and see it in the stash after a relaunch. Step 2 (a real new gun) is a child Blueprint of an
existing gun class, which needs a pak ([internals/PAKS.md](internals/PAKS.md)).

## Wishlist with no design yet

Bosses (#319; today they'd run on the bots.lua soldier brain, because the game's GOAP brain doesn't run offline),
looting bots (#320), objectives (#321), minimap floors (#326), post-process (#327), more contracts (#333; add rows to
ActiveMissions from the 134-row ContractTable with a native helper), loot placed by location (#580: no verified way to
add items to a world container yet), downed and revive (#576), new land maps (#577: can't cook new levels), skill tree
(#611), photo mode (#642), roadmap items #626 and #644-#647 (mostly gated on pak content).

Weapons people asked for (#372, #418, #430): no bolt-action rifle, Lewis LMG or Hi-Power style pistol exists. Asked
for: M2 Carbine, AVS-36, MG34, MP34, G43/G41, StG 57, M2 Browning (mounted only). Sten Mk4 variants, the 1911 Stamp,
melee weapons and the M1 Garand aren't in our item tables. Check the tables before assuming any is missing.
