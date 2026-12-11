# Weapon attachments reference

What the game does with the parts you fit to a gun, what the mod does with them, and what is still unproven. Written 2026-12-10. The
mod code that touches attachments is `recoil.lua` (recoil), `botdamage.lua` (armour refund), `ai.lua` (suppressed shots),
`attachfix.lua` (taking a part off in a raid) and `space.lua` (hides the slot actors in a pod). The data below is regenerated with `tools/attachments_table.py`; the live check is
`tools/t_attachments.lua` with `tools/attachments_check.py`.

Every statement says where it came from:

| Source | Meaning |
| --- | --- |
| Files | Read from the cooked Blueprints in the extracted pak (`dumps/pak/RaidGame/Content/Blueprints/Attachments`, 97 files). Only values a Blueprint changes from its parent class are stored there. |
| Bytecode | Read from the disassembled game executable (RVA of the code given). |
| Tested | Seen working in game. |
| Not confirmed | Inferred or never run. Do not build on it. |

## What is proven (2026-12-11 in one place)

Every row was seen in game on the dates given, unless it says otherwise. Details and raw numbers are in the sections named.

| Finding | Result | Where |
| --- | --- | --- |
| Every gun with parts of its own builds from an item string with the parts in place | 28 guns, 140 builds (bare, each part alone, one of every slot), one gun actor each, no crash | "First full run" |
| The slot numbers and the item string order | muzzle 0, lower rail 1 (unconfirmed), upper rail 2, magazine 3, stock 4, special 5, sight 6; ids digits only | "What a gun holds", "In a raid" |
| Recoil adjustments of muzzle and stock | The aimed climb over 8 shots matched (V + adjustment) / V within 25 percent on all 18 builds fired, mostly within 5 | "First full run" |
| Magazine parts | The fitted part sets the magazine size (SVT 40 10, 20, 40; Bren 20, 36, 42; Mosin Obrez 5 and 10; 5.56 extended 30 on the M16, K1 and Stoner) | "First full run", "Mosin" bullet |
| Sight field of view | The aimed view reads 60 with the SVT 40 and M16 scopes, 75 with the Bren sight, 80 bare. The gun's own `AdsFOV` stays 80 | "Sight field of view" |
| Damage adjustment of muzzle and stock | The live sums equal the table (1.0 or 2.0 on 23 muzzle parts, none on stocks) | "Every modifier" |
| Three muzzle parts are loud although they sit on the suppressor socket | BAR compensator, the FAL muzzle device (item row `FALCompensator`) and the MAC10 barrel play a normal shot sound. Read from the game and from the cooked files | "Muzzle parts: socket and sound" |
| Fitting a part in a raid builds its slot actor | Player report 2026-12-11: fitting the scope with the inventory UI, the gun got it without a manual re-equip (`attachfix.lua` unequips and equips the gun item) | "In a raid" |
| Taking a part off in a raid | The game strips the string and trims the rounds but returns nothing; `attachfix.lua` returns the part and the rounds (Tested 2026-12-10) | "In a raid" |
| Doubled weapon actors at raid start | Cause found upstream (#680: the game's own HUD overlay spawns actors for guns in slots); one actor per gun in every build of the run | "The doubled gun actors" |

One thing is not proven yet and is marked where it appears: the changed suppressed verdict in `ai.lua` has run only on stubs (its sound read is Tested in game).

## What a gun holds

A `RaidWeapon` actor has seven slot properties, each an attachment actor (or null). In memory order, all eight bytes apart from
`+0x8f8` (Bytecode, the loops at RVA 0x188d358 and 0x189a296 visit them in this order). The slot number is the game's attachment slot
enum, which is what the attachments string and the in raid remove call use (Tested 2026-12-10: the `AttachmentSlot` of all 97
Blueprints read live gives 0 for muzzles, 2 for the loose rail test part, 3 for magazines, 4 for stocks, 5 for the special test part, 6
for sights; the remove call took 6 for the scope and 3 for the magazine, and the saved string of a gun with both read
`0!0!0!SVT4020Mag!0!0!SVT40Scope`). The memory order and the string order are different:

| Offset | Slot | Slot number (string position, counted from 0) |
| --- | --- | --- |
| +0x8f8 | MuzzleSlot | 0 |
| +0x900 | SightSlot | 6 |
| +0x908 | LowerRailSlot | 1 (Not confirmed: the one number no Blueprint uses) |
| +0x910 | UpperRailSlot | 2 |
| +0x918 | MagSlot | 3 |
| +0x920 | StockSlot | 4 |
| +0x928 | SpecialSlot | 5 |

The item stash string ends with the attachments in slot number order: `Muzzle!LowerRail!UpperRail!Mag!Stock!Special!Sight`, `0` for an empty
slot (NOTES.md, for example `...Prim-0!0!0!0!0!Mat49WoodenStock!0`, a stock on position 4). An earlier version of this file listed the
memory order as the string order; that was wrong. Items of type 15 in `assets/saves/items.json` are the attachments (98 rows, 6 of them
`Test` rows). The file has no link from an item row to its Blueprint; the table below matches them by name, which fails for about
a third of the rows (`UziMetalSock`, `K1DefaultMag`, `SVT40Scope` and so on). The game links them itself, from the string's row to the
class (Tested: `SVT40Scope` became `Attach_SVT-40_Sight` and `SVT4020Mag` became `SVT40_20_Magazine` on the gun).

Item ids in a loadout must be digits only (Tested 2026-12-10): the game parses `<id>-<row>-<count>-...` by splitting on dashes, so a
stash item called `pve-att-123-1` was dropped when the raid inventory was built, and the stand in's checkout list read its id as `pve`.
Every id the mod makes for a raid loadout is 8 random digits.

## What the game does with the numbers (Bytecode)

Property offsets below are from the game's own property tables (the generated registration data), not guessed: `VerticalRecoilAdjustment`
+0x234, `DamageAdjustment` +0x240, `MagAmmoAmount` +0x280, `AimOffset` +0x28c, `AimZoomModifier` +0x2d4, `FovModifier` +0x2dc, and on the
gun `AdsFOV` +0x834, `CurrentAmmoInClip` +0x6f4, `MyPawn` +0x3f0. Every reader below first checks the slot actor's class (the cast to the
muzzle, sight or magazine attachment class), so a slot holding something else is ignored.

