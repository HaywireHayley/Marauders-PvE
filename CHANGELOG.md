# Changelog

Public test builds are on [GitHub Releases](https://github.com/HaywireHayley/Marauders-PvE/releases).

## Public test, 31 Dec 2026, build 71 (`public-test-20261231.71`)

Happy New Year! Faster, smoother raids, your own ship with its own guns, and a first look at Zer0ardiance's new map. Build 70's
update button installs this one for you, keeping your saves. **If yours says CAN'T CHECK** (builds up to 69), update by hand
once: close the launcher, download `MaraudersOffline-20261231.71.zip` below, and unzip it over the folder that contains your
MaraudersOffline folder, replacing files.

### New, switched off until you turn them on

These are new and need more people to try them. Find them in the game under F10 > Features, and tell us how they do.

- **A new map (PR #746):** Zer0ardiance's minimap and full-screen map, with room names, locked doors, your crew and the way to
  your next task. M opens it, N hides it, B picks the next task. Turn on **New map (test)** and restart the game. It can freeze
  for about a second the first time it maps a place. The floor drawings are Ahtu's. Thanks Zer0ardiance and Ahtu.
- **Join from the lobby (PR #745):** turn on **Co-op: wait for the host (test)** and JOIN keeps trying for 15 minutes, so you can
  press it while your friend is still in their lobby. Not tried with two PCs yet.
- **No frame rate cap (PR #737):** past the game's own 144 fps. Thanks Zer0ardiance.
- **Crash while closing the game (PR #736):** a possible fix, to try if yours crashes on the way out. Thanks Zer0ardiance.

### Changes

- **Raids load faster and run smoother (PRs #695, #744):** far fewer hitches, and distant soldiers no longer move in steps. Thanks sp0rrk.
- **Calmer raid starts (PR #695):** rival crews launch spread out instead of all at once, they leave your ship alone for the first
  60 seconds, and the first fights between ships come later. The old pace is a few settings away in F10.
- **New recruits (PR #739):** a **NEW RECRUITS** button on the HIRE tab swaps everyone for hire, for $250. Thanks PinnaD.
- **Co-op box (PR #740):** the launcher now spells out the order to join in, the build you both need and the network to share.
  Thanks Skif the Rat, groundzeroday and SilverWolf.

### Fixes

- **Your own ship, your own guns (PR #738):** an Interceptor or Heavy could fly as another ship, or without its torpedo launcher
  or triple turret. Thanks PinnaD.
- **Raid summary (PR #747):** it could go missing after a raid. It's now on the game's "You escaped" screen, or in our own panel
  when you leave early.
- **Ships and airlocks (PR #695):** rival crews no longer attack you while you're docked, airlocks no longer shut on you, and a
  ship you take that came with the level is kept.

## Public test, 26 Dec 2026, build 70 (`public-test-20261226.70`)

The update button works again. **If your launcher says CAN'T CHECK, it can't update itself to this one.** One step by hand,
once: close the launcher, download `MaraudersOffline-20261226.70.zip` below, and unzip it over the folder that contains your
MaraudersOffline folder, replacing files. Your saves are kept; a few launcher boxes (minimap, borderless window, female
character) go back to their defaults. If the orange **!** is there, just use it as usual.

### Fixes

- **CAN'T CHECK (PR #720):** GitHub changed its security certificate on 26 December, and on some PCs Python doesn't know the
  new one yet, so the launcher couldn't look for builds or download them. It now brings its own up to date list of
  certificates, for updates and for the installer. Thanks PinnaD and groundzeroday for the reports.
- **The launcher says why (PR #720):** when a check fails, hold the mouse over the button to see the reason (no connection,
  GitHub's request limit on a shared or VPN address, or a certificate problem).

## Public test, 25 Dec 2026, build 69 (`public-test-20261225.69`)

A new look for the fan-made intro, and a batch of fixes for saves, crews, soldiers and rival crews. On build 1 of 17 Nov or
later (builds 63-66: see build 67's note below), the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Fan-made intro: the gritty cut (PR #719):** the same story and broadcast, remade to look like it belongs in Marauders: a
  rusted, riveted gunboat, a near-black sky, real flame and smoke, and a dock whose doors shut on a painted skull and
  crossbones. Still off by default (the launcher's **Fan-made intro video** box).

### Fixes

- **Saves and crew (#554, #555, PR #712):** a damaged crew file is kept aside instead of being replaced by an empty roster,
  importing a backup brings the crew and their gear, and Undo last raid won't put a cut-off copy over a good save or keep the
  crew's credit for the undone raid. Crew you can't afford no longer come along for free once a wage has emptied the bank.
- **Problem reports (#554, #555, PR #712):** a report made with the game open includes the live save, and one locked file no
  longer stops the whole report.
- **Soldiers (#413, PR #716):** a soldier who replaces a dead one now stops to reload, and soldiers no longer give up on a new
  fight because of the last one.
- **Rival crews (PR #715):** boarders keep fighting after their ship is sunk or leaves, turrets the mod fits keep their own
  damage (some were far too weak), and a crew no longer spawns early when you come back to a station.
- **Death screen (PR #718):** the damage total counts every recent hit, not only the last 16.
- **F10 presets (PR #717):** saving during a raid condition stores your own values, not the condition's, and long non-English
  names are no longer cut in the middle of a letter.
- **Game folder (PR #713):** after a game update, switching back to online no longer restores outdated files, and game folders
  with non-English letters or [square brackets] in the path work.
- **Offline server (PR #714):** it refuses requests from web pages, keeps running when it meets a file it can't read, and two
  players on one PC no longer share recovered loot.

## Public test, 18 Dec 2026, build 68 (`public-test-20261218.68`)

The fan-made intro gets a voice. On build 1 of 17 Nov or later (builds 63-66: see build 67's note below), the
launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Fan-made intro: the pirate broadcast (PR #703):** a cut-down "For 70 years" speech crackles over the ship's radio,
  broken up by static: "For seventy years!", "The empires split the bounty.", "No more.", and "We are..." after the
  doors slam, with "Marauders." landing on the logo. The voice is a synthetic placeholder for now. The station's
  searchlight also no longer sweeps through its own asteroid. Still off by default (the launcher's **Fan-made intro
  video** box).

## Public test, 17 Dec 2026, build 67 (`public-test-20261217.67`)

Updates work again. **If you're on build 63, 64, 65 or 66, the launcher says UP TO DATE and can't update itself to this
one.** One step by hand, once: close the launcher, open `version.txt` in the MaraudersOffline folder with Notepad, make
its line `public-test-20261211.65`, save, and start the launcher. The orange **!** comes back and installs this build,
keeping your saves. Builds 1 (17 Nov) to 62 update from the launcher as usual.

### Changes

- **The launcher sees new builds again (PR #702):** builds 63 to 66 were packed without the date in their version, so
  their launcher couldn't compare itself with a newer build and said UP TO DATE. This build has the date back, the
  launcher also copes without it, and the build tool refuses to make another like that. Thanks PinnaD for the report.
- **Check for updates any time (PR #702):** click the greyed-out update button to look again. A launcher left open also
  looks every hour.
- **Fan-made intro, director's cut (PRs #701 and #702):** 21 s instead of 28, with the salvage tug rebuilt to look like
  it belongs in this game. It has an armoured bow like an APC's, periscopes instead of glass (the big one turns to watch
  the rock that nearly hits it), worn ceramic tiles, and red plating with the paint scraped, rusted and shot through. The
  outpost stays hidden until the chase, and the doors slam in a wide shot with a quiet beat before the logo. Still off
  by default (the launcher's **Fan-made intro video** box).

## Public test, 16 Dec 2026, build 66 (`public-test-20261216.66`)

A fan-made startup video, if you want it. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one
for you, keeping your saves.

### Changes

- **Fan-made intro video (PR #699):** a new launcher box, **Fan-made intro video**, off by default. With it on, offline
  mode plays a 28 s intro of our own instead of the game's video: a salvage tug fires up in the dark, threads an asteroid
  field, and is scanned and let into a pirate outpost before its skull-painted bay doors slam shut. Everything in it was
  made for the mod (models in Sculta, rendered with Sculta); the music is alkakrab's *Hybrid 3* and the sounds are from
  Chequered Ink and Outta This World Audio, all credited in CREDITS.md. **Skip the intro video** still wins when both
  are on. The video downloads as its own small part, only when it changes.
- **VR (experimental, #696, PRs #697 and #698):** docs/vr/ has a UEVR profile for the game, with the held weapon on the
  right controller and the first-person arms and mask hidden. It's documentation and a profile only, so nothing in the
  mod changes.

Tested in game: the fan intro played through to the title menu in offline mode, and offline mode put the game's own video back
with the box off (both mode scripts checked). Not tested in game: the VR profile in a headset.

## Public test, 11 Dec 2026, build 65 (`public-test-20261211.65`)

The downed Capital Ship when you want it. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one
for you, keeping your saves.

### Changes

- **Downed Capital Ship location odds (#612, PR #692):** a new F10 setting, How many > **Downed Capital Ship location
  odds**. 1 = the game's own (about 3 raids in 10 on the Penal map, 1 in 5 on the Asteroid map), 20 = nearly every
  raid, 0 = never. The **Capital ships** raid condition now sets it to 20, so the Capital Ship is really there. The
  game allows one per map, so at high settings the extra spots that roll it stay empty: those maps get fewer
  decorations, minefields and Mini Mines.

Tested in game: with the Capital ships condition, the Capital Ship was on the map in 3 of 3 Asteroid and 2 of 2 Penal
loads; with no condition the game's own odds stayed. Not tested in game: the F10 slider itself (it sets the same value
the condition does), boarding a Capital Ship that appeared this way, and starting the raid from the lobby.

## Public test, 11 Dec 2026, build 64 (`public-test-20261211.64`)

Send your crew somewhere. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Changes

- **Crew "go there" order on G (#627, PR #690):** look at a spot and press **G**: your hired crewmates walk there,
  spread out around it, and hold it until you press **H** (back on you). The spot has to be within 60 m and somewhere
  they can walk to; otherwise they say "too far, can't see where" or "can't get there". The key is listed in the
  in-game key help, the launcher's controls and the README.

Tested in game (a throwaway save, Spaceport_01, two crewmates): G at a spot 8 m away, both stood within 1.5 m of it
12 s later and stayed there while the player walked off; H brought them back. Not tested in game: G in space maps or
on stations other than the Spaceport, and with more than two crewmates.

### Research

- **How often the downed Capital Ship appears (#612):** each map rolls its locations from weighted tables at load.
  On Space_Beta (Asteroid) nine side spots each roll from a table where the Capital Ship has weight 5 out of 215
  (2.3 %), so about one raid in five has it. The tables are reloaded with every map, so changing the odds needs a
  hook between the table loading and the spots rolling; that's the next step. Details in docs/notes/space.md.

## Public test, 11 Dec 2026, build 63 (`public-test-20261211.63`)

A fix for a bought ship that doesn't launch. On build 1 of 17 Nov or later, the launcher's orange **!** installs this
one for you, keeping your saves.

### Changes

- **A bought ship set active still launched the Rustbucket (#662, PR #688):** if two of your ships were both marked
  active (the hangar's switch didn't clear the old one), the raid took whichever came first in the save, often the
  older ship. Now the ship you set active last goes into the raid and the others stay in the hangar. The mod's log
  now says which ship it launched (`your ship: ...`), so a report shows it.

Tested in game (a throwaway save): bought a Heavy Cruiser (saved inactive), SET AS ACTIVE SHIP (saved active, in the
raid loadout), back to the Rustbucket (saved inactive); with two ships active in the save, only the newer one went
into the loadout and the mod picked it. Not tested in game: a full raid launch from the lobby button (the test tools
can't press it), and switching straight from one bought ship to another in the hangar. If your ship still doesn't
launch, send a report: the `your ship:` line says what the raid used.

## Public test, 10 Dec 2026, build 62 (`public-test-20261210.62`)

Contract kills counted right, and easier enemies that actually miss more. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Contract kills miscounted (#658, PR #685):** each rival crew member you killed counted twice toward weapon and
  "any kill" contracts ("5 kills with a Luger" done after 2), and "Kill N Marauders" also counted rivals killed by
  your crew, the guards or other crews, even in a raid where you killed no one. Each kill now counts once, and only
  your own. A rival wears a raider or commando body, so killing one still counts as a Marauder kill.
- **Enemies still hit almost every shot on low Aim settings (#673, PR #686):** past a point the game's aim doesn't get
  any worse, and Easy was already there, so turning the Aim sliders further down did nothing. Enemies now pause their
  shooting for part of the time: F3 > Aim > **Pauses in their shooting** (0 to 0.8, Easy 0.3, Normal and harder 0),
  plus the pause length. "Their worst possible aim" above 0.85 adds pauses too.

Tested in game (Space_Solo_01 and Spaceport_01, a throwaway save): kills from the bridge, with rivals among them,
gave one contract event per kill and the rivals' as Marauder kills (4 of 4 in the last run); at 0.6, soldiers fired
107 shots in about 50 s against 195 with no pauses. Not tested in game: a rolled Luger contract itself, kills by the
player's own gunfire rather than damage from the bridge, and how often enemies hit you with pauses on (god mode was on).

## Public test, 10 Dec 2026, build 61 (`public-test-20261210.61`)

The fix for cash and levels lost to F9's Zero to Hero skip, one copy of each gun in raids, spork's ship, repair and
pod breach fixes, shorter raid loads, and a VR option to hide the first-person mask. On build 1 of 17 Nov or later,
the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Cash, XP and level lost after F9 "Skip Zero to Hero step" in a raid (#677, PR #678):** in a raid the game doesn't
  hold your profile, so the skip's hand-in saved "zero plus the step's reward" over your real cash, XP and skill
  points. One player went from 4.7 million to 32,000 cash, another from their level down to 3. The skip now only works
  in the lobby, and the backend ignores any drop in cash, XP or skill points written during a raid. If it happened to
  you: launcher > your save > **Give items or cash** sets your Cash and Player level back.
- **Two copies of every gun in raids (#680, PR #681, found by spork):** the game spawned your loadout's guns a second
  time, so 2 cycled through the copies and attachments changed in a raid went on the copy you weren't holding. The
  loadout now goes in a few seconds later and each gun spawns once.
- **Ships, repair and pod breaching (PR #683, from #674 and #675, thanks spork):** a taken ship comes home as the ship
  you flew, with its name (#434); a taken ship's key cards work in airlocks; fire extinguishers repair the hull (about
  a fifth of an Interceptor's hull per bottle) and empty in the game's own time; F9 Extract now keeps the ship you came
  in or took; God mode no longer leaves the ship you got out of unable to take damage; debris from blasts stays close;
  the pod breach cinematic plays, and breaching your own ship lands you on a floor; hull damage effects show at the
  right strength; and the hitches at the first pod flight, at a breach and with Bottomless mags on are gone. Step
  height is back to the game's own (1): 1.5 let you walk onto boxes and railings (F10 > Features still sets it).
- **Shorter raid loads (#664, PRs #668, #669, #670, #672):** from the second raid of a session, the freeze as a raid
  starts went from about 5 s to under half a second in our test, and boarding came 12 s after the load instead of 26.
  The mod's object searches skip the work when nothing changed, through a new native helper (`pvefast.dll`), which
  also does the soldiers' aim reads and writes.
- **Loot kept after a crash (#663, PR #667):** if the game crashes or is closed mid-raid, the items you picked up in that
  raid go to the gift box at your next login, at the item's default stack and condition. The gear you brought in
  already came back (#49).
- **VR: hide the first-person mask (#679, PR #682):** F10 > Features > **First-person mask** = 0 hides the mask frame
  the camera sits in, for playing in VR through UEVR.
- Docs (PRs #671, #676): the research log is split into one file per system under docs/notes/, with summaries of what
  the issue threads settled.

Tested in game (Space_Alpha, throwaway saves): F9's Zero to Hero skip refused in a raid; the raw hand-in reproduced
the XP reset in a raid and added XP in the lobby; a three-gun loadout gave six gun actors before the change and three
after (two raids); the mask hidden at 0 and shown at 1. spork tested the ship and pod items in their PRs; here they
were only smoke-tested (three raids and F9 Extract now). Not tested in game: the backend's in-raid guard (tested by
replaying the report's numbers), the mask under UEVR itself, loot recovery after a real crash, and land raids.

## Public test, 6 Dec 2026, build 60 (`public-test-20261206.60`)

The mod's messages now show on screen. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one
for you, keeping your saves.

### Changes

- **Messages on screen (PR #659):** several of the mod's messages never showed, only in the log: what K/J did in
  the inventory ("Took X", "No room for X"), the ship boost ("BOOST", "Boost recharging"), space-gate messages, the
  warning when you quit mid-raid, rival crew lines and "Reinforcements are coming to retake the X". They now show
  as a short orange card at the top centre of the screen, the newest replacing the last.

Tested in game (Space_Alpha): the quit warning wraps to two lines at the top centre, clear of the raid's LOOT KILL
ESCAPE banner and oxygen timer, and a newer message replaces it and goes when its time is up. Not tested: each of
those messages from its own trigger (they all go through the same code).

## Public test, 5 Dec 2026, build 59 (`public-test-20261205.59`)

Crew fixes: hired crew come along when the game reads your cash too early, they follow you into airlocks, and you can
now see what they say. Plus a reminder when the minimap is hidden. On build 1 of 17 Nov or later, the launcher's
orange **!** installs this one for you, keeping your saves.

### Changes

- **Hired crew stayed home (#629, PR #653):** starting a raid right away, before the game had loaded your profile,
  read your cash as $0, so every crewmate stayed home "unpaid" even with money in the bank. A $0 reading now counts as
  "couldn't read it": the crew comes along and no wage is taken that raid.
- **Crew left at the airlock (#633, PR #652):** crewmates can't walk into an airlock chamber, and one right behind you
  used to wait outside. Now, 1.5 s after you step into the chamber, any crewmate not in it with you is brought in.
- **Minimap not showing (#631, PR #654):** N hides the minimap and that sticks for later raids, so one stray press hid
  it for good. Now, 10 s into a raid with the minimap hidden, the tips panel says "Minimap hidden: press N to show it".
- **Crew lines on screen (PR #656):** the crew's lines ("Pavel is down", "on the guns", "Crew: hold here") never
  showed, only in the log. The newest one now shows in orange under the crew health readout for 5 s. "Stayed home:
  wages unpaid" and promotions after a raid show in the tips panel.
- **Minimap text over the crew readout (PR #655):** a long step under the minimap ran out of its panel and over the
  crew health readout. The panel now grows to fit its text and the readout moves below it.

Tested in game (Spaceport, Space_Alpha): the $0 cash start with Pavel hired, Pavel brought into the Spaceport airlock
chamber, the minimap reminder, the panel growing with long text, and "Crew: on me" under the readout. Not tested: a
full airlock door cycle with crew (1.5 s may be tight), other resolutions and UI scales, and the unpaid and promotion
notes themselves (they use the same tips panel as the minimap reminder).

## Public test, 5 Dec 2026, build 58 (`public-test-20261205.58`)

Smoother raids: the regular little hitch every 10–20 s is gone. Plus built-in upscaling and sharpening, and an
experimental DirectX 12 option. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Changes

- **Micro-stutter in raids (#336, PR #650, also reported in #628):** almost every 10 s one frame took 40–60 ms. It
  was our own mod scanning the whole world for ships and mines, and looking up turret types, over and over. It now
  keeps those lists current as things appear instead. In our test the worst frame went from 33–61 ms to about 20 ms,
  and the hitch was gone from 11 of every 12 ten-second stretches.
- **Upscaling and sharpness (#628, PR #643, thanks Pöhlbert):** the game's resolution scale looked blurry and grainy.
  New in F10 > Features (and the launcher's SETTINGS): **Upscaling: TAAU** (on: the engine's temporal upsampling, clean
  below 100 % instead of grainy), **Sharpen** (0–2, default 0.5; 0 is the game's look), **Render scale** (50–100 %,
  0 = the game's slider) and **Motion blur** (off/on). No extra downloads.
- **DirectX 12, experimental (#648, PR #649):** the game already includes it. Tick "DirectX 12 (experimental)" in the
  launcher's SETTINGS (Windows). In our test it used about 18 % less CPU on the render threads at the same frame rate,
  which may help if your CPU is the bottleneck. New areas may hitch the first time on DX12: tell us how it goes.
- **What we tested and don't recommend:** OptiScaler can't add FSR/XeSS/DLSS to Marauders (the game has no upscaler
  for it to replace), ReShade's sharpening does the same as the new built-in one, and Special K doesn't change the
  stutter. Details on [#628](https://github.com/HaywireHayley/Marauders-PvE/issues/628).

Tested in game (Space_Alpha): the frame log before and after the stutter fix, upscaling and sharpen at 67 % and 100 %,
and DX12 from the launcher setting. Not tested: 4K, Linux/Proton with the new settings, long play on DX12, and
defusing a mine after the stutter fix.

Still looking into: hired crew not coming on raids (#629) and the minimap not showing (#631). Both worked in our
tests, so if it happens to you, please send the report zip (launcher > REPORT) from that session.

## Public test, 5 Dec 2026, build 57 (`public-test-20261205.57`)

Hold-area objectives at stations that load in later count again, F9's Zero to Hero skip works on every step, and
F9 soldiers spawned with AI frozen are visible. Plus a quick start for playing in VR with UEVR. On build 1 of 17 Nov
or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Hold-area objectives (#632, PR #637, thanks spacedork_):** objectives like "Hold prison armory" never counted
  when their station loaded after the raid started (space maps load stations as you fly up to them). New stations'
  objective areas are now picked up a couple of seconds after they load.
- **F9 Skip Zero to Hero step (#630, PR #638, thanks spacedork_):** it refused every "bring back an item" step and
  couldn't skip weapon steps like the SVT one. It now completes any step through the game's own progress and collect,
  with the step's rewards, then moves you on to the next one.
- **F9 spawns with AI frozen (#634, PR #639, thanks spacedork_):** soldiers spawned while Freeze AI was on were
  invisible. They now get a moment to land and appear before the freeze holds them.
- **VR (#635, PR #640):** players are raiding in VR with [UEVR](https://github.com/praydog/UEVR). New
  [docs/VR.md](https://github.com/HaywireHayley/Marauders-PvE/blob/master/docs/VR.md): start the game from the
  launcher, inject UEVR into `RaidGame-Win64-Shipping`, settings that help. Not tested with a headset by us yet: tell
  us how it goes and share your UEVR profile.

Tested in game (Space_Alpha): standing in the Rebel Base "Hold the Rebel Base Annex Entrance" area counted up to
39/60 in about 40 s; F9 skip moved chapter A from step 2 to step 3 and saved the rewards; a soldier spawned with AI
frozen was frozen and visible. Not tested: the Penal Colony armory itself, and the SVT step itself.

Still looking into: hired crew not coming on raids (#629) and the minimap not showing (#631). Both worked in our
tests, so if it happens to you, please send the report zip (launcher > REPORT) from that session.

## Public test, 2 Dec 2026, build 56 (`public-test-20261202.56`)

Linux / Steam Deck: the "Unable to load library steamclient64.dll" box at PLAY should be gone. On build 1 of 17 Nov
or later, the launcher's orange **!** installs this one for you, keeping your saves (on Linux, run install.sh again).

### Changes

- **Linux/Proton start fixed (#161, PR #624, thanks to the Linux player who traced the root cause):** the box wasn't about
  steamclient64.dll. UE4SS changes the process's DLL search path when it starts, which Windows tolerates but Wine
  doesn't, so the game's own steamclient64.dll load failed. On Linux the offline switch now renames those three calls
  in the game folder's copy of UE4SS.dll to harmless ones. Windows is unchanged.

Tested: the patch gives the exact file the reporter ran successfully under Proton (game started, reached the offline
backend); unit tests on Windows and WSL. Not tested here under real Proton.

## Public test, 2 Dec 2026, build 55 (`public-test-20261202.55`)

Soldiers stop chasing you forever: one that can't see you from far off gives up after 25 s. On build 1 of 17 Nov or
later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Bots lose track of you (#605, PR #622, thanks OPHACKI for the report):** build 52 stopped soldiers shooting at
  you from past 40 m when they can't see you, but they stayed locked on for good ("never breaks aggro"). Now a soldier
  that hasn't seen you for 25 s, while you're more than 40 m away and it isn't being hurt, drops the fight and goes
  back to patrolling; it spots or hears you again as usual. The log says "lost track of its foe".

Tested in game (Spaceport): with you out of sight 70 m away, the guard stopped firing, let go after 25 s, and fought
again when you came back into view.

## Public test, 2 Dec 2026, build 54 (`public-test-20261202.54`)

Hotfix: the F9 debug menu works again. Build 53 broke it; sorry about that. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **F9 debug menu (#609, PR #620, thanks spacedork_ and djbonesdeuce for the quick reports):** pressing F9 did
  nothing in build 53: a mistake in the new "Spawn a soldier / guard / military" button stopped the menu from drawing.
  Fixed, and this time tested in game: F9 opens, each enemy type spawns, Freeze AI stops and restarts them.
- Also checked in game this time: the higher step height from build 53 is active (1.5x).

## Public test, 2 Dec 2026, build 53 (`public-test-20261202.53`)

Higher step height is on, the F9 menu can spawn the enemy type you pick and freeze the AI, and an optional MG42
sound fix is ready to try. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Changes

- **Step height (#330, PRs #610 and #616):** you walk up steps and ledges 1.5x as tall without jumping. F10
  > Features > "Step height" sets it from 1 (the game's) to 2. The vault itself is unchanged.
- **MG42 sound (#509, PR #616):** the MG42 plays 4-6 shot sounds for each bullet. A fix is in, but **off** until
  someone tries it: F10 > Features > "MG42: one shot sound per bullet". If the game crashes when you fire with it
  on, please send the report zip.
- **F9 debug menu (#609, PR #617, thanks spacedork_):** "Spawn a soldier / guard / military" with "Next enemy type"
  to pick which, and "Freeze AI": every soldier but your crew stops moving and shooting until you turn it off.
- **Report a problem (#555, PR #618):** when the selected save shows DAMAGED, "Include the selected save" starts
  ticked, and the zip now carries its backup copies and a list of its files, so we can see what broke it.

Not tested in game: all of the above.

## Public test, 1 Dec 2026, build 52 (`public-test-20261201.52`)

Bots stop shooting you through walls from across the map, the lobby warns when you can't pay your crew, and the bank
logs every change. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Far shots through cover (#605, PR #614, thanks Skooma Dealer for the report):** past 40 m a soldier only shoots at
  a foe it can see, and holds fire when it loses sight of you. When you're hurt while a soldier fights you from beyond
  150 m, the log gets a `[#605]` line (who, how far, whether it could see you, whether its gun was equipped). Please
  send the report zip if it still happens.
- **Crew wages and the bank (#604, PR #613, thanks Skooma Dealer):** the crew page's cash line warns in the lobby when
  the wages of the crew set to come along are more than you have. The "stayed home: wages unpaid" message in the raid
  now shows twice. `backend/server.log` records every change to your bank (`cash A -> B`), so money that disappears
  can be traced.
- **Bullet holes (#514, PR #601):** finding the hole materials no longer scans every object in the game (a ~300 ms
  hitch on space maps); the materials found are remembered between raids.
- Docs (PR #602): a one-page summary of how the mod differs from the original game. PR #610 adds the start of climb
  height (#330); it isn't switched on yet.

Not tested in game: all of the above.

## Public test, 29 Nov 2026, build 51 (`public-test-20261129.51`)

Busy sky keeps its ships boardable, your ship gets a moment's peace after spawning in space, and K/J hitch less in
raids. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Busy sky ships (#592, PR #599, thanks poopchant89):** ships no longer vanish (extract) within 250 m of you; they
  wait at their exit instead. Rival flights and skirmishes stay inside a play area worked out from the stations and
  spawn points, so ships don't fly out past the red barrier. Skirmish winners now stay as an ordinary crew (one
  station, then home) instead of leaving at once, so there are more crewed ships to board.
- **Spawn grace in space (#559, PR #597):** for the first 30 s of a space raid, rival crews don't pick your ship as a
  target and station turrets aim far wide of it. The game's own AI frigates aren't covered yet. The log shows
  `spawn grace` lines.
- **Fewer hitches on K/J in raids (PR #598):** the raid quick-move keys use the cached player controller instead of
  a 30-60 ms search on every press.

Not tested in game: all three.

## Public test, 29 Nov 2026, build 50 (`public-test-20261129.50`)

A Linux test build: one more try at the Proton start. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Changes

- **Linux / Proton start (#161, PR #593, thanks Pöhlbert and Scrooge McCoon for the logs):** the game stopped on
  "Unable to load library steamclient64.dll" right after Steam started. The game's own copy of that file is now moved
  aside for the offline start, so the game uses the one Steam already loaded; it goes back when the game closes.
  `config/linux_steamclient.txt` set to `proton` brings back the old swap, `off` leaves the folder alone. Not tested
  under Proton yet: please post your `backend/linux_launch.log` whether it starts or not.

## Public test, 28 Nov 2026, build 49 (`public-test-20261128.49`)

Clearing a guarded station can now bring a retake squad. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Changes

- **Retake squads (#581, PR #590, thanks the Discord tier thread):** when you take down most of a station's guards
  (25% or fewer left, of at least 4), a better-kitted squad arrives 1 to 2 minutes later and hunts you down. Squad size
  follows the station's tier (none at the mines, up to 6 at the Fortress). A message tells you they're coming.
  Features > Retake squads turns it off; the log shows `[retake]` lines. Not yet tested in game.

## Public test, 28 Nov 2026, build 48 (`public-test-20261128.48`)

Stations now have difficulty tiers: the mines get fewer guards, and the Navy Outpost, Capital Ship, Planet Killer and
Fortress get more. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your
saves.

### Changes

- **Location difficulty tiers (#579, PR #588, thanks spacedork_ and HeartCoded for the tier list):** every station
  is rated 1 to 5. The extra guards the mod adds scale from x0.7 (Mini Mine, Asteroid Mine) to x1.4 (Fortress), and
  Penal Colony gets x1.3 more for its numbers. Mid-tier stations (Moon Base, Colony Cruiser, Merchant) are unchanged.
  Backup guard kits lean cheaper or better by tier. Features > Location difficulty tiers turns it off; the log names
  each station's tier.
- **Handler briefings, groundwork (#333, PR #356):** contract briefings in the handlers' voice are written and wired
  in behind a switch. Nothing shows yet: the lobby's contract widget still has to be found in game.

## Public test, 27 Nov 2026, build 47 (`public-test-20261127.47`)

Crew health shows below the minimap again, bots stop crowding the bodies of your last fight, and shotguns lose damage
at range. A mid-flight crash after a rival ship sank nearby gets a set of safety checks. On build 1 of 17 Nov or
later, the launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **Crew health hidden by the minimap (#573, PR #578, thanks spacedork_ for the report):** the crew health readout
  now sits below the minimap panel.
- **Bots converging on a fight's bodies (#557, PR #582):** new bots, guard roams and noise checks keep away from
  spots where bots died in the last 4 minutes, so the bodies can be looted.
- **Crash after a rival ship sinks (#584, PR #585, thanks Taki for the report):** a sunk ship's gun and aim are
  dropped, and other crews forget it as a target. The exact crash isn't confirmed fixed yet: send a report if it
  happens again.

### Changes

- **Shotgun range falloff (#556, PR #583):** your shotgun pellets do full damage to 15 m, falling to 30% at 40 m and
  beyond. Bot shotguns are unchanged.
- **Fewer lobby hitches (#336, PR #586):** crew portraits and the guide popup check no longer search the whole game
  each time.

## Public test, 27 Nov 2026, build 46 (`public-test-20261127.46`)

The raid summary no longer gets stuck over the lobby, and it moves onto the game's own end-of-raid screen together
with how you died. A recovered save keeps its stash size, and any save's stash size can now be changed in the
launcher. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **Raid summary stuck over the lobby (#567, PR #568, thanks spacedork_ for the report):** the summary panel could
  stay on the lobby screen and block every click, and Esc did nothing. The mod's text panels never take clicks now,
  and Esc closes the summary.
- **Stash size after a recovery (#565, PR #566, thanks spacedork_):** a save recovered by build 45 fell back to 15
  stash rows. It now gets back the rows its items need, by itself, the first time the launcher lists it.
- **Contract progress on extraction (#361, PR #569):** an extraction whose character was already gone (a pod or a
  ship hand-off) could skip the step that pays out finished contracts. It no longer does.

### Changes

- **Change a save's stash size (#565, PR #566):** **Give items, cash or levels** has a **Stash rows** box: 10 to 25,
  never below the rows your items use. It applies the next time you play that save.
- **Summary on the game's end screen (#485, PR #570):** the raid summary (kills by kind, crew, loot, contract events)
  and how you died are added to the game's own end-of-raid screen. When that works, the separate panels stay away;
  if the end screen can't be found, they show as before. Features > End screen turns it off.
- **A full crew (#359, #386, PR #571):** with every crew slot filled, the crew menu now says where to dismiss someone
  or keep them home, and the launcher's crew gear dialog has a **Comes on raids** box per crewmate.

## Public test, 27 Nov 2026, build 45 (`public-test-20261127.45`)

More meds on marauders, and two ways back from a lost or damaged save. On build 1 of 17 Nov or later, the launcher's
orange **!** installs this one for you, keeping your saves.

### Fixes
- **Saves shown as DAMAGED (#555, PR #562):** a save whose small `meta.json` was lost was called damaged even though
  the game itself was fine; the launcher now rebuilds it. When the save's game data is what broke, **Undo last raid**
  now restores the copy taken when your last raid started (the broken file is kept as `state.damaged.json`). Tested
  with damaged test saves; not on a player's save.

### Changes
- **More healing items on marauder bodies (#558, PR #560):** every rival body carries 1-3 meds (it was 0-2), and a
  guard without a bag has a better chance of a med in their pocket. Not tested in game.
- **Set your level and trader XP in the launcher (#561, PR #563):** the **Give items, cash or levels** dialog can put
  back your player level (after you've reached the main menu once on this build; raw XP before that) and each trader's
  XP, with **MAX** for all traders. The trader order is a best guess and not tested in game yet: tell us on Discord if
  the wrong trader goes up.

## Public test, 27 Nov 2026, build 44 (`public-test-20261127.44`)

No more long freezes from the inventory check. On build 1 of 17 Nov or later, the launcher's orange **!** installs this
one for you, keeping your saves.

### Fixes
- **Freezes of up to a second in the lobby and after moving items (#336, PR #552):** the check that clears stuck
  inventory cells read every cell of the stash and your gear in one frame. It now does a little each frame. Tested in
  the lobby: at most 4 ms a frame (players' logs showed up to 987 ms). Not tested: a stuck cell actually being cleared.

## Public test, 26 Nov 2026, build 43 (`public-test-20261126.43`)

Fewer hitches in space raids. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Fixes
- **Freeze just after a space raid appears (#336, PR #550):** a 0.3 to 7 second freeze a couple of seconds after the
  loading screen lifted, every space raid (longest when you start a raid soon after the game opens). The rival crews'
  setup now finishes under the loading screen, so it can stay up a few seconds longer. Tested in game: the setup ran
  before the screen lifted, and frames afterwards stayed under 40 ms.
- **Hitches inside stations (#336, PR #550):** guards picking new places to walk to made a 150-220 ms hitch every few
  seconds; that work now has a budget. Not tested inside a station.
- **Small hitches when pressing F, R, K or J (#336, PR #550):** a slow look-up of your controller on each press is now
  kept.

## Public test, 26 Nov 2026, build 42 (`public-test-20261126.42`)

Boarders wait while you fly the ship, and the log says who downed a crewmate. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Fixes
- **Boarders and the helm (#473, PR #548):** a boarding crew sent at you holds where it came in while you fly the ship,
  still fighting any bot it sees, and comes for you once you leave the helm. The boarders the report showed standing on
  the cockpit were on a walkable patch of its roof, which build 39 already keeps them from arriving on. Tested: boarders
  behave as before while you're on foot; the hold while flying was **not** tested in game.
- **Who downed a crewmate (#537, PR #547):** when one of your crew goes down, the log names the bots that were fighting
  them, nearest first, or says nobody was (the player, a turret, a fall or a hazard), so reports like "Odette died out
  of nowhere" can be traced.

## Public test, 26 Nov 2026, build 41 (`public-test-20261126.41`)

**The crash in the lobby after a raid is fixed.** On build 1 of 17 Nov or later, the launcher's orange **!** installs this
one for you, keeping your saves.

### Fixes
- **Crash in the lobby after a raid (#499, PR #545):** 7 to 75 seconds after landing back in the lobby, often while you
  pressed START RAID, the game could crash. The raid summary panel was made with the lobby's menu widget in the place of
  your player, which crashed the engine's clean-up of unused objects. Found by reproducing it in game (it crashed every
  time) and switching parts of the mod off one at a time. Tested: three raids back to back and no crash, with the
  summary shown as before.

## Public test, 26 Nov 2026, build 40 (`public-test-20261126.40`)

The stutter every few seconds in space raids is gone, you can swap key cards, and the launcher finds items by the
names you know. Played in game before release: a Space_Delta raid with 13 bots ran with no frame over 100 ms. On build
1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Fixes
- **Stutter every few seconds in space raids (#521, PR #539):** a ~140 ms hitch every 5 s, there since build 38. The
  turret damage fix looked up all ten turret kinds every 5 s, and a lookup of one that isn't loaded is slow. Tested:
  no frame over 100 ms in a space raid, where before every 10 s had one or two.
- **Key cards (#536, PR #540):** you can take your card out of the slot to put another crew's card in, and carry as many
  looted cards as you like. Your own card only comes back by itself if it's gone for 10 s and you carry no other card.
- **Give items by name (#538, PR #541):** the launcher's give-items list shows and searches the in-game names (Hard Hat,
  Mk4, Mk4 Short) next to the game's row names.
- **Co-op join that never connects (#532, PR #542):** a join to a host that isn't answering is cancelled after 20 s,
  instead of leaving the menu empty for about 3 minutes.
- **Smoother lobby (PR #543):** the inventory check reads the mouse 20 times a second instead of every frame, and the
  lobby stops searching for the login screen every 2 s.

### Known issues
- **Crash in the lobby after a raid (#499):** still open. It's a garbage-collection crash on a freed widget or
  inventory object; the investigation is narrowed down but not fixed.

## Public test, 25 Nov 2026, build 39 (`public-test-20261125.39`)

A frame-time pass over the whole mod: less work every frame, every shot and on timers, so fewer hitches in fights,
in space and in the lobby. Plus a crash fix and crew mates who stop shooting when the fight is over. On build 1 of
17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Fixes
- **Crash boarding or meeting the Red Baron's strike frigate (#522, PR #523):** the fatal "Could not find SuperStruct
  FrigateInside_Strike_C" error. The frigate interiors other ships build on are now loaded in the lobby.
- **Crew mate stuck firing after a fight (#518, PR #534):** when a fight ends (the boarders are dead, they're called
  back to you, they rejoin you), your crew now let go of the trigger.

### Fewer hitches (#336, #521)
- **Bots (PR #530):** soldiers animate 30 times a second near you and 15 far away (was 60 to 120), and their aim
  is kept up 20 times a second while fighting.
- **Gunfire (PRs #525, #527):** each shot does less work: one hook instead of two, a gun's sound range worked out
  once, at most one gunshot noise per shooter every 0.2 s, and the launcher hook no longer searches the game per round.
- **Timers that kept searching the whole game (PR #526):** the minimap's space gate search (a ~75 ms hitch every 20 s
  on some maps), the debug menu (~0.8 s when it opened), bullet-hole materials, the key card guard.
- **Space raids (PR #524):** six rival-crew steps run once a second instead of twice, and a slow rivals update now
  logs which step it was, to track down the remaining hitch every ~5 s.
- **Bullet holes (PR #529), cover (PR #533):** impacts are checked every 0.1 s only while shots are landing; cover
  baking takes half the time per frame, skips frames that are already slow, and saves in batches.
- **Lobby (PR #528):** the stash tools read their buttons and search box 4 times a second instead of every frame,
  and the inventory check after you move items runs at most once a second.
- **Under the hood (PRs #531, #533):** fewer system calls in the native object checks (pvepatch.dll rebuilt); bot
  damage and the women's body meshes keep class names instead of building them every frame.

## Public test, 25 Nov 2026, build 38 (`public-test-20261125.38`)

sp0rrk's launcher, recoil, blowtorch and ship turret work, smoother lobbies and space raids, and the launcher and game
settings under one name. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping
your saves.

### Changes
- **Launchers (PRs #508, #511, thanks sp0rrk):** a China Lake round that bursts on a bot is a kill unless it's armoured (the
  Mini Thumper leaves it at about 10 %), and the round's fire patch is now a quick flash instead of 2 s of burning.
- **Recoil as the weapon data says (#371, PR #503, thanks sp0rrk):** the game's own recoil at the defaults, with each
  fix a setting, and shotgun impact sounds no longer cut off the shot's boom.
- **Blowtorch (PRs #407, #444, #512, thanks sp0rrk):** it now burns the bolted doors on the merchant ship and in the colony
  cruiser vault, and stops losing burn time between bursts.
- **Ship turrets (PRs #379, #513, thanks sp0rrk):** turret shots land their full damage and hit where the reticle is.
  **The Rustbucket's boost is now held Shift** (Space is the game's ship-up key), and the sky no longer shows through
  seams in interiors.
- **Settings under one name (PR #500):** the launcher's **PVE SETTINGS**, **PVE > SETTINGS** in the lobby and F10 are the
  same settings. F10 has a new **Raid** tab (raid length, space gate, share of women), and Raid and Features are the
  first tabs.
- **Crew orders (#391, PR #507):** **H** in a raid tells your crew to hold where they are; H again and they follow.
- **No freeze at the start of your first space raid (#336, PR #502):** the rivals' looks now load in the lobby.
- **Fewer hitches (#336, PR #501):** in the lobby (the inventory check runs after you move items, not every second) and
  near mines.
- **Under the hood (PRs #504, #505, #506, #510, #515):** shared code for the mod's panels, the controller, inventory and
  config files; the minimap's floor plan files split out; the mine prompt made only when needed.

### Known issues
- **Crash in the lobby after a raid (#499):** 10 to 75 s after landing back in the lobby, after a death or an
  extraction, the game can crash; an extraction can then count as a death. The cause is narrowed to a panel the mod
  makes; not fixed yet.

## Public test, 25 Nov 2026, build 37 (`public-test-20261125.37`)

Launchers that no longer blow up in your hands, longer-lasting tools, smoother fights, and another Linux fix. On build 1
of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes
- **40mm rounds no longer explode in your hands (#360, PR #494, thanks Skooma Dealer):** offline, every projectile gun
  fired a hidden second round from the same spot and the two blew each other up, and the real round could hit the gun
  or you on the way out. Now one round leaves the barrel and ignores whoever fired it.
- **Blowtorch and extinguisher last three times as long (#438, PR #493).**
- **Pity (#417, PR #495):** now and then a soldier who has you dead to rights holds fire for a few seconds, more often
  when you're below half health. F7/F8 in the debug keys.
- **Smoother fights (#336, PR #497):** bots' aim tracking reads their movement natively instead of through Lua, which
  was behind most of the once-a-second hitches in big fights.
- **Linux (#161, PR #496, thanks Pöhlbert):** the game now starts from its own folder under Proton, and if Proton has
  its own `steamclient64.dll` the launcher uses it for the session (and puts the game's back afterwards). Write `off` in
  `config/linux_steamclient.txt` to skip that. Launch logs now say which Steam DLLs were found.

## Public test, 25 Nov 2026, build 36 (`public-test-20261125.36`)

New raid conditions on foot, CE commandos in Capital Ships, and what you brought home in the raid summary. On build 1
of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes
- **Four on-foot raid conditions (#419, PR #490):** Lockdown (more, steadier guards, better body loot), Prison riot (a
  crowd of poorly armed, aggressive guards and prisoners), Wandering squads (rival crews raiding the stations on
  foot) and Scavenger's luck (few guards, double loot). Pick them in the lobby's REGION picker.
- **Capital Ships condition: CE commandos (#398, PR #491):** most crews on capital ships are now Central Powers
  commandos in full Panzer kit with StG 44s and MG42s, capital ships turn up four times as often, and the raid goes to
  a map with the downed Capital Ship. Thanks spacedork_ and AcidBase.
- **Raid summary: loot (#390, PR #489):** "Brought out: N items worth ~$X" with your three best new finds, or what you
  lost on a death.

## Public test, 25 Nov 2026, build 35 (`public-test-20261125.35`)

A PvE tab in the lobby and locked doors on the minimap. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Changes
- **PVE tab in the lobby's top bar (#388, PR #487):** click PVE, then CREW, AI or DEBUG, to open the same menus as
  F11, F10 and F9 without the function keys.
- **Locked doors on the minimap (#326, PR #486):** a red lock at each locked door where you are, gone once it's
  unlocked or open. Features tab: "MAP_DOORS".

## Public test, 25 Nov 2026, build 34 (`public-test-20261125.34`)

Give your crew your own gear, see how a raid went, and a few hints for new players. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Changes
- **Crew gear (#418, PR #483):** the launcher's new **Crew gear** button gives a hired crewmate a gun, helmet, armour
  and bag from your stash. They keep it across raids and lose it if they die; setting a slot back to "Their own kit"
  returns the item to your stash. Thanks Voodoo, spacedork_, Skooma Dealer and Lilly for asking.
- **Raid summary (#390, PR #482):** back in the lobby after a raid, a panel shows how it ended, the map and time, your
  kills by kind, which crew came and who fell, and contract events. Features tab: "RAID_SUMMARY".
- **First-use hints (#389, PR #481):** a short line the first time you reach the lobby, go on foot, take the helm, find
  a station mine and bring crew; each shows once per save. Features tab: "HINTS".

## Public test, 25 Nov 2026, build 33 (`public-test-20261125.33`)

Recoil that really goes to zero, boarders that don't land on your cockpit, a crew health readout and a field of view
setting. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes
- **Recoil settings now cover the whole kick (#453, PR #479):** the game adds the muzzle's and stock's recoil on top of
  the gun's own, and the mod only scaled the gun's part; horizontal recoil wasn't scaled at all. Both are fixed, so
  "Recoil while aiming" at 0 is really none. Thanks Voodoo for testing it at 0.
- **The game console is on ` again, not F10 (PR #478):** F10 opened the console as well as the AI settings.
- **Boarders no longer land on your cockpit (#473, PR #475).** Thanks Skooma Dealer.
- **Crew health readout (#391, PR #476):** your crewmates' health on screen in a raid. Features tab: "CREW_HUD".
- **Field of view (#328, PR #477):** Features tab: a field of view (0 = the game's) and how much aiming zooms in.

## Public test, 25 Nov 2026, build 32 (`public-test-20261125.32`)

Get to a station in one click, get past stuck Zero to Hero steps, and a tidier stash sort. On build 1 of 17 Nov or
later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes
- **Quick deploy (#459, PR #470):** F9 > "Quick deploy to the nearest station" puts you at a walkable entrance of the
  station nearest your ship, after a short fade. Use it on foot aboard your ship, not at the helm; your ship stays
  where you left it.
- **Skip a stuck Zero to Hero step (#440, PR #471):** F9 > "Skip Zero to Hero step" completes the current step through
  the game's own mission event, so its rewards pay as usual. Hold steps finish over a few seconds; Inspect steps can't
  be skipped yet.
- **Stash SORT fades to black (#468, PR #469)** with "Sorting..." while items move, instead of showing them jump around.
  Features tab: "SORT_FADE". Thanks to the player who suggested it.

## Public test, 25 Nov 2026, build 31 (`public-test-20261125.31`)

Buy a ready-made kit from the launcher, get into fights sooner, and the trader screen shows what it sells. On build 1 of
17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes
- **Kits in the launcher (#385, PR #462):** the new **Kits** button buys a ready-made kit into your stash before you
  play (Budget SMG, Rifleman, Shotgunner, Heavy / LMG, Medic), at a little above the gear's value. Equip it in LOADOUT.
- **Busy start (#459, PR #461):** rival crews arrive within seconds, the first ship battle comes sooner, and one crew
  comes for you after 15 s of flying. On by default; F10 > Features turns it off. F10 > Rival ships also sets your
  ship's speed, boost and boost cooldown.
- **Traders show everything they sell (#463, PR #465):** build 29 added more than the trader screen's fixed grid can
  show, so much of it never appeared. Each trader now adds its most wanted guns, armour and helmets, cut to what
  fits. A scroll bar for the full list is #464.
- **Lobby news (#458, PR #460):** the news panel shows this build's highlights and the mod's keys instead of the live
  game's welcome and a video that can't load.

## Public test, 24 Nov 2026, build 30 (`public-test-20261124.30`)

Fixes from playtesting build 29. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Changes
- **K and J work on worn gear (#451, #452, PR #456):** K equips a helmet, armour, bag or gun from your stash or bags
  into its empty slot, and moves worn gear out again; J discards worn gear too.
- **K in ammo crates and on ammo boxes (#447, #448, PR #456):** K now takes from crates the way Ctrl+click does and
  finds hovered ammo boxes; each K is logged, so tell us if one still won't move.
- **The key list closes with F9 or Esc (#450, PR #454);** before, it stayed on screen until a restart.
- **"Keep contract progress when you die" can be turned on (#449, PR #454).**
- **Recoil while aiming down sights has its own slider (#453, PR #455):** F10 > Recoil. Hip fire is unchanged; try
  0.6-0.8 if aiming kicks too hard, and tell us how it feels.

## Public test, 24 Nov 2026, build 29 (`public-test-20261124.29`)

Traders sell far more, contracts feel less empty, the mod's keys move off the game's voice lines, and a long list of
fixes from your reports. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping
your saves.

### Keys changed
- **F10 is AI settings (was F3), F11 is your crew (was F6). F1-F8 are the game's voice lines again (PR #433)**, so NPCs
  hear them and a mod key no longer plays a line. Your body (woman or man, was F2) is a button in the **F9** menu, and
  so is a new **Key list** of the mod's keys (#389, PR #427).

### Traders and contracts
- **Traders sell most guns, armour, helmets and bags (#384, PR #445):** each faction now adds 26-38 items by level 10
  (it was 7-10), unlocked by faction level, with LMGs and battle rifles from level 7 and ammo with its first gun. Heavy
  variants, Full Panzer/Sherman and boss gear stay loot. Features tab: "Traders sell more gear" and "Trader prices (%)".
  Thanks Voodoo, spacedork_ and HeartCoded for the lists.
- **A fresh contract board each time you start the game, and on new saves (#333, PR #442).**
- **Destroy contracts and Zero to Hero steps now count** when you destroy their mine or turret; a "Hold F to inspect"
  hint, and destroy targets on the minimap (#333, PR #443).
- **Keep contract progress when you die (#361, PR #441):** a Features switch, off by default (untested).

### Fixes
- **Stutter after looting heavy armour or swapping bags (#369, PR #423):** an inventory check ran every second all
  raid; it now runs only while a menu is open. Thanks Walmarx and spacedork_ for the reports.
- **Bots:** more near misses on first sight and on the move, and Chads rush your reloads for 2 s, not 4 (PR #420);
  no flamethrowers in bot kits and double barrels reload after 2 shots (#413, PRs #422, #436); a docked ship's watch
  keeps it when its raiders die, so ships aren't left free to take (#429, PR #431).
- **Stolen ships: their crew carry the key card,** so you can loot several (#410, PR #426).
- **Crew missing on the first raid** if your cash couldn't be read yet (#411, PR #425).
- **Death screen** shows the total damage taken, not just the last three hits (#412, PR #424).
- **Blowtorch:** about 90 fuel for a whole vault, and more lock types burn (#374, PR #421).
- **Recoil** scales with each gun's fire rate, so SMGs kick less (#371, PR #428).
- **Sent back to your ship mid-breach** (#365, PR #432).
- **Bags and containers showing empty on a big stash** (#370, PR #437).

## Public test, 23 Nov 2026, build 28 (`public-test-20261123.28`)

A likely fix for Linux PLAY stopping on an error box, and launcher dialogs that wouldn't open on Linux. On build 1 of
17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Linux: PLAY ran the game with the wrong arguments (#161, PR #404, thanks Pöhlbert for the logs):** when Steam's
  command reached the launch option twice, the mod started the game with Steam's own wrapper as its arguments and the
  game stopped on an error box. It now runs only the last command, and says so in `backend/linux_launch.log`. Check
  that the launch option has `%command%` only once.
- **Linux: SETTINGS and NEW SAVE didn't open (#161, PR #404):** the launcher's dialogs could hang on Wayland/KDE.
- **Better reports (#161, PR #404):** the game's UE4SS log is kept as `backend/last_game.log` after a failed start
  on Linux; launcher errors go to `backend/launcher_errors.log`; the report zip includes both Linux logs.
- **Blowtorch on vault locks (#374, PR #405):** the torch now considers every lock on the map, not just the first 24,
  so the door in front of you is no longer left out on maps with many locked doors. Not yet confirmed in game.

## Public test, 23 Nov 2026, build 27 (`public-test-20261123.27`)

For Linux players helping us get it running under Proton. Nothing changes on Windows. On build 1 of 17 Nov or later,
the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Linux: a launch log for reports (#161, PR #402, thanks Pöhlbert for testing):** every PLAY now writes
  `backend/linux_launch.log`: Steam's command, the one the mod ran, Proton's and the game's own output and the exit
  code. If PLAY fails (for example "unable to load library steamclient64.dll"), please send that file, and for more
  detail `~/steam-1789480.log` after adding `PROTON_LOG=1 ` in front of the launch option.

## Public test, 23 Nov 2026, build 26 (`public-test-20261123.26`)

A simpler Linux install, and Undo last raid now brings back crewmates who died in that raid. On build 1 of 17 Nov or
later, the launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **Crewmates gone forever after Undo last raid (PR #397, thanks spacedork_ for the report):** the crew was kept apart
  from your save, so Undo rolled back the stash but not the crew, and every save shared one crew. Each save now keeps
  its own crew, and Undo last raid brings back the crewmates lost in that raid. Saves from before this keep the crew
  you have now.

### Changes

- **Linux / Steam Deck: one small download (PR #399, thanks Pöhlbert for testing):** download only the installer zip,
  unzip it and run `sh linux/install.sh`: it downloads the rest (every file checked), finds the game and prints the
  Steam launch option. Downloading by hand still works: extract every zip, the `-deps-` ones too, into one folder.
  Still not working under Proton for everyone yet (#161): reports with a Proton log are very welcome.

## Public test, 23 Nov 2026, build 25 (`public-test-20261123.25`)

Station turrets no longer shred your ship and escape pods in seconds, quitting a raid keeps its XP and contract
progress, and two more guards against the stash being copied after a space-gate extraction. Also a sturdier save
file, smoother lobby and a tidier launcher SETTINGS page. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Fixes

- **Stash doubled after a space-gate extraction (#370, PRs #373 and #392, thanks KillSwitch for the save):** the game
  wrote the stash's container contents again under new item ids, and bags showed empty in the lobby. Exact copies are
  refused and cleaned up at start-up (nothing real is removed: the oldest copy stays), and the first save after a raid
  no longer stores new items in bags that never left the stash. Why the game does it is still being looked into.
- **Station turrets far too accurate (#364, PR #393):** flak nodes aimed with only 3 degrees of error. They now miss
  by up to 7 degrees against ships and 14 against pods.
- **Contract progress lost on quitting (#361, PR #394, thanks spacedork_ for the report):** QUIT GAME in a raid now
  ends the raid the game's own way first, so XP and contract progress are recorded before the game closes. Gear works
  as before. Alt+F4 and crashes still lose the raid's progress.
- **Save file safety (PR #376):** the save is flushed to disk before it replaces the old one, a copy of the previous
  save is kept and loaded if the save won't read, and the stand-in's log no longer grows forever.
- **Native DLL audit (PRs #375, #380):** bounded strings and checked allocations in pvenet and pvepatch; an allocation
  failure could have crashed the game.

### Changes

- **Smoother lobby (PRs #377, #381):** the lobby stopped searching for the stash grid and your character every few
  seconds, and some unsafe checks in the minimap and rival crews were fixed. Internal clean-up of the mod's modules.
- **Launcher SETTINGS page (PR #382):** options for every save and the app moved to SETTINGS, raid conditions is a
  clear control, "Undo last raid" says why it's greyed out, and the panel fits at 150 % display scaling.
- **For developers (PR #378):** Python lint (ruff) in CI.

## Public test, 22 Nov 2026, build 24 (`public-test-20261122.24`)

Station guards fight again: in build 23 a fault in the mod left soldiers and guards standing still. Also smoother
menus and raids, bots that reload and heal behind cover, and a Red Baron who gets likelier the longer you go without
him (off unless you turn it up). On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for
you, keeping your saves.

### Fixes

- **Guards and soldiers frozen (#358, PR #362, thanks Taki for the report zip):** soldiers and station guards stopped
  moving and fighting, and rival crews ignored them. One guard whose health read back wrong stopped the mod from
  taking over every guard at that station. Fixed.
- **Smoother lobby and raids (#336, PR #362):** the new frame-time lines in testers' logs showed the lobby searching
  every object in the game on every frame, and raids doing two smaller searches over and over. They now look once and
  remember.

### Changes

- **Bots reload and heal behind cover (#314, PR #357):** a bot low on ammo takes cover to reload, and a hurt one
  heals behind cover once. Cocky bots push you while you reload or heal. F3 > Cover.
- **The Red Baron gets likelier (#322, PR #355):** each raid without him can raise his chance, up to a cap, kept per
  save. Off by default: F3 > Rival ships > Baron rise per raid (0.05 is a good start).

## Public test, 22 Nov 2026, build 23 (`public-test-20261121.23`)

Set the game up before you launch: the launcher's new **SETTINGS** page has every F3 setting, difficulty levels and
presets you can save and share, plus switches to turn the newer features off. Also: loot amounts, gunshots that carry
by calibre, cowards who beg, impostor Barons, and a minimap that recovers instead of going blank. All new and lightly
tested: tell us how it behaves. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Changes

- **Settings before a raid (#324, PR #346):** the launcher's **SETTINGS** button shows every F3 setting by tab, with
  the difficulty levels (Easy to Very Hard) and **My presets**: save a setup, export it to a file to share, import a
  friend's. Changes are saved as you make them and the game reads them when it starts; F3 still changes things live.
  The page fills in after the game has started once with this build.
- **Feature switches (#324, PR #347):** a Features tab (F3 and SETTINGS) turns the death screen, the lore lines, the
  minimap markers and the frame-time log line on or off.
- **Loot amounts (#325, PR #344):** F3 > Loot sets floor loot and loot on bodies, from none to three times the usual.
  Container loot is the game's own and stays as it is.
- **Gunshots carry by calibre (#317, PR #348):** bots hear pistols from less far than rifles, and machine guns from
  furthest; a suppressed gun is much quieter. F3 > Senses has both (calibre effect 0 = as before).
- **Cowards beg, Chads taunt (#316, PR #353):** a badly hurt Rat, Coward or Timmy sometimes drops the fight, calls
  for help and then runs; shoot it and it fights again. Cocky bots taunt after a kill or a hit on you. F3 >
  Personalities sets both chances (0 = off).
- **Red Baron impostors (#319, PR #349):** in some raids a rival captain wears the Baron's cap and coat and calls
  himself the Red Baron. He isn't, and fights like any captain. Never in a raid with the real Baron. F3 > Rival ships.
- **Tap the gate twice (#332, PR #352):** pilots say you tap the gate plate twice on the way out. Press boost twice
  in the last seconds before your ship enters the gate and something turns up in your gift box. Once is rude; three
  times is greedy. F3 > Effects turns it off.
- **README (PR #351):** the features of the last few builds, and why a report after a stuttery raid helps.

### Fixes

- **Blank minimap (#334, PR #350):** the minimap could stay a dark empty panel for a whole raid: one failing step
  stopped it every frame. Errors are now logged once and skipped, the panel stays hidden until it has something to
  show, and if it stops updating it rebuilds itself (and the log says why).

## Public test, 21 Nov 2026, build 22 (`public-test-20261121.22`)

A death screen that tells you who got you, markers on the minimap for your kills, drops and crew, and station guards
who break and run when their leader falls. All three are new and lightly tested: tell us how they behave. On build 1
of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Death screen (#331, PR #341, from a Discord suggestion):** when you die, a panel shows for 10 s: who killed you
  (a rival's name and crew, or a station guard), with which gun, from how far, your last three hits, and roughly how
  much damage you did to them. The same line goes into the log. It's worked out from who was shooting when you were
  hit, so in a crowded fight it can name the wrong shooter.
- **Minimap markers (#326, PR #342):** a grey X where bots you killed fell, a bag where you dropped something with J,
  and blue dots for your crewmates, on the small map and the overview. Toggles in minimap.lua's settings.
- **Guards run when their leader dies (#313, PR #340):** each station's guards have a leader (the boss, if there is
  one). Kill the leader and the rest stop fighting, hold fire and fall back for 25-40 s, unless you get right on top
  of them. F3 > How many sets the time (0 turns it off) and how close is too close.

## Public test, 21 Nov 2026, build 21 (`public-test-20261121.21`)

A ship you take from a rival crew now comes with its key card, lore on the loading screen and the minimap, and a lot
more detail in the log for the "NOT ENOUGH SPACE" and stutter reports. If you've hit either, please press **REPORT**
in the launcher after that raid and post the zip: it's what we need to fix them. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **A taken ship's key card (#311, PR #312, thanks spacedork_ for the report):** nobody on a rival ship carried its
  key card, so after taking one (a capital ship, in the report) a station airlock shut you out once you stepped off.
  Taking the helm now swaps your old card for the taken ship's.
- **Gate countdown search capped (#336, PR #338):** on a raid without the space gate's HUD countdown, the mod kept
  searching every text on screen for it every 3 s, all raid long. It now gives up after a minute.

### Changes

- **Lore in raids (#272, PR #309):** a line of the world's lore under the raid loading screen's bar, and the first time
  you reach a station or ship in a raid, a line about it on the minimap for a few seconds. Lines from
  `docs/lore/loading_lines.md`; the ones based on fan theory are left out for now.
- **Co-op guide (PR #337):** the README now has the host and join steps, and `docs/COOP.md` has a quick start and is
  up to date (the joiner comes aboard the host's ship).

### For the open reports

- **"NOT ENOUGH SPACE", ghost items, items that vanish (#308, #307, PR #310, thanks KillSwitch, spacedork_ and Lilly
  for the reports and clips):** not fixed yet. When the game refuses a pickup, the log now records what your
  inventory held (items per container, duplicate items, loot copies, solo or co-op host). A report zip from a raid
  where it happened tells us where the ghost item is.
- **Stutter in long raids (#336, #295, PR #338):** every 10 s the log now records the worst frame, how many frames
  went over 50/100/200 ms, and which part of the mod took the time. A report zip from a raid that stuttered shows
  what it was.

## Public test, 21 Nov 2026, build 20 (`public-test-20261121.20`)

A kinder defuse board (a cleared start and one slip forgiven, with a new look), and dismissing a crewmate no longer
pushes the recruit you wanted out of the hire list. On build 1 of 17 Nov or later, the launcher's orange **!** installs
this one for you, keeping your saves.

### Changes

- **Dismissed crew leave for good (#303, PR #304, thanks acidbase for the report):** dismissing a crewmate to make room
  put them back at the top of the hire list and pushed out the newest recruit, usually the one you were making room
  for. A dismissed crewmate is now gone for good, like one who dies, and the hire list stays as it was.
- **A kinder defuse board (#197, PR #301):** every board now opens with a cleared area to start from, so there's no
  blind first click, and the first charge you set off is caught instead of ending it (the next one still blows). The
  board has a new look too: a time bar that turns red, raised cells, and numbers on their classic colours.

## Public test, 21 Nov 2026, build 19 (`public-test-20261121.19`)

Fullscreen that stays fullscreen, and the game's Settings on the title screen and in the lobby. On build 1 of 17 Nov
or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **Window mode sticks (#292, PR #294):** loading into a raid put the game back into a small window, and fullscreen
  picked in Settings reverted. The launcher used to force the window with `-windowed`, which the game re-applies on
  every map load. It now sets the window in the game's own video settings instead, once (on the first launch after a
  change of the launcher's "Borderless fullscreen" box). After that, whatever you pick in the game's Settings
  (Fullscreen, Borderless, Windowed, resolution) stays, across raids and launches. The "Borderless fullscreen" box now
  works too: the game used to overwrite it from its own settings.
- **Settings outside a raid (#293, PR #296):** the game's Settings (video, audio, gameplay, controls) could only be
  opened from the Esc menu in a raid. There's now a **SETTINGS** button on the title screen (after EXIT and PLAY) and a
  **SETTINGS** tab in the lobby's top bar (before QUIT). The lobby tabs are a little narrower so all seven fit.
- **A log error at lobby start (#297, PR #298):** the mod asked a lobby widget whether it was the local player, which
  only a player controller can answer. Nothing broke, but it logged a native error each session.

## Public test, 20 Nov 2026, build 18 (`public-test-20261120.18`)

Repair your ship with the blowtorch, take nuclear mines home to the hold, find survivors (and loot) in wrecked ships,
and a hidden Blood Raider outfit. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you,
keeping your saves.

### Changes

- **One small download to install (PR #287):** new players on Windows download just
  `MaraudersOffline-20261120.18-installer.zip` (a few KB): its `Install.bat` downloads this build and every part it
  needs from GitHub, checks each file, and installs them, then sets up as usual. The other zips are still there for
  Linux and for installing by hand.
- **README (PR #288):** how to install and update now, this week's features, the controls for mines and repairs (also in
  the launcher's CONTROLS), and the issues still open.
- **Blood Raider outfit (#228, #230, PR #271):** the game files hold one outfit that no menu lists, a bloodied Raider
  suit that goes with the free Nomad Blood Head. **F9 in the lobby > Hidden outfit** now cycles the brown coat, the black
  coat and the Blood Raider; it shows in raids too, and picking any look in Appearance takes it off. The same search
  found no Ranger, Early Access or pre-order skins in the game files (#231).
- **Wrecks aren't empty any more (#251, PR #275):** a rival ship shot down now holds the crew who went down with it, as
  corpses you can loot, and half the time one or two of them survived, hurt, and fight you when you board.
- **Nuclear mines go in the hold (#197, PR #276):** at the helm by a nuclear mine, **R** takes it aboard (no ToolKit
  needed). On foot in the hold, **F** with a ToolKit opens the nuclear board: win for its parts and the nuclear material
  (gift box); lose and it goes off in the hold, killing you and wrecking your ship. Small mines are still defused in
  place from the helm.
- **Your gunner on a ship you took (#70, PR #279):** after you took a rival's ship, your crew gunner found no turrets
  on it ("mans 0 turrets"). They now man its turrets.
- **Repair your ship with the blowtorch (#70, PR #282):** a ship shot to 0 hull is disabled (its life support broken)
  and used to stay that way offline. Fire the **Blowtorch** at a part of your ship (the life-support pipe in the engine
  room, the helm gun, the engine): broken parts come back first, then the hull rises until the ship can fly, up to full.
  It uses the torch's charge. A rival wreck you board and take now needs the same repair before it flies. Its smoke
  and fire go out as the hull comes back (PR #284).
- **Co-op joiner's minimap shows the map (#214, PR #269):** after build 17's fix the joiner had tasks and directions but
  no floor plan. The plans that ship with the mod (your ship, the stations) now load for a joiner too.

### For contributors

- **README:** a "What's new compared to the original game" section (PR #267).
- **Lore (#272, PR #273):** `docs/lore/` has a lore bible, 36 in-world fragments, loading lines and contract briefings,
  for the proposal on showing more of Marauders' lore in game. Feedback welcome in #272.
- **Tools:** `tools/offline-audit/paknames.py` lists every packed file's path from the running game's memory, no pak key
  needed, and `approws.py` lists the appearance rows with their meshes (PR #271).
- **Releases without the pak key (PR #290):** where the women's meshes can't be made, the build takes them from the latest
  release, only if nothing that makes them changed since, every file checked against that release's checksums.
- **NOTES:** ship damage and repair, first look (#70, PR #281).
- **NOTES:** host and joiner extracting through the space gate together, tested (#214, PR #278).
- **NOTES:** through UE4SS, a game function's text return value is junk (`GetPlayerName()`, even `Concat_StrStr`). The
  "garbled co-op names" of #200 were that, not the game (PRs #268, #270).

## Public test, 20 Nov 2026, build 17 (`public-test-20261120.17`)

The co-op joiner gets a working minimap, women's outfits stop stretching to the floor, and fewer small hitches for
everyone. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **Co-op joiner's minimap (#214, PR #261):** a player who joined a co-op raid saw the minimap as an empty dark box. It
  now shows their tasks, the stations, and the way to the helm of the ship they're aboard. (No flying route to far
  stations for a joiner: the host's game doesn't send those to the joiner's.)
- **Fewer hitches (PR #260):** looking for mines to defuse scanned every object in the game every 20 seconds, on every map
  (a small stutter). Now it looks a few times at the start, then rarely, and not at all on maps without mines.
- **Women's hands (#35, PR #255):** the women's fingers were mangled whatever the outfit. The body reshape now fades out
  along the forearm, so the hands are exactly the men's and sit right on their finger bones (and on weapon grips).
- **Women's outfits stretching to the floor (#10, PR #263):** some women's bodies (Commando, Outlaw, Security, Space
  Pirate and the soldiers' one-piece outfits) pulled a strip of cloth down to the feet while moving, and dead boarders'
  legs fanned out into spikes. Making the women's meshes damaged part of their skin weights, tying those vertices to the
  root bone at the feet. The meshes are made again without that.
- **Updates bring the big files too (PR #257):** since build 15 the UE4SS library and the women's outfit meshes ship as
  separate dependency zips, and the launcher's update only took the main one. It now downloads the dependency parts that
  changed (checked against their checksums) and installs everything together, with a rollback if anything is missing.

## Public test, 20 Nov 2026, build 16 (`public-test-20261120.16`)

Nuclear mines can be defused, co-op joiners stop stuttering, and the Capital Ship gets its guards. On build 1 of 17 Nov
or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Defuse nuclear mines (#197, PR #256):** at the helm, within 30 m of a nuclear mine, with a **ToolKit**, press **R**:
  a bigger Minesweeper round (8x8, 12 charges, 120 s). Clear it and a fuse and high-grade powder go into your pocket, and
  the **nuclear material** goes to your gift box (claim it in the lobby). Fail and its blast reaches your ship at full
  strength: enough to disable a starter frigate. Towing one home to your hold comes later.

### Fixes

- **Co-op joiner stutter (#254, PR #258):** a player who joined a co-op raid had a hitch every second or two: a search
  for the raid's game state that only the host can finish ran twice a second for the whole raid. Now it stops. Thanks
  roomtempsalami for the report.
- **Guards on the Capital Ship (#187, #42, PR #253):** places you board with a pod and that have no dock (the Capital
  Ship on Space_Beta) weren't treated as stations, so they got no guards and the soldiers the game puts there were left
  idle or stuck. They now get the stations' guards, patrols and handling.

## Public test, 20 Nov 2026, build 15 (`public-test-20261120.15`)

Inventory cells that stayed "occupied" after you moved an item are freed again. On build 1 of 17 Nov or later, the
launcher's orange **!** installs this one for you, keeping your saves.

### Fixes

- **Inventory desync (#249, PR #250):** moving items could leave the cells they came from "occupied", so nothing fit
  there, and moving more could stack, duplicate or lose items. Each cell of the inventory grid points at the item
  covering it, and the game sometimes leaves a cell pointing at an item that has moved away or is gone. While your
  inventory or stash is open, those cells are now cleared about once a second. Thanks to H1tSc4n for the report.
- **Items lost in the hidden right pocket (#249, PR #250):** the game has a second pocket it never shows. The mod put
  ammo and mine-defusing loot there in some cases since build 10, where it was invisible and stuck. It no longer does,
  and anything already there is moved to your stash at launch.

## Public test, 20 Nov 2026, build 14 (`public-test-20261120.14`)

No more slabs of ground and girders floating in space by Rebel Base. On build 1 of 17 Nov or later, the launcher's
orange **!** installs this one for you, keeping your saves.

### Fixes

- **Floating slabs and girders (#9, PR #247):** Rebel Base's terrain (a big flat slab of ground) and some of its
  ceilings, bridges and walls that stick out past the station were drawn in open space from far away. They're now
  hidden from space like the rest of its interior, and show again when you're inside.

## Public test, 20 Nov 2026, build 13 (`public-test-20261120.13`)

One cause of stuck, stacked items found and fixed. On build 1 of 17 Nov or later, the launcher's orange **!** installs
this one for you, keeping your saves.

### Fixes

- **Ammo stacked on itself in your pocket (#239, PR #245):** going into a raid without a gun, you get a soldier's gun
  and its ammo in your left pocket. That ammo was laid into the pocket's four cells without checking what was there, but
  7.62, .30-06, 5.56 and 7.62x54R stacks are two cells wide: they landed on top of each other (and on anything else in
  that pocket), and extracting saved it that way. Ammo, the F9 ammo button and mine-defusing loot now only go where they
  fit, and the save repair at launch now sorts out pockets too. Stacked helmets and stash items (#239) are still being
  looked into.

## Public test, 20 Nov 2026, build 12 (`public-test-20261120.12`)

Defuse the small mines out in space, from your ship. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Changes

- **Defuse space mines (#197, PR #243):** at the helm, within 30 m of a small space mine, with a **ToolKit** on you,
  press **R**: the same Minesweeper round as the station mines. Clear it and the mine comes apart: a Fuse, gunpowder and
  chemicals go into your pockets. Hit a charge or run out of time and it goes off on your ship (500 hull damage, like
  flying into it). Nuclear mines come later.

### Fixes

- **Station mine defusing (#197, PR #243):** the "You need a ToolKit" prompt could show although you carried one, and
  the AP mine you get could land on top of another item in your pockets. Both fixed; leaving the helm with the board
  open now closes it.

## Public test, 20 Nov 2026, build 11 (`public-test-20261120.11`)

Saves with items stuck on top of each other are repaired. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Fixes

- **Items stacked on top of each other (#240, #239, PR #241):** some saves held two or more items in the same place:
  several helmets in the Head slot, or stash items lying on another item. The game shows only one, so the others were
  invisible: a discarded helmet came back as the next one, and moved items froze or vanished, even after a relaunch.
  At every launch the backend now keeps one item per gear slot (the one you saw) and moves the rest, and any
  overlapping stash items, to free stash space. A backup of the save is kept first. What stacks them in the first place
  is still being looked for (#239). Thanks no-portobello and roomtempsalami for the reports and saves.

## Public test, 20 Nov 2026, build 10 (`public-test-20261120.10`)

Defuse the mines inside stations. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for
you, keeping your saves.

### Changes

- **Defuse station mines (#197, PR #237):** the anti-personnel mines the stations place can now be defused. Stand next
  to one with a **ToolKit** and press **F**: a Minesweeper round (6x6, 6 charges, 75 seconds; the first click is always
  safe, and a Flag mode button marks charges). Clear it and the mine comes apart: an AP mine and gunpowder go into your
  pockets. Hit a charge or run out of time and it goes off. The ToolKit is kept either way; "Back away" leaves the mine
  armed. Mines out in space come later.

## Public test, 20 Nov 2026, build 9 (`public-test-20261120.9`)

The lobby stops flashing when you change gear, and two hidden outfits. On build 1 of 17 Nov or later, the launcher's
orange **!** installs this one for you, keeping your saves.

### Changes

- **No more flashing on LOADOUT (#233, PR #234):** putting gear on or taking it off made the menu's panels blink out
  and fade back in, and the hangar behind them dim. It came from the mod's own redress of your lobby character; that
  now happens without the fade. Thanks The Wang for the report and clip.
- **Two hidden outfits (#229, PR #235):** the game has two long-coat outfits (brown with a brass mask, black with a
  goggled mask) that its Appearance pages never list. **F9 > Hidden outfit** in the lobby puts one on; pick any look in
  Appearance to change back.
- **F9 menu fits the screen (PR #235):** with all its buttons it ran off the bottom of a 900 or 1080 px window. It now
  uses two columns.

## Public test, 20 Nov 2026, build 8 (`public-test-20261120.8`)

A crash fix and two minimap and crew fixes. On build 1 of 17 Nov or later, the launcher's orange **!** installs this
one for you, keeping your saves.

### Changes

- **Crash fix (#191, PR #222):** the game could close a moment after a turret in space was destroyed (seen after a
  moving flak turret died on Space_Charlie). Your gunner kept destroyed turrets on its list and read them after the
  game had freed them.
- **Minimap and the space gate (#223, PR #225):** with "Leave through a space gate" followed, the minimap stopped
  working once you left the helm. Its gate countdown also ignored the launcher's "Space gate" setting: on "instant" it
  counted down 4 minutes to a gate that was already there. It now follows the same time as the HUD.
- **Hired crew (#224, PR #226):** a hurt crewmate following you into a new place no longer cuts the crew's update short.

## Public test, 19 Nov 2026, build 7 (`public-test-20261118.7`)

Co-op on one ship, an unstuck button, civilians in their own clothes, and a crash fix. On build 1 of 17 Nov or later,
the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Co-op: one ship (#214):** a friend who joins your raid now comes aboard your ship, as one of your crew, instead
  of flying a ship of their own 330 m away. Their loading screen also clears as soon as they're in (it used to sit for
  up to 90 s). Flying, turrets, boarding and extracting together are still untested: tell us how it goes.
- **Unstuck (#198):** stuck in a wall or fell under the map? **F9 > Unstuck** puts you back where you last stood on
  solid ground, or on the nearest floor. Once every 30 seconds.
- **No collision (#198):** **F9 > No collision** walks through walls and flies (look up or down to climb or sink). A
  cheat like god mode, for getting out of trouble or exploring; it switches off at every map change.
- **Civilians dressed by trade (#196):** miners, prisoners and port workers no longer all wear the same green outfit:
  miners in mining gear, prisoners in prison suits, workers in colonist and work clothes, mixed within each group.
- **New save: gear and money apart (#204):** NEW SAVE has two boxes, "Start with lots of gear" and "Infinite money".
  Gear alone starts you with the usual 65,000 credits; infinite money alone starts you with the new-player kit.
- **Crash fix (#192):** boarding an Assault Scout (or another scout or dreadnought) could close the game with "Could
  not find SuperStruct". The ship's interior now loads its parent first.
- **The download comes in pieces (#213):** each file is under 9 MB. Updating through the launcher only needs the main
  zip; a new install extracts all of them into one folder.

### Missed in earlier notes

- **Launcher (build 6, #193):** "Raid conditions" no longer pushes the right-hand panel out of the window (#188).
- **Co-op joining (build 6, #194):** the fix that made joining work at all (#26).
- Release notes are now checked against every merged PR, so contributors' work gets its line and its thanks (#199).

## Public test, 19 Nov 2026, build 6 (`public-test-20261118.6`)

Co-op (early), a faster Rustbucket with a boost, and J and K in raids. On build 1 of 17 Nov or later, the launcher's
orange **!** installs this one for you, keeping your saves.

### Changes

- **Co-op, early (#201, #200):** play a raid with a friend. In the launcher, **CO-OP**: the host ticks "Host: friends
  can join my raids" and starts a raid as usual; the friend types the host's address and presses **JOIN**. Each of you
  plays from your own save and flies your own ship. Across the internet you need a shared network:
  [docs/COOP.md](docs/COOP.md) walks through it with ZeroTier and has a setup script for Windows and Linux (#202). Only
  tested with two copies on one PC so far: tell us how it goes.
- **Rustbucket (#207):** a quarter faster, and quicker to get up to speed. **Space** at the helm of any ship boosts it
  to nearly twice its top speed for 4 seconds, then needs 12 seconds to recharge, like the drop pod.
- **J and K in a raid (#209):** with a crate or body open, **K** moves the item under the mouse between your gear and
  the container, and **J** drops your item on the floor.
- **Crew helmets (#195):** recruits no longer keep turning up in the Red Baron's cap (Rosco and his whole bloodline).
  Recruits and crew already wearing one get a fitting helmet of the same grade.

### Missed in earlier notes

- **Shotgun throw** (build 1 of 18 Nov, #154, thanks sp0rrk): a shotgun volley throws the bots it hits, harder the more
  pellets land and the closer you are; the sawed-off and the Terminator throw furthest.
- Thanks to sp0rrk for the space gate timer, bullet holes, space explosions, the blowtorch, unlimited stamina in god mode
  and the salvage purge fix in build 4 (#170, #173, #176, #179, #181, #182).

## Public test, 19 Nov 2026, build 5 (`public-test-20261118.5`)

A minefield. On build 1 of 17 Nov or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Minefield (raid condition):** twenty times the space mines, scattered around every minefield the map has. Pick it
  in the launcher ("Raid conditions") or the lobby's REGION picker. Better loot. Make your own with `mines = N` in
  `config/my_raid_conditions.txt`. New and lightly tested: tell us if it slows or crashes your game.

## Public test, 19 Nov 2026, build 4 (`public-test-20261118.4`)

Civilians, bullet holes, and explosions you can see. On build 1 of 17 Nov or later, the launcher's orange **!**
installs this one for you, keeping your saves.

### Changes

- **Civilians (#81):** a few unarmed miners, prisoners and workers at the mines, the Penal Colony and the ports. They
  go about their work, run when you come close or start shooting, and plead when cornered. Each carries a few things
  of their trade. Kill one and nearby station guards come for you. F3 > How many sets how many (0 turns them off).
- **Bullet holes** now show on walls, floors and other surfaces offline.
- **Turret and mine explosions** and their sounds now show in space (#15).
- **Space gate:** choose when it arrives, and its countdown is right again.
- **Blowtorch** burns through a vault door's locks offline.
- **God mode** also gives unlimited stamina.
- **Salvage** can't be purged while docked any more.
- **AI frigates** are named "the Scout Frigate", not their internal class name.

## Public test, 18 Nov 2026, build 3 (`public-test-20261118.3`)

Raid conditions for events, your ship's engine hum, and nothing reaching a live server any more. On build 1 of 17 Nov
or later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Raid conditions (#78):** pick a set-up for your next raid in the launcher ("Raid conditions", click to cycle) or in
  the lobby's REGION picker: Baron hunt, Hunted (every crew attacks you), Busy sky, Capital ships (a guaranteed Capital
  Ship and Dreadnought) or Baron's last stand. Harder ones put more and better loot on bodies. They last the raid; your
  own F3 settings come back after. Make and share your own in `config/my_raid_conditions.txt`.
- **Your ship's engine hum** now plays inside (it only started on a network client), and a pod flying into a
  station's docking area gets the "only ships are able to dock" warning again (#143).
- **Privacy:** the game's crash and session reports (Sentry) were still reaching their live server offline. Every
  online service the game calls now goes to the local stand-in instead.
- **Saves** now carry a format version, so a future update can bring old saves up to date safely (#80).
- **README:** bug reports point at the launcher's **REPORT** button, which bundles the logs for you.

## Public test, 18 Nov 2026, build 2 (`public-test-20261118.2`)

Sound and motion the offline game was skipping. On build 1 of 17 Nov or later, the launcher's orange **!** installs
this one for you, keeping your saves.

### Changes

- **Stations come alive (#143):** fans and tape reels turn, machinery hums, and broken machinery sparks again. They
  waited on a timer only the live servers' players started.
- **Footsteps (#143):** you and the soldiers now make the settling footstep when you stop walking or running, and
  landing from a fall shakes your camera again.
- **For contributors:** every top-level folder has a short README, with diagrams of how the game's online services
  are replaced offline, how the mod runs each frame, and how we find what the game skips offline.

## Public test, 18 Nov 2026, build 1 (`public-test-20261118`)

Working shotguns and armour on enemies, a raid length setting, and the breach prompt in pods. On build 1 of 17 Nov or
later, the launcher's orange **!** installs this one for you, keeping your saves.

### Changes

- **Damage on enemies (#123, #154):** helmets and vests now protect the soldiers wearing them, by how good the piece
  is, and head, body and leg hits count differently. Shotguns work: each shot fires its pellets, and armour is taken
  off each one. Hits no longer stop on a bot's helmet, vest or backpack before reaching the body behind. The numbers
  are in `docs/internals/DAMAGE_REFERENCE.md`.
- **Raid length (#159):** a new launcher setting: 25 minutes (the game's own), 15, 30, 45, 60, 90 or 120 minutes, or
  no limit. It takes effect from your next raid.
- **Breach prompt in pods (#77):** flying a pod at a ship now shows "BREACH BOOST READY" and "F" BREACH when you're
  close enough to breach. Pressing F always worked; nothing told you.
- **Linux / Steam Deck (#127):** the launcher window now works on Linux too (saves and settings; its PLAY starts the
  game through Steam), and the README has a Steam Deck button layout for the mod's keys. Still not tested under real
  Proton or on a Deck: if you try it, please report in #161.
- **F9 debug menu:** a Bottomless mags toggle (#155).
- **REPORT** now also includes a short list of the game requests the offline backend can't answer yet, which tells us
  which missing features players actually run into (#80).

## Public test, 17 Nov 2026, build 8 (`public-test-20261117.8`)

Fixes the **crash on leaving a raid**, plus the salvage hold door, giving items to a save, a rebuilt launcher and
Linux / Steam Deck support. On build 1 or later from today, the launcher's orange **!** installs this one for you; from
yesterday's build 4 or older, download it by hand.

### Changes

- **Crash on leaving a raid (#133):** `EXCEPTION_ACCESS_VIOLATION reading address 0x0000000000000268` on extracting,
  dying, leaving through a space gate or quitting to the main menu, for anyone with hired crew. The crew portraits in
  the lobby kept the old lobby world alive through the raid, and loading the menu again picked up that dead world. Your
  save wasn't corrupted: the game crashed before it could save what you brought back. No need to delete or remake
  your profile.
- **Salvage hold (#134):** after you take a wreck's salvage aboard, the hold's door now opens and the lever panel shows
  it, so you can loot the salvage.
- **Launcher:** give items or cash to a save (#136); fixed garbled text from Windows on non-English systems (#139);
  window scaling, fonts, keyboard use and proper dialogs reworked (#147).
- **Linux / Steam Deck (#127):** play through Proton with a Steam launch option. See the README. Not tested under real
  Proton yet, so tell us how it goes.
- **Bots** animate at your display's frame rate (up to 120 Hz), so walking and aiming look smooth on fast monitors.
- **F9 gun list:** the gun variants (Terminator, Heavy Liberator, Thompson Special and more) can be given for testing.
- Under the hood: the mod's two biggest scripts are split into smaller modules, and checks that stop this kind of
  crash from coming back. If something that used to work broke, send a REPORT from the launcher.

## Public test, 17 Nov 2026, build 7 (`public-test-20261117.7`)

Another **airlock crash** fixed, a **crew gunner** that actually turns the guns, and a smoother menu. On build 1 or later
from today, the launcher's orange **!** installs this one for you; from yesterday's build 4 or older, download it by hand.

### Changes

- **Airlock crash (#53), the other kind:** crashing in UE4SS on going through an airlock or into a station (the Asteroid
  Mine most often). The mod's object checks could read memory the game had already freed as a station's contents
  streamed out; they're now checked natively first. Build 4 fixed a different airlock crash. If you still crash at an
  airlock, send a REPORT from the launcher.
- **Crew gunner (#88):** your gunner now reaches further (1.75x each turret's range), swings the turrets to 170 deg
  either side, and keeps firing at ships and turrets well above or below you. A left click picks the ship nearest the
  middle of your view more easily. When they can't fire, they say why: too far, can't swing onto it, or too far above
  or below. Two new settings on the F3 **Ship guns** tab. Rival crews' gunners are unchanged.
- **Hit zones on soldiers (#123):** on land raids, the mod's soldiers now take head, body and leg damage from your shots
  (head shots hit much harder, legs less) instead of the same damage everywhere. Station guards and rival crews already
  had them. Liberator pellets are still being looked at.
- **Menu (#125, thanks sp0rrk):** no more once-a-second hitch in the lobby after a raid, and a smoother title screen.
- **Minimap:** no more error spam in the log while it looks for your ship.

## Public test, 17 Nov 2026, build 6 (`public-test-20261117.6`)

A batch of fixes from the bug reports, and a handier launcher. On build 1 or later from today, the launcher's orange
**!** installs this one for you; from yesterday's build 4 or older, download it by hand.

### Changes

- **Loot from bodies:**
  - **Guns in usable condition (#86).** Bots used to drop guns as low as 1/1 durability. Rivals now carry well-kept
    guns (better kit, better kept) and station guards somewhat worn ones.
  - **Shotgun ammo stacks (#102)** stay within their limit (12 gauge: 20, not 35 or 60).
  - **Blueprints (#100)** found on bodies have half to all of their uses, not 1.
  - **Pistol-only rivals (#101)** carry the pistol in the pistol slot.
- **Contracts:**
  - **Inspect spots (#99)** only take over the Use key when you're close and looking right at the object, and never
    over loot, doors or containers.
  - **No repeating contract sound (#20)** while holding Use on a finished one.
  - **Your own Use key (#103):** inspects and the turret seat follow your key binding instead of assuming F.
- **Launcher:**
  - **CONTROLS (#97)** lists every mod key.
  - **REPORT (#96)** makes one zip of your logs (and the last crash) on the Desktop for a bug report, with your
    Windows user name, Steam IDs and in-game name taken out.
  - **Back up** a save to a zip, and **IMPORT (#95)** saves from a backup or from an older copy of the mod.
  - **Starts Steam** for you when it isn't running, **minimizes while you play** (a setting), and takes **Enter**
    (play), **Delete** and **F2** (rename) (#98).
  - Shows the **build** you're on, next to OFFLINE PvE.
- **Stash search:** typing an N, M or B in it no longer toggles the minimap.

## Public test, 17 Nov 2026, build 5 (`public-test-20261117.5`)

**Stash tools** and **enemies that reload**. On build 1 or later from today, the launcher's orange **!** installs this
one for you; from yesterday's build 4 or older, download it by hand.

### Changes

- **Enemies reload (#115):** soldiers, rival crews and your own crew used to fire forever from a 30-round magazine. Now
  each gun's magazine runs out, and its owner stops for about 2.5-3 seconds to reload: a window to push or reposition.
- **Stash tools** under SECURE STORAGE (LOADOUT and TRADE):
  - **SORT** merges part stacks of ammo and meds, then packs your stash by kind (guns, ammo, attachments, armour and
    bags, meds...). A nearly full stash is sorted as far as the free space allows.
  - **Search box:** type part of a name and everything else dims.
  - **SELL SHOWN** (at a trader): sells what your search shows, after a second press to confirm.
- **Hotkeys** for the item under the mouse: **K** moves it between your stash and your pockets or bags, **J** discards
  it (press J twice: it can't be undone).

## Public test, 17 Nov 2026, build 4 (`public-test-20261117.4`)

Fixes for the two worst problems on build 3: the **crash going through airlocks** and **raids at 10 fps** after
opening the GUILD tab. Also **illustrated station maps** in the minimap, by Ahtu. On builds 1-3 from today, the
launcher's orange **!** installs this one for you; from yesterday's build 4 or older, download it by hand.

### Changes

- **Airlock crash (#53):** going back aboard through an airlock, or into a station a second time, crashed the game. The
  minimap kept each place's floor plan only on the Lua side, so the game freed the one you'd left, and coming back
  drew a freed image. Plans now stay loaded while the minimap exists. The lobby's crew portraits and the loading
  screen's picture had the same weakness and are fixed too.
- **Raids at 1-15 fps after opening GUILD (#112):** once the guild page had been opened, every frame of every raid
  searched the whole game for it (it's gone with the lobby). It's now forgotten when the lobby goes. The pause menu's
  Quit button had the same habit in the raid after one where you'd opened the menu.
- **Minimap: Ahtu's maps.** Asteroid Mine, Mining Frigate, Planet Killer, Terraformer, Navy Outpost, Penal Colony and
  Spaceport show Ahtu's illustrated floor maps (the floor you're on, by height) instead of the plain outline, credited
  in the map's corner. Thanks, Ahtu!
- **Smoother menus (#113, thanks sp0rrk):** the lobby, loadout and market no longer stutter once a second (the
  friends list refresh, already stubbed in raids, is now stubbed in the menu too).
- **Guide:** the six video topics (they need YouTube) now show short written guidance instead of an empty box.
- **Steadier:** actors that disappear mid-raid can't stop the director's update any more, cached objects from the last
  map are dropped, and a few menu searches back off instead of retrying every few seconds forever.

## Public test, 17 Nov 2026, build 3 (`public-test-20261117.3`)

A fix for the low frame rate some of you saw on build 2 (a flat 9-10 fps on foot). On build 2 or this morning's
build, the launcher offers this one by itself (the orange **!**); from build 4 or older, download it by hand.

### Changes

- **Frame rate on foot (#110):** the minimap searched the whole game twice per redraw, 30 times a second, when it
  couldn't find your ship's airlock or helm: about 10 fps for as long as you were on foot. It now tries again every
  5 seconds. The minimap's task lookup and the inventory keys' widget search no longer repeat full-game searches
  either.

## Public test, 17 Nov 2026, build 2 (`public-test-20261117.2`)

A frame-rate follow-up to this morning's build. If you're on build `public-test-20261117`, the launcher offers this
one by itself (the orange **!**); from build 4 or older, download it by hand.

### Changes

- **Lighter on the CPU in stations:** while you're on foot, rival ships out in space are updated 15 times a second
  instead of every frame, and enemies who aren't fighting update their animation and aim half as often. In a test
  the mod's own work per frame roughly halved, which matters most on slower PCs.

## Public test, 17 Nov 2026 (`public-test-20261117`)

The headline is **frame rate**: guards in stations you've left no longer stay awake for the whole raid, so raids
don't get slower the more stations you visit. Also the **Red Baron** as an event setting, a fix for the launcher
hanging on **CONNECTING TO BACKEND**, and the launcher can now **update itself** from this build on.

- **Updating from build 4:** download this one by hand (build 4's launcher can't update itself yet). From this build
  on, the launcher shows an orange **!** when a newer build is out and updates in place, keeping your saves.
- **Startup video:** the release no longer includes the mod's re-cut intro (it has music in it); you see the game's
  own, or a one-second clip with **Skip the intro video** on.

### Changes

- **Stuck on "CONNECTING TO BACKEND"** when the mod's folder path had a space in it (#75): fixed. If the offline backend
  still can't start, PLAY now says why instead of hanging.
- **The Red Baron in every raid** (an event setting, #78): F3 > **Rival ships** > "The Red Baron in every raid". With it
  on, one rival crew is the Red Baron's: his strike frigate, a full crew that fights to the death and goes for any ship
  it sees, his best gunner, and the Baron himself in his own look, best gear and twice the health. Off by default.
- **Less stutter while looting:** the mod no longer searches the whole game for the pause menu every 2 seconds while your
  inventory is open. Distant enemies also animate the cheaper way.
- **Ctrl+R no longer restarts the mod mid-raid** (crouch + reload triggered UE4SS's hot reload).
- **Better frame rate later in a raid:** guards in stations you've left used to stay fully awake for the rest of the
  raid, so every station you visited made the game slower. Now guards far from you sleep until you come back, and at
  most 16 enemies are awake around you (more crews wait on their ship). In a test with one busy station behind us, the
  frame rate went from about 70 to about 95. Both are adjustable in F3 > **How many**. `last_game.log` now records your
  frame rate every 10 seconds, so please include it with performance reports.
- **Windowed mode fits small screens:** 1600x900 when it fits, smaller on laptops (e.g. 1152x648 on 1366x768).

## Public test, 16 Nov 2026, build 4 (`public-test-20261116.4`)

About 20 changes since build 3. The headline ones are an **offline guild** (guild page and guild shop), **choosing
your raid map**, your **look and voice showing in raids**, **getting your gear back** when a raid ends without
extraction or death, and a launcher that **tells you about new builds**. Please read **Known issues** at the bottom.

### New in this build

#### Offline guild and guild shop
**What happened:** guilds live on the online social service, so offline SOCIAL > GUILD was an empty room and the
TRADE page's **GUILD** shopkeeper stayed locked.

**Now:** you captain an offline guild, **Marauders**, with Haywire Hayley and Lilykoi as officers and a random
handful of people from the Discord as crew mates (some shown online). The page shows the member list, the guild's
rank and its progression. On **EDIT GUILD** you can set an announcement, public or not, the join type, the patch
(design and colours) and up to 5 tags; they're kept between sessions. **First Mate Calico's guild shop** on the
TRADE page opens, and buying and selling there work.

- The guild hideout, guild chat, leaving and disbanding need online servers and are hidden.

#### Choose your raid map
The **REGION** box next to START RAID means nothing offline, so it now picks the map. Its buttons are the six space
maps (**SOLO 1, SOLO 2, ALPHA, BETA, CHARLIE, DELTA**) plus **RANDOM**. Each says whether it's a solo or crew map,
and hovering shows the stations usually found there. Your pick is remembered.

#### Your gear comes back when a raid ends without extraction or death
**What happened:** quitting mid-raid, Alt+F4, a crash or leaving through the menu lost the gear you brought in.

**Now:** that gear goes back to your stash, still equipped, the next time you log in or start a raid. Anything you
picked up in that raid is lost. Dying and extracting work as before.

#### The launcher tells you about new builds
An orange **!** at the top right when a newer build is out, and it can update itself: it downloads the new zip, checks
it and installs it over the folder, keeping your saves and settings. Switch it off with **Check for new builds**.
**It starts working from the build after this one**, so download this one by hand.

#### Also new
- **Unlock all looks and voices:** a launcher checkbox that unlocks every head, body and voice without buying them.
  Your save isn't changed, so switching it off brings the normal unlocks back.
- **QUIT tab** in the lobby's top bar (click twice to confirm).
- **F9 menu:** pick a specific gun or ammo type and get it (loaded, into a free slot).
- **Crew gunner snipes station turrets** from as far as those turrets reach you (13,500), instead of having to close
  to the hull guns' own range.

### Fixed in this build

#### Your look and voice didn't show in raids
**What happened:** whatever head, body and voice you picked in the lobby, raids had the default look and the English
male voice.

**Why:** the raid server normally hands your chosen look to the raid. Offline nothing did.

**Now:** the mod hands it over at raid start, with your loadout. Voice lines use your chosen voice.

#### Stuck behind a loot window
**What happened:** pressing Use (F, or R if you've moved Use onto Rotate's key) in an open loot window brought up the
pause menu. Closing it left the loot window drawn over the game while you could still move and shoot.

**Now:** Use in a loot window closes it. As a safety net, an inventory left on screen without the mouse cursor is
closed.

#### Pod breach into Fortress put you in a wall
**What happened:** at one Fortress breach point the pod leaves you above a hatch, with the floor below out of reach.
The mod's "no floor under you" rescue moved you to the nearest walkable point, which was behind a wall.

**Now:** it lands you on the floor straight below. Any other spot must be in clear sight of where you came out.

#### Also fixed
- **Esc in the inventory** closes it, instead of opening the pause menu behind it. No leaning while it's open.
- **You and your crew walk through each other** instead of blocking doorways. Enemies still collide.
- **Gear shows on your lobby character** as soon as you equip it, instead of after switching tabs.
- **New saves start like the game's own new player** (its starting credits and kit), without the launcher's extra
  10,000 and kit on top. No more "10,000 then 75,000".
- **Crew errors in fights from cover** ("attempt to perform arithmetic on a table value") are gone.
- **Launcher:** opening it twice no longer risks losing a raid's progress (the second one just brings the first
  forward). Closing it while you play asks first, and if you do, it saves your game and puts the online game back
  next time it opens. A damaged save shows as **DAMAGED** instead of disappearing, a save can be called "Nul", and a
  setting that can't be saved says so.

### Known issues

- **Crash using a station airlock after some time in a raid** (#53). Still being tracked down. Until then, **save
  your progress by extracting before long station runs**. If you crash, please share `backend\last_game.log`
  (written when the game closes) on the Discord.
- **Docking at Planet Killer** (Space_Charlie): the airlock may not take you through (#32).
- **Interceptors** (Solar and Galaxy) aren't properly boardable yet: missing walls inside (#70).
- **Space salvage can disappear** when you dock at a station (#74).
- **No button prompt to breach** when your pod reaches a ship (#77).
- A **"social service unavailable"** panel may flash after login. If you see it stay up, please send a screenshot.

### For contributors

- NOTES.md: five AI fixes from 14 Nov are now confirmed in game (crew arrival spacing, guard counts by station size,
  baked cover in Rebel Base, the off-limits fix, fight hitches).
- `tools/offline-audit/kdis.py` decodes delegate opcodes and set/map/array literals.

## Public test, 16 Nov 2026, build 3 (`public-test-20261116.3`)

A big one: about 25 changes since build 2. The headline fixes are **space salvage**, the **missing key card**, your
**crew gunner ignoring station turrets**, and the **interaction prompts** that went missing. There's also a
**Quit Game** button at last. Please read **Known issues** at the bottom before a long session.

### New in this build

#### Quit Game in the pause menu
**What happened:** there was no way to close the game from inside it. The pause menu's EXIT belongs to the "leave the
raid?" dialog, so testers were force-closing the game.

**Now:** press Esc in a raid and there's a **QUIT GAME** button under Main Menu. Click it once and it asks again
("CLICK AGAIN TO QUIT"). Click again within 4 seconds to close the game. Quitting mid-raid counts the gear you brought
in as lost, the same as Alt+F4; the launcher's **Undo last raid** brings it back.

- The lobby still has no quit button (tracked in #50).

#### START RAID
Offline there's no matchmaking: the lobby's button loads a raid straight away. It now says **START RAID**.

#### French female voice free from the start
**What happened:** you could play as a woman from the first launch, but every female voice cost credits (the cheapest,
FRENCH 02, was 3,500).

**Now:** FRENCH 02 is unlocked on every save. Pick it under **Loadout > Appearance > Voice**. Other voices keep their
prices and level requirements.

#### Your crew gunner tells you why they aren't shooting
If no turret on your ship can bear on the target for 3 seconds, your gunner says why, once:
- "**too far, close in**": the target is out of your guns' range;
- "**can't swing onto it, turn us toward it**": it's outside your turret's arc (the starter ship's single turret
  covers about 120° either side of the nose).

#### Also new
- **Gear tab in the F3 menu:** switch level-scaled enemy gear off, or make it tougher.
- **Launcher:** an option to skip the 60 s intro video. PLAY now checks what it needs before starting, and tells you
  why a launch failed.

### Fixed in this build

#### Space salvage works offline
**What happened:** flying up to a wreck never showed the salvage prompt, and R did nothing.

**Why:** the ship only starts its "is there salvage nearby?" scan on a network client. Offline your game is the
server, so the scan never ran.

**The fix:** the scan now starts offline too. Fly within about 15 m of a wreck and press **R**. The salvage lands in
your hold as a crate you can search with **F**, and the **lever** in the hold purges it so you can take another.
Tested end to end: capture, loot into your loadout, purge.

#### Interaction prompts missing (doors, contracts, ship panel)
**What happened:** "F" prompts on doors and contract objects, and the ship panel, often didn't show.

**Why:** the mod builds a HUD early for your loadout; the game later builds its own. Prompts kept going to the mod's
hidden copy.

**The fix:** once the game's HUD exists, prompts go to it. Please report any prompt that's still missing.

#### Missing captain's key card
**What happened:** sometimes you started a raid with no key card for your own ship, so after docking you couldn't get
back aboard. Reproduced with an empty loadout.

**The fix:** if no card has turned up 6 seconds after you board, the mod asks the game for one, using the same call
the game makes itself. Asking again never gives you a second card.

#### Crew gunner never shot station turrets
**What happened:** your gunner ignored the stationary turrets around stations, even while they shot you, and even if
you clicked one.

**Why:** a one-line bug made every stationary turret look already destroyed.

**The fix:** they now engage turrets that are aiming at you, and ones you click. In testing, a level 1 gunner took
out a flak turret in about 12 seconds. Station turrets outrange your ship's guns (about 13,500 vs 6,000-9,500
units), so close in and point your nose at them. Your gunner will now tell you if you're too far or facing wrong.

#### Also fixed
- **Health lost at the start of a raid:** you now spawn at normal speed, with no damage on arrival.
- **A crash when the intro was skipped:** PLAY now stays hidden until the backend login has finished.
- **Stray floating airlocks** from stations that aren't on the map this run are hidden (seen floating in open space
  on Space_Solo_02).
- **Bot heads:** the hidden decal head stays hidden when bots wake, for men and women, and swapped heads get their own
  material.
- **Escape pod:** the attachments (stock, magazine) of the guns hidden on your pod are hidden too.
- **Gear by level** counts levels the way the game does, and a new save stays at level 1.
- **Shorter hitch on first entering a station:** the mod shares its object scans there.
- **Land raids:** the minimap is skipped there, where it threw an error every frame.
- **Crew name tags** no longer leak memory over a long session.
- **Status line** says "aboard the <ship>" when you're on a rival's ship.

### Known issues

- **Crash using a station airlock after some time in a raid** (#53). Seen by a tester at every station they tried, and reproduced here,
  after some time in a raid or after an earlier raid in the same session; a quick in-and-out at the start doesn't
  trigger it. We've reproduced it and are tracking it down. Until then, **save your progress by extracting
  before long station runs**. If you crash, please share `backend\last_game.log` (written when the game closes) on
  the Discord.
- **A new save shows 10,000 credits, then 75,000** after the first stash change (#56). Harmless; we're deciding the
  intended starting amount.
- **Docking at Planet Killer** (Space_Charlie): the airlock may not take you through (#32).

### For contributors

- CI checks Lua syntax and Python compile on every push and PR.
- `scripts/setup-dev.ps1` sets up a dev checkout in one command.
- `bridge/profile_on` can now be switched on and off mid-raid (it used to be read only at launch), so
  `bridge/dir_eval.lua` works in a running raid.
- NOTES.md has the co-op join findings and the station survey log.

## Public test, 16 Nov 2026, build 2 (`public-test-20261116.2`)

The only change from the 16 Nov build is the Mini Mine fix below. (The first 16 Nov zip had been replaced in place
with one carrying this fix; build 2 gives it its own release, so anyone holding an early download can tell.)

### Fixed: crash after taking a pod to the Mini Mine

**What happened:** if you took a pod to a station you have to board, like the Mini Mine, the game could crash a few
moments after you got out. It happened twice in testing (15 Nov, and on 16 Nov with the Just Deserts contract), both
with the same crash signature.

**Why:** this wasn't the pod itself. It was the mod's contract tracking. At the start of each raid the mod
(`mods/PvEDirector/Scripts/missions.lua`) scans the map once for contract objects (the things you inspect, hold or
deliver to for a contract) and used to keep a direct reference to each one. The game can delete and replace those
objects later in the raid, for example when a station's contents load in as you arrive. The mod's reference then
pointed at memory that had already been freed. When you came within range of the contract, the mod checked whether
the object was still valid, and that check read the freed memory and crashed the game. A pod drops you right next to
the station's contract objects, which is why it showed up there.

**The fix:** the mod no longer holds on to the objects. The scan now saves each contract object's *name in the
game's world* (its object path) instead. Every time the mod needs the object, to check whether you're standing in a
hold area, inspecting something, or pressing Use on it, it looks the object up again by that name. If the game has
replaced or removed the object, the lookup returns nothing or the new live copy, and the mod never reads stale memory.

- Changed: [`missions.lua`](mods/PvEDirector/Scripts/missions.lua): the scan stores `path` instead of `actor`, and a
  new `live()` helper finds the current object with `StaticFindObject` on each use (hold-area check, inspect, Use).
- Contracts behave as before. Only how the mod finds their objects changed.
- Status: in this build. The exact Mini Mine pod run hasn't been repeated in game since the fix, so please report it
  in the Discord if it still crashes there, with `backend\last_game.log` and `backend\server.log`.

## Public test, 16 Nov 2026 (`public-test-20261116`)

### Fixed in this build

- Your shotguns work. Before, the player's shotgun fired but its pellets did no damage.
- The social overlay is hidden within a second or two of the lobby loading.
- Start Matchmaking gets you into your ship about 4 s sooner.
- Bots' heads fit their helmets, with no merged or clipping headgear.
- Berths held by wiped-out crews are freed for other ships.
- You get camera control as soon as you arrive in a raid, without pressing Tab.
- Rival ships no longer circle their exit point forever.
- Crashes on raid load, space stutter, fight hitches and a stash overflow past 25 rows are fixed.

### New in this build

- Crew hiring and wages cost half as much while we test how useful crew are.
- Left-click while flying to send your crew gunner after the ship or space turret nearest the middle of your view.
  Click empty space to send them back to whoever is attacking you.