Muzzle and stock, always summed together:

| Attachment field | Read where | Effect |
| --- | --- | --- |
| VerticalRecoilAdjustment | RVA 0x188a260 (the vertical recoil getter) | gun `VerticalRecoil` (+0x4c0) plus muzzle plus stock |
| HorizontalRecoilAdjustmentMin / Max | RVA 0x1884f44 | summed the same way into the horizontal range |
| DamageAdjustment | RVA 0x1893ed0, 0x1887810, 0x1895f69, 0x18960ca, 0x18961ae, 0x1898964, 0x1898b8f (one per shot type) | whole number: gun damage (+0x4f0, an int) plus muzzle plus stock, cut to an integer. The zone multiplier comes after. |
| FireSocketOverride, fire sound | RVA 0x189a7b9 and others | which socket the muzzle flash and sound come from, and the sound the shot makes |

Magazine (slot +0x918):

| What | Read where | Effect |
| --- | --- | --- |
| Clip capacity | RVA 0x1887260 | the magazine's `MagAmmoAmount` when MagSlot holds a magazine attachment, else the gun's own value at +0x418 (the `AmmoPerClip` of its config) |
| Reload | RVA 0x1894bc0 | rounds taken = the smaller of the rounds on hand and (capacity above minus `CurrentAmmoInClip` as the ammo getter 0x18875a0 gives it), so the fitted magazine sets how far a reload fills |
| Can reload | RVA 0x187ac00 | the same capacity compared with the clip |
| Reload animations | RVA 0x189328f, 0x189c1d0 to 0x189c970 | the magazine's reload montage fields (+0x298 to +0x2b8) |

Sight (slot +0x900):

| What | Read where | Effect |
| --- | --- | --- |
| Aim FOV | RVA 0x18870e0 area (returns the gun's `AdsFOV` plus the sight's `FovModifier`) | scope zoom: a sight with -20 narrows the aimed view by 20 degrees. The caller is not found; `MainPlayerController` (Blueprint) calls `SetFOVAdjustment`. Not confirmed that this value is what it passes. |
| Aim offset | RVA 0x188a5b0 | when the weapon's pawn passes a check (RVA 0x180a540, not identified), the sight's `AimOffset` (+0x28c, three floats) replaces the gun's own (+0x558); the lean variants are read the same way at 0x188a67a to 0x188a94a |
| AimZoomModifier | no reader in the weapon code | not read there; a different class holds a field at the same offset. Not confirmed whether it does anything. |

The rail, lower rail and special slots are read only for their mesh component (+0x228, shown or hidden with the gun) and for the stash
string (the class pointer at +0x10).

## In a raid (Tested 2026-12-10, `tools/t_attach_log.lua`)

Fitting in the lobby works: dragging a part onto the gun calls `Server_RemoveItem` on the part (it leaves the inventory as an item),
and the gun's string and slot actors carry it into the raid. In the raid the gun in hand had `Sight=Attach_SVT-40_Sight_C` and
`Mag=SVT40_20_Magazine_C`, and a reload filled the clip from 6 to 20 (762 ammo 60 to 46), so the magazine size and the loadout path are
Tested. Replacing a part returns the old one through `Server_AddItem` (empty id) to the stash.

Taking a part off in the raid: the UI calls `Server_InMatchRemoveAttachmentFromWeapon(gun id, slot number)` (the scope as 6, then the
magazine as 3). What it did offline, Tested twice: the gun item's attachments string lost the part (`...Sec-0!0!0!0!0!0!0` after both)
and the item's rounds were cut to the smaller clip (20 to 10), but no part came back as an item in 6 s or at all, the rounds above the new
clip size were gone, and the gun in your hands kept both slot actors (read live: the item's string `0!0!0!0!0!0!0` while the gun still held
the sight and the magazine actor). Raid start (Tested 2026-12-10, `tools/t_weapon_census.lua`, three raids): in the first two raids every gun had two weapon actors
(`pawn.Inventory` held 6 guns for 3 items: STG 44, SVT 40, Mosin pistol, each pair with one item id and both carrying the parts). The log
shows why. The loadout call (`Server_AwsN_EquippedItemsReturned`, called once, one entry per item) ran `Server_EquipItem` once per
equipped item and each equip of a gun spawns a weapon actor; right after the call returned the game ran `Server_EquipItem` for all of
them again (helmet and rig first, then the guns, bag and key card: a different order from our string), and each of those spawned another
actor. Nothing spawns on unequip: `Server_UnEquipItem` destroys the actor (guns in the list dropped from 3 to 2). In the third raid the
second round did not run at all: 3 guns, 3 actors the whole time, same loadout. So the second round is intermittent. What triggers it is
Not confirmed (the cosmetics call and the head update ran in about a millisecond with no equips inside them, and the stand-in saw no
request from the game).

Putting a part on in the raid (Tested 2026-12-10): the UI calls `Server_AddAttachmentToWeaponInMatch(gun id, part item id, slot)`. The game
takes the part out of the inventory (`Client_RemoveItem`) and writes it into the gun item's string (`0!0!0!0!0!0!SVT40Scope`, then
`0!0!0!SVT4020Mag!0!0!SVT40Scope`) but builds no slot actor: the gun in your hands kept `Sight=empty` and the default magazine for 12 s.
Taking the gun out of its slot and putting it back (`Server_MoveItem` to the bag then back to Sec, which runs `Server_UnEquipItem`
then `Server_EquipItem`, slot 5 for Sec) built a new gun from the string with both parts (`Sight=Attach_SVT-40_Sight_C`,
`Mag=SVT40_20_Magazine_C`). Slots for the equip calls: Prim 4, Sec 5, Pistol 6 (Tested). That is also why the earlier "swap away and back
rebuilds the gun" idea was wrong: pressing 2 only changes the held weapon; unequipping and equipping the gun item is what rebuilds.
`attachfix.lua`
watches the held gun's string every 0.4 s and, when a slot goes from a part to 0, gives the part back (pockets, else the ground),
destroys the slot actor (on every copy of the gun) and returns the rounds above the new clip size (Tested in game 2026-12-10: mag to
pockets, slot emptied, 6 rounds returned; scope dropped at the feet when the pockets were full). When a slot goes from 0 to a part and the
gun in your hands has no actor of it, it unequips and equips the gun item again and takes the new gun in hand (stub tested; Tested
in game 2026-12-11 by the player: fitting a scope worked without a manual re-equip; the log lines were not read). Why the native calls stop short is Not confirmed (their implementation was not found in the executable).

What each attachment folder holds (Files):

| Folder | Count | Changes from the parent class |
| --- | --- | --- |
| Stocks | 14 | vertical recoil (11 of them), horizontal min and max (8 of them). No damage. |
| Supressor (the game's spelling; holds every muzzle item) | 26 | 11 change vertical recoil, 23 add `DamageAdjustment` (12 of 1.0 and 11 of 2.0), 23 set a `FireSocketOverride` and 21 an own fire sound |
| Magazines | 48 | 34 set `MagAmmoAmount` (5 to 56), the rest keep the class default. `M712_20_Magazine` also sets `SpreadModifier`, `RecoilModifier` and `SpreadRegenModifier` to 0.0 |
| Sights | 3 | `FovModifier` and `AimZoomModifier`, an own aim offset (`Attach_Bren_Sight` -5 FOV; `Attach_M16_Sight` and `Attach_SVT-40_Sight` -20) |
| Attachments (loose) | 6 | the `Test` Blueprints, nothing |

Three oddities in the data (Files, and Tested for the sound, 2026-12-11): `Attach_BAR_Compensator`, `Attach_FAL_Supressor01` (the only FAL
muzzle part, item row `FALCompensator`, mesh `Wpn_Att_FAL_Muzzle01`) and `Attach_MAC10_Barrel` (mesh `MAC10_Supressor02`) all set the
suppressor fire socket but keep a normal shot sound (`SMG_Single_Shot_Random_Cue`, `FAL_Shoot01_Cue`, `SMG_Single_Shot_Random_Cue`). The
real suppressors play a cue with Supressor or Suppressed in its name. See "Muzzle parts: socket and sound" below.

Live read (Tested, 2026-12-10, lobby, `tools/t_attachments.lua`): the game's own default object of every one of the 97 Blueprints was read and
`tools/attachments_check.py` found 0 differences from the cooked files for recoil, damage and magazine size. So the adjustments are
what the table says; the old NOTES.md line from an F9 value dump ("all zero except two") is wrong or read another object. The class
defaults a blank cell stands for (Tested): all adjustments 0; magazine `MagAmmoAmount` 20, `SpreadModifier`, `RecoilModifier` and
`SpreadRegenModifier` 1; sight `FovModifier` 0 and `AimZoomModifier` 1 (the three sights set `AimZoomModifier` to 0); `FireSocketOverride` None.
The SVT 40 magazines read 10 (default), 20 and 40 (drum) rounds; the SVT scope and the M16 scope -20 FOV, the Bren sight -5.

Reading them needs the director's loader (`female.preload(path)` roots the class): `LoadAsset` alone leaves a class that is gone again within a minute.

## What the mod does with each (status)

| Attachment effect | Mod behaviour | Status |
| --- | --- | --- |
| Recoil adjustments of muzzle and stock | `recoil.lua adjustments()` sums them into the recoil scale exactly as the game's getters do. | Bytecode matches. Tested 2026-12-11: the aimed climb of 18 builds followed (V + adjustment) / V, see "First full run". |
| Damage adjustment of muzzle and stock | The game adds it. `botdamage.lua` took each gun's bare base damage as the ratio for the armour refund, so every hit with a muzzle part fitted (up to +2 on 20 to 40 damage) matched nothing and the bot took full unarmoured damage. Fixed 2026-12-10: the fitted parts are read when you fire and both the bare base and base plus parts are tried. | Fix checked on stubs (`tools/test_attach_damage.py`). The live sums of muzzle and stock damage adjustment are Tested (equal to the table); the armour refund against a dummy is Not tested in game. |
| Suppressed shot (hearing radius) | `ai.lua suppressed()` told a suppressor only by a muzzle class name containing supp, supr or silenc. It missed `Attach_MAC10_Barrel` and guns built suppressed (`Rifle_SterlingMk4_Suppressed`). Fixed 2026-12-10: also the muzzle's `FireSocketOverride` naming the suppressor socket, and a gun class name naming a suppressor. `Attach_BAR_Compensator` counted as suppressed by its socket. Changed 2026-12-11: a part on the suppressor socket whose own fire sound is a normal shot (BAR compensator, FAL muzzle part, MAC10 barrel) is now loud; a part whose sound can't be read keeps the socket's verdict. | The sound read is Tested in game (all 26 muzzle parts); the verdict change is checked on stubs. Not tested in game. |
| Magazine size | The game's capacity is the fitted magazine's `MagAmmoAmount` (Bytecode, above). The mod: the player's clip is the item's stack, set by `loadout.lua loadGun(gun, mag)` from the gun's own clip, and `debuggive.lua` restores it; bots use `WeaponConfig.AmmoPerClip` (`bots.lua`) and never the magazine. | Native side Bytecode. Tested: with the 20 round SVT magazine fitted in the lobby a reload filled the clip to 20; 2026-12-11 the magazine part set `MagAmmoAmount` on every build of the sweep. |
| Sight FOV and aim offset | The game adds `FovModifier` to the gun's `AdsFOV` and swaps in the sight's aim offset (Bytecode, above). `fov.lua` does nothing at its defaults (FOV 0, ADS_ZOOM 1), and with other values rescales the game's zoom. | Tested 2026-12-11: the aimed view reads 60 with the SVT 40 and M16 scopes, 75 with the Bren sight, 80 bare (camera manager `GetFOVAngle`). The camera component `FieldOfView` that `fov.lua` reads stays 80 when aiming, so its ADS_ZOOM blend is Not confirmed to do anything. |
| Spread, recoil and spread regen modifiers of a magazine | Not read. The only Blueprint that sets them sets all three to 0.0. | Nothing to do unless a nonzero value turns up live. |
| Attachments as loot | `gear.lua` and `rivals.lua` (`CARRY_PART`, 12 percent of picks) hand them out by item row and price. | Not confirmed. The row to part link is not checked. |
| Slot actors in a pod | `space.lua` hides all seven with the gun. | Not confirmed in this pass. |
| Taking a part off in a raid | `attachfix.lua` (new): the game strips the string and trims the rounds but returns nothing and keeps the slot actor, so the mod returns the part, destroys the actor and returns the rounds. | Fix checked on stubs (`tools/test_attachfix.py`). Not tested in game. |

## Every modifier, and who applies it (Tested on the live read of all 97 Blueprints)

Each value that differs from the class default, by the slot it sits in, with what reads it. Nothing sits in a slot without a reader, so no
attachment value is ignored except the two listed last.

| Value (slot, how many parts) | Applied by |
| --- | --- |
| Vertical recoil adjustment (muzzle 11, stock 11) | the game's recoil getter; `recoil.lua` adds the same sum to its own scaling |
| Horizontal recoil min and max (muzzle 1, stock 8 and 7) | the game's horizontal getter; `recoil.lua` for the hip kick |
| Damage adjustment (muzzle 23: 12 of 1.0, 11 of 2.0) | the game, before the zone multiplier; `botdamage.lua` refund tries base and base plus parts |
| Fire socket and sound (muzzle 23) | the game; `ai.lua suppressed()` reads the socket for the hearing radius |
| Magazine size `MagAmmoAmount` (34 magazines) | the game's clip capacity and reload (Tested); `attachfix.lua` cuts the clip when the magazine comes off |
| Sight `FovModifier` (3 sights: -5, -20, -20) | the game adds it to `AdsFOV` (Tested in game 2026-12-11, see the field of view section below) |
| Sight `AimZoomModifier` (3 sights, all 0.0) | no reader in the weapon code. Not confirmed that it does anything |
| Magazine spread, recoil and spread regen modifier (`M712_20_Magazine`, all 0.0) | not read by the weapon code |

## The full table (Files)

Blank cells keep the parent class default, which is read live by `tools/t_attachments.lua` (the `native` rows). The item row column is
a guess by name.

<!-- table:start -->
| Blueprint | Folder | Slot | Item row (by name) | Vertical recoil | Horizontal min | Horizontal max | Damage adj. | Mag rounds | Other changed values |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| TestAttachement_Sight | Attachments | Sight |  |  |  |  |  |  | SightAimPoint object |
| TestAttachment_Magazine | Attachments | Mag |  |  |  |  |  |  |  |
| TestAttachment_Muzzle | Attachments | Muzzle |  |  |  |  |  |  |  |
| TestAttachment_OverRail | Attachments | UpperRail |  |  |  |  |  |  |  |
| TestAttachment_Special | Attachments | Special |  |  |  |  |  |  |  |
| TestAttachment_Stock | Attachments | Stock |  |  |  |  |  |  |  |
| AC14_Default_Magazine | Magazines | Mag | AC14DefaultMag |  |  |  |  | 30 |  |
| Attach_M50Reising_MagLarge | Magazines | Mag | M50Reising_magLarge |  |  |  |  |  |  |
| Attach_M50Reising_MagSmall | Magazines | Mag | M50Reising_magSmall |  |  |  |  | 12 |  |
| Attach_Uzi_Mag | Magazines | Mag | UziDefaultMag |  |  |  |  |  |  |
| Attach_Uzi_MagLarge | Magazines | Mag |  |  |  |  |  | 32 |  |
| BAR_Default_Magazine | Magazines | Mag | BARDefaultMag |  |  |  |  |  |  |
| BAR_Extended_Magazine | Magazines | Mag | BARExtendedMag |  |  |  |  | 40 |  |
| Bren_30_Magazine | Magazines | Mag | Bren30Mag |  |  |  |  | 36 |  |
| Bren_Default_Magazine | Magazines | Mag | BrenDefaultMag |  |  |  |  |  |  |
| Bren_Drum_Magazine | Magazines | Mag | BrenDrumMag |  |  |  |  | 42 |  |
| Delisle_20_Magazine | Magazines | Mag | DelisleDefaultMag |  |  |  |  |  |  |
| Delisle_Default_Magazine | Magazines | Mag | DelisleDefaultMag |  |  |  |  | 11 |  |
| FAL_Default_Magazine | Magazines | Mag | FALDefaultMag |  |  |  |  |  |  |
| FAL_Extended_Magazine | Magazines | Mag | FALExtendedMag |  |  |  |  | 30 |  |
| Johnson_Default_Magazine | Magazines | Mag | JohnsonDefaultMag |  |  |  |  | 19 |  |
| Johnson_Extended_Magazine | Magazines | Mag | JohnsonExtendedMag |  |  |  |  |  |  |
| K1_20_Default_Magazine | Magazines | Mag | K1DefaultMag |  |  |  |  |  |  |
| K1_30_Extended_Magazine | Magazines | Mag | M16ExtendedMag |  |  |  |  | 30 |  |
| Klobb_Default_Magazine | Magazines | Mag | KlobbDefaultMag |  |  |  |  |  |  |
| Klobb_Drum_Magazine | Magazines | Mag | KlobbDrumMag |  |  |  |  | 42 |  |
| Klobb_Extended_Magazine | Magazines | Mag | KlobbExtendedMag |  |  |  |  | 30 |  |
| Krasa_Default_Magazine | Magazines | Mag | KrasaDefaultMag |  |  |  |  |  |  |
| Krasa_Extended_Magazine | Magazines | Mag | FALExtendedMag |  |  |  |  | 30 |  |
| M16_20_Default_Magazine | Magazines | Mag | M16DefaultMag |  |  |  |  |  |  |
| M16_30_Extended_Magazine | Magazines | Mag | M16ExtendedMag |  |  |  |  | 30 |  |
| M1Para_30_Magazine | Magazines | Mag | M1Para30Mag |  |  |  |  | 30 |  |
| M1Para_Default_Magazine | Magazines | Mag | M1ParaDefaultMag |  |  |  |  | 15 |  |
| M45_Default_Magazine | Magazines | Mag | M45DefaultMag |  |  |  |  | 36 |  |
| M45_Drum_Magazine | Magazines | Mag | M45DrumMag |  |  |  |  | 52 |  |
| M712_10_SmallMagazine | Magazines | Mag |  |  |  |  |  | 10 |  |
| M712_20_Magazine | Magazines | Mag | M712Magazine |  |  |  |  |  | SpreadModifier 0.0; RecoilModifier 0.0; SpreadRegenModifier 0.0 |
| Mat49_Default_Magazine | Magazines | Mag | Mat49DefaultMag |  |  |  |  | 36 |  |
| Mat49_Extended_Magazine | Magazines | Mag | Mat49ExtendedMag |  |  |  |  | 45 |  |
| Mosin_10_Magazine | Magazines | Mag |  |  |  |  |  | 10 |  |
| Mosin_Default_Magazine | Magazines | Mag | MosinDefaultMag |  |  |  |  | 5 |  |
| PPSH_Default_Magazine | Magazines | Mag | PPSHDefaultMag |  |  |  |  | 36 |  |
| PPSH_Drum_Magazine | Magazines | Mag | PPSHDrumMag |  |  |  |  | 56 |  |
| SVT40_20_Magazine | Magazines | Mag | SVT4020Mag |  |  |  |  |  |  |
| SVT40_Default_Magazine | Magazines | Mag | SVT40DefaultMag |  |  |  |  | 10 |  |
| SVT40_Drum_Magazine | Magazines | Mag | SVT40DrumMag |  |  |  |  | 40 |  |
| Sten_Default_Magazine | Magazines | Mag | StenDefaultMag |  |  |  |  | 32 |  |
| Sten_DrumMag_Magazine | Magazines | Mag | StenDrumMag |  |  |  |  | 50 |  |
| SterlingMk4_Default_Magazine | Magazines | Mag | SterlingDefaultMag |  |  |  |  |  |  |
| SterlingMk4_Regular_Magazine | Magazines | Mag | SterlingRegularMag |  |  |  |  | 34 |  |
| Thompson_Default_Magazine | Magazines | Mag | ThompsonDefaultMag |  |  |  |  | 30 |  |
| Thompson_Drum_Magazine | Magazines | Mag | ThompsonDrumMag |  |  |  |  | 50 |  |
| Trenchgun_Drum_Magazine | Magazines | Mag | TrenchgunDrumMag |  |  |  |  | 12 |  |
| Viper_DrumMag_Magazine | Magazines | Mag | ViperMk1DrumMag |  |  |  |  | 50 |  |
| Attach_Bren_Sight | Sights | Sight | BrenSight |  |  |  |  |  | SightAimPoint object; bOverrideAimOffset True; AimOffset [0.0, -2.25, 8.2]; AimOffsetLeanLeft [0.0, -3.75, 7.5]; AimOffsetLeanRight [0.0, -0.25, 8.25]; AimZoomModifier 0.0; FovModifier -5.0 |
| Attach_M16_Sight | Sights | Sight |  |  |  |  |  |  | SightAimPoint object; bOverrideAimOffset True; AimOffset [-5.0, -0.075, 1.925]; AimOffsetLeanLeft [-5.0, -0.4, 1.925]; AimOffsetLeanRight [-5.0, 0.4, 1.925]; AimZoomModifier 0.0; FovModifier -20.0 |
| Attach_SVT-40_Sight | Sights | Sight |  |  |  |  |  |  | SightAimPoint object; bOverrideAimOffset True; AimOffset [-5.0, -0.115, 1.6]; AimOffsetLeanLeft [-5.0, -0.45, 1.5]; AimOffsetLeanRight [-5.0, 0.225, 1.625]; AimZoomModifier 0.0; FovModifier -20.0 |
| APS_Attachment_Stock01 | Stocks | Stock | APSStock01 | -0.5 | 0.05 | -0.05 |  |  |  |
| Attach_Mat49_Stock | Stocks | Stock | Mat49Stock | -0.2 |  |  |  |  |  |
| Attach_Mat49_Wooden_Stock | Stocks | Stock | Mat49WoodenStock | -0.25 | 0.005 | -0.005 |  |  |  |
| GreaseGun_Attachment_Stock01 | Stocks | Stock | GreaseGunStock01 | -0.2 | 0.1 | -0.025 |  |  |  |
| K1_Wire_Attachment_Stock | Stocks | Stock | K1WireStock | -0.35 | 0.075 | -0.175 |  |  |  |
| Krasa_Wire_Attachment_Stock | Stocks | Stock | KrasaWireStock |  | 0.15 | -0.15 |  |  |  |
| M712_Attachment_Stock | Stocks | Stock | M712Stock | -0.4 | -0.075 | -0.175 |  |  |  |
| MP40_Attachment_Stock | Stocks | Stock |  | -0.5 |  |  |  |  |  |
| StenMK2_Attachment_Stock01 | Stocks | Stock | StenMK2Stock01 |  |  |  |  |  |  |
| StenMK2_Attachment_Stock02 | Stocks | Stock | StenMK2Stock02 |  |  |  |  |  |  |
| Sten_Wooden_Attachment_Stock | Stocks | Stock | StenWoodStock | -0.5 |  |  |  |  |  |
| Thompson_Wood_Attachment_Stock | Stocks | Stock | ThompsonWoodStock | -0.5 | 0.075 | -0.175 |  |  |  |
| UziMetal_Attachment_Stock | Stocks | Stock | UziMetalSock | -0.7 |  |  |  |  |  |
| UziWooden_Attachment_Stock | Stocks | Stock | UziWoodenStock | -0.5 |  | -0.05 |  |  |  |
| Attach_BAR_Compensator | Supressor | class default (the muzzle items) | BARCompensator | -0.75 | 0.1 | -0.1 | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_FAL_Supressor01 | Supressor | class default (the muzzle items) |  | -0.25 |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_GeaseGun_Supressor01 | Supressor | class default (the muzzle items) | GreaseGunSuppressor01 |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_Johnson_Compensator | Supressor | class default (the muzzle items) | JohnsonCompensator | -1.5 |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Compensator; own fire sound |
| Attach_K1_Compensator | Supressor | class default (the muzzle items) | K1Compensator | -0.5 |  |  | 1.0 |  | FireSocketOverride Soc_Compensator; own fire sound |
| Attach_Klobb_Supressor01 | Supressor | class default (the muzzle items) | KlobbSuppressor |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_Krasa_Compensator | Supressor | class default (the muzzle items) | KrasaCompensator | -0.25 |  |  | 1.0 |  | FireSocketOverride Soc_Comp |
| Attach_Krasa_Supressor01 | Supressor | class default (the muzzle items) | KrasaSuppressor |  |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_M16_Supressor01 | Supressor | class default (the muzzle items) | M16Suppressor |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_M1Para_Compensator | Supressor | class default (the muzzle items) | M1ParaCompensator | -1.0 |  |  | 1.0 |  |  |
| Attach_M1Para_Supressor01 | Supressor | class default (the muzzle items) | M1ParaSuppressor |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_M45_Compensator | Supressor | class default (the muzzle items) | M45Compensator | -0.2 |  |  |  |  | FireSocketOverride Soc_Muzzle_Compensator; own fire sound |
| Attach_M45_Supressor01 | Supressor | class default (the muzzle items) | M45Suppressor |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_M50Reising_Compensator | Supressor | class default (the muzzle items) | M50Reising_Compensator | -1.0 |  |  |  |  |  |
| Attach_M50Reising_Supressor01 | Supressor | class default (the muzzle items) | M50Reising_Supressor |  |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_M712_Supressor01 | Supressor | class default (the muzzle items) | M712Suppressor01 |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_MAC10_Barrel | Supressor | class default (the muzzle items) | Mac10HeavyBarrel | -0.75 |  |  |  |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_MAC10_Supressor01 | Supressor | class default (the muzzle items) | Mac10Suppressor |  |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_SuppressorLong; own fire sound |
| Attach_MP40_Supressor01 | Supressor | class default (the muzzle items) | MP40Suppressor |  |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_Mat49_Supressor01 | Supressor | class default (the muzzle items) | Mat49Suppressor |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_Mosin_ExtendedBarrel01 | Supressor | class default (the muzzle items) | MosinExtendedBarrel | -0.6 |  |  | 2.0 |  | FireSocketOverride Soc_Comp |
| Attach_SVT40_Supressor01 | Supressor | class default (the muzzle items) | SVT40Supressor |  |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_StenMK1_Compensator | Supressor | class default (the muzzle items) | StenCompensator | -0.25 |  |  | 1.0 |  |  |
| Attach_StenMK2_Supressor01 | Supressor | class default (the muzzle items) | StenMK2Supressor01 |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_Uzi_Supressor01 | Supressor | class default (the muzzle items) | UziSupressor |  |  |  | 1.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
| Attach_Viper_Supressor01 | Supressor | class default (the muzzle items) | ViperSuppressor |  |  |  | 2.0 |  | FireSocketOverride Soc_Muzzle_Suppressor; own fire sound |
<!-- table:end -->

## Test list for the next run

Status after 2026-12-11: items 1, 2, 4 and 6 are done (the sweep and the aimed climb run read parts, numbers and the aimed view; see "The modifier test run" below). Items 3 (the armour dummy with a suppressed gun), 5 (taking a magazine off in a raid, partly Tested 2026-12-10) and 7 (how long a bot takes to turn to a suppressed shot) were not run.

In order, cheapest first. The first two need no raid.

1. Done 2026-12-10 (see the live read above): `tools/t_attachments.lua` at the lobby, then `python tools/attachments_check.py
   attachments.txt rows.json`.
2. In a raid holding a fitted gun: run the same probe again. It adds the held gun's class, `AmmoPerClip`, `VerticalRecoil`, and the part
   in every slot with its numbers. Settles: that the slot offsets and field names are right, and the item row to Blueprint link for
   whatever is spawned.
3. Damage: the armour test dummy (`tools/armour_test/`) with a suppressed gun and the same gun bare. Expect the suppressed gun to hit
   for base plus its adjustment and the armour to still be handed back. Settles the botdamage fix.
4. Recoil: `tools/recoil_test/` with a stock and a compensator fitted on one automatic gun. Expect the climb to change by the summed
   `VerticalRecoilAdjustment`. Settles `recoil.lua adjustments()`.
5. Magazine: done for fitting (reload filled to 20). Remaining: in a raid take the magazine off; expect the clip cut to the gun's
   own size, the extra rounds in your pockets and the part in your pockets (or on the ground when they are full). Then fit the spare
   in the lobby and check it comes back. Run `tools/t_attach_log.lua` first to see what the game itself did.
6. Scope: take it off in a raid (expect the part in your pockets and the aimed FOV back to `AdsFOV`), and check the aimed FOV with it
   fitted: the same with the SVT or M16 scope. The probe's `view` row gives `AdsFOV`, the camera's `FieldOfView` and `bIsTargeting`;
   aim down the sights, run it a third time while aiming. Expected: the aimed FOV is `AdsFOV` plus the scope's -20.
7. Hearing: fire a suppressed gun and the MAC10 barrel near a bot, compare the time it turns to you.

### The modifier test run (`tools/attach_test/`)

One bridge script, two layers, started from a throwaway raid on foot (it takes every gun you carry away): copy `attach_test.lua` to
`bridge/attach_test.lua`, queue a `bridge/dir_eval.lua` that runs it (or a starter that waits for a file), then summarise with
`python tools/attach_test/summarise.py bridge/attach_test_sweep.txt bridge/attach_test_fire.txt`. A file `bridge/attach_test_stop` ends it.

- Layer 1, the sweep: for every gun with parts of its own (name matched, the part's slot taken from its name), bare, each part alone,
  then one of every slot together. Reads the slot actor classes, `MagAmmoAmount`, `FovModifier` next to the gun's `AdsFOV`, the muzzle and
  stock sums of vertical and horizontal recoil and damage, the fire socket, and the mod's own suppressed verdict (`AI.gunshotRadius` with
  a suppressed multiplier of 0.5, so 500 means suppressed). Checks one actor per gun. Not confirmed: whether the game builds a part on a gun
  it does not fit (the name match is only a guess at compatibility); the sweep records what it builds. Clip capacity is read from the
  magazine actor, not by reloading.
- Layer 2, recoil climb: for guns whose parts move `VerticalRecoilAdjustment`, bare and with the lowest and the highest value, aimed, 8 shots,
  hold the mouse at a wall. The summary compares the climb ratio with (V + adjustment) / V. Not confirmed until run: the figure is the
  view pitch read at each shot, so slow blends (M712) will read low.
- Not covered: damage per hit against a dummy (`tools/armour_test/` does that) and how long a bot takes to react to a suppressed shot.

### The doubled gun actors have a cause now (#680, merged from master 2026-12-10)

- The game builds its own HUD overlay about 0.6 s after the match HUD, and building it spawns an actor for each gun already in a slot.
  Feeding the loadout in before that gave every gun two actors. `loadout.lua ensureHud` now waits up to 3 s for the game's overlay. Reported
  there as tested twice with one actor per gun. This matches the census above (two rounds of `Server_EquipItem` in two raids, none in the
  third); the weapon census (`tools/t_weapon_census.lua`) is the way to confirm it on a given build. `attachfix.lua` still clears a part off
  every copy with the same item id, which is harmless with one actor per gun and kept for a gun that gets doubled some other way.

### First full run of the modifier test (2026-12-11, build 65 install, raid on foot, AI frozen)

- Tested: the sweep finished all 140 builds (28 guns, bare, each part alone, all slots) with no crash and every build had one gun actor (`n 1`, `copies 1`). The two earlier crashes were at the first loadout call; this run ran every step from the game thread tick hook, and it is the first run that got past it. That the other thread was the cause is Not confirmed, only that this version does not crash.
- Tested: the firing run built 19 aimed configurations and recorded 18 (the Thompson bare build got 0 shots in 60 s because the first countdown started before the player was ready). On all 18 the measured climb ratio matched (V + adjustment) / V within the 25 percent allowed, mostly within 5: Bar compensator 0.57 against 0.57, Fal compensator 0.88 against 0.88, Mac10 heavy barrel 0.63 against 0.59, Krasa compensator 0.80 against 0.86, Uzi metal stock 0.59 against 0.62.
- Tested: magazine parts change `MagAmmoAmount` as their names say (SVT40 default 10, 20 round 20, drum 40; Sten 32 and drum 50; Bren 20, 36 and 42).
- Tested: the gun's own `AdsFOV` reads 80 with and without a sight, while the sight reads `FovModifier` -20 (SVT40 and M16 scope) and -5 (Bren sight). So the part does not change the gun's property. Whether the modifier is applied to the view in the game's ADS path is Not confirmed by this run (the earlier Blueprint audit says it is applied natively).
- Tested: the mod's suppressed verdict follows the fire socket, not the item name. The Bar compensator part builds `Attach_BAR_Compensator_C` but its socket is `Soc_Muzzle_Suppressor`, so it reads as suppressed (radius 500); the Fal "compensator" row builds `Attach_FAL_Supressor01_C`; Krasa and Sten compensators read 1000. Not confirmed: whether the Bar part is meant to be quiet in the game's own noise.
- Raw files for the run are in `recoil_scratch/attach_run1/` in the install, not in the repo.
- Tested: the Thompson bare build was redone later with all 8 shots (climb 28.73 degrees against 20.42 with the wood stock, a ratio of 0.71 against the expected 0.71).
- Tested (player report, 2026-12-11): fitting a scope on a gun in a raid with the inventory UI and letting `attachfix` rebuild it worked, with no manual re-equip. The log lines were not read.
- Tested (extra run, `ATTACH_TEST_SWEEP`, 20 builds, one actor each): the three Mosin parts built on `MosinObrezPistol` (the only Mosin gun row): magazine 5 bare, 10 with `MosinExtendedMag`, `MosinExtendedBarrel` vertical recoil -0.6 and damage +2.0 with the compensator socket (radius 1000). `556ExtendedMag` has no gun of its own by name and built on the M16, the Daewoo K1 and the Stoner, each with magazine size 30. So the game builds a part on a gun whose own parts it is not (compatibility is not checked when a loadout string is built; Not confirmed what the inventory screen allows).

### Sight field of view, tested in game (2026-12-11, `ATTACH_TEST_FOV`)

- Tested: with the player aiming by hand, the camera manager's `GetFOVAngle()` fell to a lowest of 60 with `Attach_SVT-40_Sight` and with `Attach_M16_Sight` (hip 80, `FovModifier` -20), to 75 with `Attach_Bren_Sight` (-5), and stayed 80 on the SVT 40 bare. So the game does apply the sight's `FovModifier`; the gun's own `AdsFOV` property stays 80 either way.
- Tested: the camera component `fov.lua` reads (the pawn's first camera) kept `FieldOfView` 80 at the hip and when aiming, with and without a sight, and aiming with `ServerSetTargeting` alone moved nothing (the zoom runs with the player's own aim). So the aim zoom is not in that component. `fov.lua` takes the game's zoom as `FieldOfView` over the hip value, which would read 1.0 always; its FOV and ADS_ZOOM settings are Not confirmed to change the view. This was not tested here with them switched on.
- Raw file: `fov_manual_aim.txt` and `fov_server_aim.txt` in `recoil_scratch/attach_run1/`.

### Muzzle parts: socket and sound (Tested 2026-12-11, `ATTACH_TEST_SOUND`; the game's files agree)

Read from each built muzzle actor (`AttachmentFireSound` name, `FireSocketOverride`) and the cooked Blueprints:

- Sockets: `Soc_Muzzle_Suppressor` on the suppressors and also on three parts that are not suppressors in sound: `Attach_BAR_Compensator` (mesh `BAR_Compensator`), `Attach_FAL_Supressor01` (item row `FALCompensator`, mesh a muzzle device) and `Attach_MAC10_Barrel` (mesh `MAC10_Supressor02`, a suppressor shape). `Attach_MAC10_Supressor01` uses `Soc_Muzzle_SuppressorLong`. Compensators use `Soc_Comp`, `Soc_Compensator` or `Soc_Muzzle_Compensator`, or none (Sten Mk1, M1 Para, M50 Reising).
- Sound: every real suppressor plays a cue named Supressor or Suppressed (`SMG_Single_Shot_Supressor_Random_Cue`, `SMG_Random_Shot__Suppressed__Cue`, `SMG_Random_Suppressed_Shot_Cue`, `M16_Single_Shot_Supressor_Random_Cue`). The three odd parts play the gun's normal cue. Compensators with their own sound play a normal one (`AR_Single_Shot_Random` on the K1, `SMG_Single_Shot_Cue` on the M45, a sniper cue on the Johnson); the Krasa and Mosin parts, and the Sten, M1 Para and M50 Reising compensators, carry none (the gun's own plays).
- Not confirmed: whether the game itself makes the three odd parts quiet for bots (its own hearing is native). The mod now treats them as loud, as they sound.
- Damage adjustment (Tested, the live sums match the table above): 1.0 on the BAR, FAL, K1, Krasa, M1 Para and Sten compensators, 2.0 on the Johnson compensator and the Mosin extended barrel, and none on the M45 and M50 Reising compensators or the MAC10 barrel; the suppressors carry 1.0 or 2.0.
