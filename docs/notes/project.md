# Project: goals, rules, layout, structure, releases

The project's own history: goals and ground rules, the repository layout, code-structure refactors, release builds, the startup video and splash, and key bindings.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

Goal: offline singleplayer PvE Marauders that keeps working after the official servers close.
Game: `<game folder>` (Steam app 1789480). Engine **UE 4.26.2** (crash context), one pak
(`pakchunk0-WindowsNoEditor.pak`, v11 footer, encrypted index and data, zlib). Exe is Denuvo-protected.

## Goals (user's words, 2026-10-30)
- Raids: PvE with bots (working, being polished: turning, patrols).
- **Space warfare + boarding with bots too**: the pre-raid/pre-station space phase (frigates in space, ship
  combat, boarding other ships) must work offline with bot crews. Relevant classes seen so far: ARaidFrigate,
  ARaidAIShipController, ARaidSpaceship(Inside), ARaidGame_Space, ARaidFrigateLevelStreamActor, drop pods
  (ARaidDropPodControl, Ship_DropPod_Pawn_C), frigate pawns (Ship_*Frigate01_Pawn_C), turrets, BotBehaviorShip BT,
  ARaidWorldProcManager.AIShipsToSpawn.

## Ground rules
- Offline mode only ever runs with mods; online mode restores stock files (`scripts/mode.ps1 online`). Never take a
  modded client into a live match. Easy Anti-Cheat is skipped by launching `RaidGame-Win64-Shipping.exe` directly.
- Offline project: working with Denuvo-protected code is fine (user, 2026-11-07).

## Layout
- `scripts/mode.ps1 offline|online|status` — installs/removes UE4SS + our mods, swaps `pgos_config.ini`.
- `scripts/launch-offline.ps1` — offline mode + start the game windowed.
- `scripts/send.sh "<cmd>" ...` — talk to the in-game PvEBridge mod (`bridge/cmd.txt` → `bridge/out.txt`).
- `mods/PvEBridge` — Lua bridge. Verbs: status, find <Class>, get <Class> <Prop..>, unwidget <WidgetClass>,
  spawn <ClassPath> [dist], dump/sdk/usmap/actors, anything else = console command.
- `config/` — UE4SS-settings.ini (engine override 4.27 needed for the scan to succeed; hot reload on, Ctrl+R) + mods.txt.
- `dumps/` — CXXHeaderDump, UE4SS_ObjectDump.txt, Mappings.usmap (taken in the main menu).
- `docs/internals/`: how the game works inside, read out of the running game: chains of calls with flowcharts, number
  tables, what is still unknown (index: `docs/README.md`). Start there before probing a system again; the research log
  with the reasoning stays in this file.
- `.github/workflows/check.yml` — CI on every push/PR: scripts/luacheck.py over every tracked .lua (Lua 5.4 via lupa, so
  the 200-locals limit too) and py_compile over every .py/.pyw. Needs no game files.

## Offline audit (2026-10-31)
Whole-game scan for code that only runs as a network client / via replication: see OFFLINE_AUDIT.md (prioritised list
of likely breakages: explosions, hit reacts, whizz, vault anim, ship system damage, turret manning, evac, contracts,
SIGIS add-item early-outs, gear meshes, IsServer-gated Blueprints incl. footsteps). Scripts + raw data:
tools/offline-audit/ (live read-only; name pool at RVA 0x58ceb40, GUObjectArray from UE4SS.log).
- Combat-feel fixes (same day, results in OFFLINE_AUDIT.md): explosions already work; pvepatch now 16 patches
  (+ instant-hit reacts 0x189b74c/0x189bbdf, vault/climb 0x180c648); director plays near-miss whizz and the broken-gun
  effect. Test scripts: bridge/t_wz.lua (whizz counter), t_wzshot.lua (fake bot near-miss), t_vault.lua, t_brk.lua,
  t_expl2.lua; `summon Proj40mm_C` spawns a grenade round (BeginDeferredActorSpawnFromClass fails from Lua).

## Trailer tooling (2026-11-01, trailer/)
- `bridge/cine.lua`: trailer camera (a CameraActor the controller views through, animated from the controller's
  ReceiveTick; HUD + widgets hidden). Shots: orbit, chase, duel (behind one ship looking past it at another), trail
  (follows the path a bot walked: stays out of walls in corridors), dolly, track. Ships are small (~300 units long):
  orbit radius 500-700 for your frigate. Helpers: bridge/t_pick.lua (ships), t_pair.lua (closest moving pair),
  t_bots.lua (station bodies), t_tocon.lua (walk up to a container).
- Recording: `trailer/setup.sh` after every map change (r.setres 1472x828w + window to the top-left, so the
  always-on-top Claude window doesn't cover it), then `trailer/rec.sh <name> <secs>` (ddagrab desktop duplication;
  gdigrab only sees black for this DirectX window). The crop drops the Razer overlay's FPS bar. Avoid computer-use
  while recording (its "Claude is using your computer" banner is captured); front.ps1 / key.ps1 / click.ps1 do focus
  and input instead (mouse clicks don't reach the menu: call the widget's BndEvt function from the bridge).
  Watch for Steam friend pop-ups in the bottom-right of takes.
- `trailer/make_trailer.py`: edit list, synthesized score (numpy), frame renderer -> marauders_offline_trailer.mp4.

## Startup video re-cut (2026-11-06)
- The launch video is Content/Movies/LoadingScreen.mp4 (AsyncLoadingScreen StartupLoadingScreen, MoviePaths "LoadingScreen", skippable, 60.4 s).
  NOT IntroVideo01 (the menu's planet loop, played by Intro_MediaPlayer). Key art fades in 42.13-42.70 with the logo baked in.
- trailer/make_intro.py -> assets/intro/LoadingScreen.mp4: song starts at 17.13 s so its first big hit (25.27 s) lands on a hard cut at 42.4 s,
  with the trailer's flash and glitch; old logo buried by a gradient, trailer title + OFFLINE PvE on top. Same length, 1080p, H.264 Main.
  Measured: flash on 42.400, audio rise 42.40-42.45. Game reached the menu 61 s after launch, no crash. Audio by ear NOT checked.
- mode.ps1: offline copies our video in, online restores backup/LoadingScreen.mp4.original. The file contains the user's own copy of
  the song: this install only, don't share it.

## Startup video, second pass (2026-11-06, replaces the timing above)
- User wanted the song from the first frame, and the music was drowning the dialogue. The source's sound runs nearly unbroken 0-40 s and
  again 42-45 s, and the first cut faded it from 41 s (a mistake): now it's never touched; output minus source subtracts clean.
- No footage cut (17 s would lose dialogue). The song plays from t=0, its piano intro extended by one 16 s repeat: at 19.27 s it jumps
  back to 3.27 s (50 ms crossfade, 120 BPM, spectra ~0.90 alike; best of the beat-grid candidates). The band lands at 41.27, inside the
  source's near-silent gap, so the logo cut moved up to HIT 41.26 (the key art used to fade in at 42.13).
- Music level (only the song moves): -18 dB through the cinematic, -8 dB at the hit, -23 dB at 42-45 s, -11 dB over the studio logos.
  No scipy/whisper here: speech wasn't transcribed, only mapped by level and syllable-rate modulation.

## Startup video, third pass (2026-11-06, replaces the loop and levels above)
- Loop: phrase 9.64 s + 7.99 s, played 3 times (joins at 17.63 and 25.62 in the output), 350 ms equal-power crossfade, built sample-accurate
  in make_intro.py extended_song. The band lands at 41.25. Chosen by what the join does, not by waveform match: a high
  waveform correlation (6.98 / 7.993, 0.73) scored WORSE than the old join. Score: spectral change across the join against the piano's own
  (77th percentile, old 93rd), mean spectrum 1.5 s either side (54th, old 71st), level -0.2 dB. Blocks more than ~20 ms off the 2 s grid were
  rejected: they join smoothly but the rhythm stumbles. Scratch tools (search2/refine) not kept.
- Music: -18 dB under the cinematic, -3 dB for the whole logo (to 47.9 s, then down over 0.8 s), -11 dB over the studio logos. Source untouched.

## Startup video, fourth pass (2026-11-06, replaces the music levels above)
- The source audio is just mixed low: peaks -21.6 dB, flat ceiling throughout. SOURCE_GAIN_DB = 16 brings it to about -18 RMS, peaks -5.6 dB,
  no limiting. The logo stayed at MUSIC_LOGO -3 dB (song RMS about -17); MUSIC_UNDER_SPEECH rose with the source to 0.79 so the margin holds.
  Measured total: -19/-18 through the cinematic, -15 at the logo, -20 over the studio logos, output peak -2.6 dB, nothing above 0.94.
  Source over music: +11 dB median through the cinematic (min +6), -3 dB at 42.3-45 s, +2 dB over the studio logos.

## Splash screen logo and credit (2026-11-06)
- The screen after the intro is SIGIS_LoginWidget (live instance under "Main Menu", in the game instance). Logo: Border_Logo, brush is a sheen
  material, in SizeBox_9 (410x80), in VerticalBox_5 anchored bottom centre, so a taller box grows upward and the buttons stay put.
  Footer: TextBlock_59 under Border_288, which has no Blueprint variable; GetWidgetFromName errors from Lua, so it's found by object path.
- trailer/make_menu_logo.py -> assets/menu/logo.png (trailer title on transparency, cropped to the ink); splash.lua swaps the brush and text,
  from main.lua's update on the MainMenu world, retried each second until the widget exists. The game's own bytes aren't touched.
- trailer/grab.ps1 <file.png>: PrintWindow capture of the game window with UI, no focus needed. HighResShot and `shot showui` saved nothing here.
- Skipping the startup video (2026-11-15; config/skip_intro.txt, the launcher's "Skip the intro video", mode.ps1): the game
  plays LoadingScreen.mp4 (60.4 s) to the end before this screen, so launch -> splash was 69 s; a 1 s black clip
  (assets/loading/skip_intro.mp4) in its place makes it 16 s. `-NoLoadingScreen` on the command line changes nothing.
- CRASH that the long video hid: the splash is then up ~6 s before the game's backend login (the stand-in's
  POST /v2/account/authenticate/steam; afterwards SIGIS_ExampleGameInstance_C.NakamaPlayerID holds a 36-char id), and
  PLAY in that window (login widget MM_GenericSmallBtn01_1, event BndEvt__MM_GenericSmallBtn01_1_K2Node_
  ComponentBoundEvent_6_GenericSmallBtnPressed__DelegateSignature) dies with an access violation reading 0 in
  nakama-cpp.dll+0x7c2fc under exe+0x934799 (report in %LOCALAPPDATA%\RaidGame\Saved\Crashes). splash.lua gatePlay keeps
  PLAY Hidden (2, layout kept) until NakamaPlayerID is non-empty, checked from the director's tick 4x a second until the
  first login. Measured: PLAY visible at 12 s, hidden at 13 s, shown at 14 s with the login. A window under ~0.5 s remains
  between the widget appearing and the first check.

## Public release build; no more hardcoded paths (2026-11-08, tools/release/)
- `python tools/release/build_release.py` -> release/MaraudersOffline/ + release/MaraudersOffline-<date>.zip (~88 MB).
  Allow-list: launcher, stand-in + backend/seed.json (the capture seed with Steam id/name/avatar/user id/social removed),
  PvEDirector, a release PvEBridge (tools/release/PvEBridge_main.lua: only loads pvenet.dll, no bridge/cmd.txt),
  pvenet.dll + pvepatch.dll, UE4SS minus dumper/profiler mods, art minus female/src and unused stills, mode.ps1,
  launch-offline.ps1, and install.ps1 / uninstall.ps1 / README.txt / Install.bat / Uninstall.bat. It fails if any
  shipped text file still has a dev path or the Steam name/id in it.
- Install.bat: checks the path is plain ASCII (Lua io.open), finds Python 3.9+ with tkinter (py, python, the usual
  per-user folder; offers winget), pip-installs Pillow, finds the game in every Steam library (libraryfolders.vdf; else a
  folder picker) -> config/game_path.txt, makes desktop + Start menu shortcuts to pythonw launcher.pyw.
- Paths, dev tree included: the Lua mods `require("pveproject")` (mode.ps1 offline writes Mods/PvEDirector|PvEBridge/
  Scripts/pveproject.lua = the project folder); mode.ps1, launch-offline.ps1 and launcher.pyw read config/game_path.txt,
  default still E:\...\PHtest; pvenet.dll / pvepatch.dll find the project from their own path (<project>\native\x.dll)
  and pvenet's "game's own modules" filter is now the exe's folder, not "\PHtest\". The launcher passes its interpreter
  to launch-offline.ps1 as PVE_PYTHON (a bare "python" can be the Store stub) and stops python%.exe stand-ins.
- Verified: DLL rebuilt and loaded by a / path finds bridge\ and capture\; release saves + stand-in serve "Marauder";
  installer detection finds Python and E:\...\PHtest; release mode.ps1 offline/online on a fake game folder restores it
  byte for byte. NOT verified: an actual game session on the new DLLs / pveproject.lua (the game was left in offline
  mode, so it wasn't switched for the test).
- Dev setup (2026-11-15): scripts/setup-dev.ps1 [-Research] does a dev checkout's setup: requirements.txt
  (requirements-research.txt with -Research), config/game_path.txt via Find-Game, UE4SS v3.0.1 into tools/ue4ss.
  UE4SS_v3.0.1.zip (GitHub release, 5,523,402 bytes) SHA-256 4B47D4BCEDDD2F561A4E395BFA00924CCFC945AF576A2D0C613E6537846C57EC;
  dwmapi.dll, UE4SS.dll and Mods/ sit at the zip's root. Find-Game now lives in scripts/find-game.ps1, dot-sourced by
  install.ps1 (build_release.py ships it next to it in scripts/).

## Plain wording (2026-11-13)
- Settings text is written for anyone: plain words, units named (cm, seconds, degrees), "1 = normal" style hints.
  Launcher and the F3 menu (now titled "Enemy and crew settings") were rewritten. F3 tabs renamed: Fighting -> Moving,
  Spawns -> How many, Crews -> Rival ships, My presets -> Saved setups; personalities show as Fearless/Reckless/... .
  Saved values are keyed on a tab's `id` (its old name), so config/ai_tuning.txt still loads.
- Fixed: Personalities rows used to share one id per setting (`Personalities:aggression`), so a saved value landed on
  every personality. Now `Personalities:<AI name>:<setting>`; the old id is still read (`stored`, `r.oldId`) from settings,
  presets and `set` commands, and the next save writes the new ids. Checked offline with lupa.

## main.lua and its modules (refactor, 2026-11-17)
- Why: main.lua had 200 active locals in its chunk, Lua 5.4's limit, so new helpers went in as globals (addInteriorNav,
  relaySalvage for #134, godMode, PveResetRaid, PVE_patchFriends, PveMenuBusy...) or into the `Aux` table. Measured by
  appending locals until load() refuses: 200 before, 101 after.
- Moved verbatim (comments with their code) into modules with the usual shape (`local M = {}`, `M.init(ctx)`, `return M`):
  - `bots.lua`: sections 2-6 (KINDS, wake/arm/spawnBot, factions and foes, reapDead, parking, patrols, noises, cover,
    combatHints, updateBots, animate, trackTargets) and station garrisons (spawnGarrison, spawnQueued). The old
    `Aux.parked/openLog/botShot/advancePoint/isMelee/meleeHints/pathLen/longWay` are `M.*` there.
  - `playareas.lua`: where bots may go (sealed, offLimits) and the old `Aux.inBox/findAll/scan/mapPlayAreas/rescan`.
  - `loadout.lua`: ensureHud, applyLoadout, the donor-soldier gun, floor loot, extractNow, the extraction hooks and the
    back-to-menu step (`returnAfterExtract`, called where that block sat in update).
  - `launch.lua`: matchmaking (onStartMatchmaking, the captain button, launchMatch, its mm/launching/launchShip state)
    and the space-map loading veil (veilUntilAboard). onTick asks `Launch.busy()` and `Launch.fire()`.
  - `space.lua`: pod guns, docking hooks, level effects, key card, sun, the interior navmesh (addInteriorNav,
    startSpaceNav), relaySalvage and updateSpace (`Space.update`).
  - `debugactions.lua`: god mode and the F9 buttons (Debug.init).
- The per-raid table: resetRaid replaces `raid`, so every module keeps its own reference and main's `shareRaid()` hands
  the new table to each (`M.setRaid`) right after the reset. A new module that reads `raid` needs adding to that list.
  (The older modules still take a `raid = function() return raid end` getter; both work.)
- Kept in main.lua: CFG, valid/log/dist helpers, the patch DLL entry points, ragdoll settling, gc and the profiler,
  onTick, the land navmesh (startNav, navMesh, navReadyAt), footstep/friends patches, resetRaid, update (lobby stash
  rows, input on arrival, flag files), the gunfire/whizz/death hooks and the keys. `Aux` now only holds `due` (shared
  with the modules as `ctx.aux`) and `unlessTyping`.
- Globals made locals again: Out, GearScale, the menu helpers (Quit, InvKeys, LobbyLabel, InvQol), onTick's state
  (`tick.world/menu/menuSince/...`), resetRaid, patchFriendsRefresh, the mouse check, godMode, addInteriorNav,
  relaySalvage. Still globals on purpose: PveMapPick and PveGuild (lobbylabel.lua reads them), Hire, Crew, CrewLobby,
  Missions (other modules read them), PVE_PROF/PVE_ALLOC/PVE_GC (profiler, bridge/dir_eval.lua).
- Verified: luacheck on every file; a scan for names each module reads but doesn't declare (only the globals above);
  every line of the old main.lua is in the new files apart from the renamed call sites; main.lua and every module load
  under lupa with UE4SS stubbed, registering the same 27 hooks, key binds and loops and logging the same lines as before
  (only the order of hook registration differs).
- In game (2026-11-17, throwaway cheat save, the branch's Lua copied over the game's): login and lobby; lobby launch
  button -> matchmaking -> Space_Alpha, veil, loadout, floor loot, key card, play areas, space navmesh, aboard after 19 s;
  a rival boarded (bridge/rivals_board), took cover, peeked, switched to the crewmate, was killed; F9 extract -> main
  menu. Spaceport_01 land raid: navmesh, 8 soldiers, donor gun and ammo, god mode on/off, F9 spawn soldier, a fight with
  cover and a bot reload, F9 extract with 3 items. No Lua errors in UE4SS.log. Note: bridge/debug_cmd is only read in
  a raid (update returns early in the lobby), so its "testraid" does nothing from the menu, as before.

## Lua and launcher practices made into checks (2026-11-17)
- `scripts/luacheck.py` measures each file's headroom under Lua's 200-locals limit (as many extra top-level locals as
  still compile, put in front of the file) and fails CI under 20. It found **rivals.lua at exactly 200 (0 to spare)**:
  allowed as a named exception until #149 splits it. main.lua: 99 to spare after #146.
- main.lua `pveRoot(object)` replaces the raw `pve_root(address)`: it walks the object's outers and refuses (logged:
  `root: refused ... (a world owns it: Level ...)`) anything a World or Level owns, the #133 leak. Callers (crewlobby,
  female, loading, rivals, voice) pass the object. Checked with lupa stubs: a stand-owned render target refused, a game
  instance one and an asset rooted, nothing rooted without pvepatch.dll.
- Audit of raw `:IsValid()` calls: nearly all are on fresh lookups (StaticFindObject/FindFirstOf, class objects, CDOs,
  hook contexts). The exceptions were a game-held pointer, `turret.ControllerHere` (crew.lua twice, gunseat.lua), which
  can point at a freed controller: now `valid()`.
- Launcher (#147, PR #148): background threads go through `App.ui(fn)` and a 50 ms pump; grid layout with wrap widths in
  points; font fallback; dialogs are owned windows that grab only once visible; keyboard focus and Enter/Space on
  buttons; Tk option-database theme; `launcher/test_ui.py` (12 headless tests). Tk's font cache is per process on
  Windows: a scaling test must run in its own process or it leaks into the others.

## rivals.lua and its modules (issue 149, 2026-11-17)
- rivals.lua had all 200 of Lua's top-level locals (found by luacheck's headroom check). Its sections moved verbatim:
  `rivalcrews.lua` (Crews), `rivalships.lua` (Berths, Docking route, Ships), `rivalbodies.lua` (Bodies, Spreading
  out, Station defenders), `rivalcombat.lua` (Breaching pods, Ship combat, You boarding a rival's ship). rivals.lua
  keeps the header (CFG, helpers), World survey, Crew brain and Public: 60 locals now, 140 to spare.
- Sharing: rivals.lua builds a table H of the header's names and puts it at `package.loaded["rivalshared"]`; each
  module reads what it uses from it into its own locals at load, so moved code is unchanged. Modules load in
  dependency order (crews, ships, bodies, combat) and the functions a later module uses are added to H as each loads.
  `X` (main's context) and `S` (per-raid state) change at runtime, so they reach the modules through `M.bind(X, S)`,
  called by `shareState()` after `R.init` sets X, after a new raid's S, and in `R.reset`. Ships' `AIMED` table is reset
  per raid through `Ships.resetAimed()`.
- In rivals.lua, uses of moved names go through the module (`Ships.flyTo`, `Combat.engage`...): 152 call sites, found by
  scope analysis so locals of the same name were left alone. Note the Breaching pods section has its own
  `weighted(w)` (a map of weights), which shadows the header's `weighted(list)`; it stays inside rivalcombat.lua.
- Checked: luacheck (all 5 files 120+ spare); a scope-aware free-name scan (no name became a global; `package` is new
  and intended); every line of the old file is in the new ones, apart from the rewritten call sites and R.reset's
  shareState(); under lupa with UE4SS stubbed, old and new export the same 254 `R` keys, register the same 4 hooks,
  and run R.init / R.reset cleanly.

## The slim installer zip (2026-11-20; tools/release/bootstrap.py, install.ps1, build_release.py write_installer)
- Ask (user): a new player shouldn't have to download eight zips; a small launcher-only download with an install option
  should fetch the rest from the latest release. Build 17's assets: the main zip 5 MB, seven -deps- zips 48 MB.
- Already there before this: a folder with only the main zip has its deps.json, and the launcher's start-up check
  (check_update -> stale_deps(installed_deps()) -> start_repair) downloads the missing dependency parts from that
  build's own release. So only "start from nothing" was missing.
- Now: MaraudersOffline-<build>-installer.zip (13 KB: Install.bat, scripts/install.ps1, find-game.ps1, bootstrap.py,
  launcher/update.py, README.txt, CREDITS.md), written by build_release.py's write_installer from the dev tree (no game
  files needed) and listed first among the uploads. install.ps1, once it has Python and the folder has no version.txt,
  runs `python -I scripts/bootstrap.py`: update.latest() -> download_update (the main zip, then every part stale_deps
  finds missing: all of them in an empty folder; each checked against GitHub's SHA-256) -> update.install (rollback on
  failure) -> a final stale_deps check; then the usual Pillow, game path and shortcuts. "-installer" matches neither
  update.ASSET nor DEP_ASSET (checked), so the updater never takes it for a build. bootstrap.py also ships in the full
  build (scripts/bootstrap.py).
- Verified: the installer zip built and extracted into an empty temp folder; bootstrap.py there downloaded build 17's 8
  zips (61 MB), installed public-test-20261120.17 (version.txt, UE4SS.dll, assets/female/ in place) and found no stale
  part. install.ps1 parses. Not tested: Install.bat end to end from the installer zip (it makes desktop and Start menu
  shortcuts and asks questions: not run on this machine), Linux (install.sh doesn't bootstrap: Linux players still take
  the zips by hand), a build published with the installer zip on it (needs the pak key to build).

## Key reference (#389)
- 2026-11-24, #389 first pass: `keyhelp.lua`, F1 toggles a panel listing the mod's keys (F1 was unbound; checked every
  `RegisterKeyBind` in the mod). Built like deathscreen.lua's panel (DebugInfo_Widget host, Border + TextBlocks),
  dropped on world change, never rooted. Its KEYS table, README's Controls table and the launcher's CONTROLS list must
  be kept in step by hand. First-use hints (from the issue) not done. NOT tested in game.
- 2026-11-24 update: F1 is the game's Voice01 (F1-F8 are its voice lines, which NPCs react to), so the list opens from
  the F9 menu's "Key list" button instead (debugactions.lua, closes the debug menu). KEYS follows the new layout of the
  key move PR (F9 debug, F10 AI, F11 crew, body in F9). Not tested in game.
- 2026-11-25, #389 first-use hints: `hints.lua`, called from main.lua's update after `Lobby.tick` (no new main local:
  `require("hints")` inline). Five hints (lobby, raid on foot, helm via `ShipSpeed.atHelm`, station mine via
  `Defuse.nearStation()`, crew via `Hire.crewCount()`), queued, one at a time for 8 s in a keyhelp-style panel. Seen ids
  in `<backend>/saves/<active save>/hints_seen.txt` (same save lookup as rivalcrews' baron_streak), else next to the
  backend. Switch `HINTS` (features.lua, Features tab). A failed show isn't written, so it retries next world. NOT tested
  in game: panel position (40,80) over the HUD, that `pc.Pawn` is set on foot in raids, the crew hint firing in the lobby.

## Lua structure: no module globals, lobby.lua, census.lua (2026-11-22; luacheck and greps only, NOT tested in game)
Stacked on the Lua hot-paths branch (PR #377). Behaviour meant to be unchanged.
- No module globals: main.lua's `CrewLobby, Hire, Crew, PveMapPick, PveGuild, Conditions, Minefield, Civilians,
  Missions` are forward-declared locals now (next to `Quit, GameSettings...`). The modules that read them as globals
  `require` them instead (plain modules, no init-order dependency, no require cycles): launch.lua (mappick, conditions,
  hire), lobbylabel.lua (mappick, guild), mappick.lua (conditions), bots.lua and space.lua (crew). Their `if X then`
  nil guards are kept. `raid` was already local; every reader gets it by setRaid/shareRaid or a `raid()` getter.
  Checked with a small free-name scanner (scratch script: tokenizes each file, tracks local scopes, prints names read
  or written that aren't declared): only the UE4SS API (FindAllOf, FName, RegisterHook...) is left, plus one false
  positive (`taken` in tuning.lua's repeat...until).
- Trivial `local function valid(o) return X.valid(o) end` (and lib/dist) wrappers became locals set from ctx in
  `init` in botdamage, crew, crewlobby, deathscreen, defuse, gunseat, minimap, missions. Not in rivals.lua: its `H`
  table hands `valid/lib/dist` to the rival* modules at load time, before init, so the wrappers stay there.
- lobby.lua: the main-menu block of main.lua's update moved verbatim (captain button hook, player level for gearscale,
  Hire.lobby / Hire.leftLobby, stash rows and grid, the lobby character's outfit, the splash sweep), with the STASH_*
  constants and gearscale's require. Called as `Lobby.tick(pc, age, inMenu)` at the same point in update; it reads
  `raid` via shareRaid and gets pve_stash_rows as `ctx.stashRows`.
- census.lua: per-world (raid.world) lists of FindAllOf results, `all(cls[, maxAge])`, `refresh(cls)`, valid() filtered
  on read. playareas.findAll is now `Census.all(cls, Census.FRESH)` (FRESH = 3 s, its old cache window), and rivals.lua's
  station survey (NavMeshBoundsVolume, airlocks, LevelStreamingVolume, PlayerStart, RaidSpaceshipInside,
  RaidDockingComponent, RaidFrigateStationDock, aiStarts) plus minimap.lua's survey, surveyShip and homeInside use the
  same call. So a class scanned less than 3 s ago is shared, anything older is scanned again: retries (minimap's
  SURVEY_RETRY is 5 s) still see actors that streamed in. One difference: rivals' survey could now reuse a scan up to
  3 s old instead of always scanning fresh (the same window playareas already accepted). Left alone: the gate rescans
  (minimap), RaidFrigateIntSpawn and node turrets (rivals), which keep their own cadence.
- main.lua: 115 of 200 locals in use before, 121 after (luacheck: 85 -> 79 to spare).
- Verified: luacheck on every changed file; the free-name scan above; grep for each module name. NOT run in game.
- In-game checklist: lobby (stash grid height with a stash_rows save, the character's outfit after F2, splash, START
  RAID label, map/condition picker, guild page, crew stands); space map (rival crews launch and dock, minimap stations,
  airlocks and your ship's plan, civilians, mines); a raid start (input on arrival, loadout) and an extraction back to
  the lobby (crew wages).

## Mod keys off the game's voice lines (2026-11-24)
- The game binds Voice01-08 to F1-F8 (Saved/Config/WindowsNoEditor/Input.ini ActionMappings); NPCs react to those lines
  (#417 pity idea). Mod keys on F2, F3, F6 also played a line, and took the keys from players who use the voices.
  F9-F12 are unbound in the game; Steam's screenshot default is F12.
- Now: F10 AI tuning (was F3), F11 crew (was F6), F9 debug unchanged; your body (was F2) is a button in the F9 menu
  ("Your body: woman/man"); bridge/female_toggle still works. Every player-facing mention (in-game labels, launcher
  CONTROLS and settings text, README, release README.txt, raid_conditions.txt) says F10/F11; NOTES and CHANGELOG keep
  the old keys as history. Tested: launcher test_ui (16 OK), luacheck, ruff. Not tested in game: that F10/F11 reach
  UE4SS's RegisterKeyBind in the game window (F11 isn't a fullscreen toggle in a shipping build, per Input.ini; not seen
  run).
- 2026-11-25: the stock UE4SS ConsoleEnablerMod (enabled in config/mods.txt) set the game console's key to F10, so F10
  opened the console as well as the AI settings (log "[ConsoleEnabler] ConsoleKey[1]: F10"). It now uses Tilde (`).
  Fixed in PvEDirector (tools/ue4ss is the downloaded UE4SS, gitignored): keyhelp.lua consoleKey, every 5 s, puts
  InputSettings.ConsoleKeys[1] back on Tilde when it reads F10.

## Upstream ship fixes to overwrite after our work (2026-11-21)
- Decision (Chandler): keep our version of the ship stuff. Upstream (HaywireHayley / dmchaledev, builds 17 and 18, issue #70)
  shipped ship fixes that are invented or lazy and conflict with ours. Local master was moved up to upstream/master 205d883 on 2026-11-22 (the turret fix is on fix/ship-turrets);
  our ship work still has to land. When we merge, overwrite the items below with fixes built on how the game works.
  DO NOT FORGET: this list is the follow up.
- 1. Torch ship repair (blowtorch.lua repair(), PR #282 and #284). Invented numbers (hull +25 a second, a part mended in 4 s, the
  part nearest the aim within 3 m and 80 cm), and it writes MainHullHealth and the part's Health itself. The game's own data: the
  cooked defaults of Base_BlowTorch have ShipPartRepairAmount 100.0 and Base_FireExtinguisher 2.0 with RepairGun true (read with
  tools/offline-audit/ueprops.py), and they act on ship parts. No hull repair function name exists in the packed Blueprints
  (native code not checked). Their own note says the native torch repair never lands offline (8 s of torch left the pipe at 0)
  and they never found why: they replaced it. The real job is finding that gap (the torch's hit path to the part), then the
  game's 100 and 2 apply on their own.
- 2. A broken state on wrecks (rivalcombat.lua pairInterior). A hull already at 0 when its interior is made gets its life support
  pipe set to Health 0 and LifeSupportDestroyed on hull and interior, so taking the wreck means repairing it. That keeps a broken
  state alive. It belongs with our open bug "two ships already destroyed at raid start" (needs a fresh raid and a read only ship
  state dump): find why a ship starts at 0, do not build a mechanic on it.
- 3. Interceptor walls (their NOTES section "A taken ship's turrets for your gunner; the interceptor walls"). They call it "not
  reproduced" and left the Light Interceptor on the Default Scout interior. Ours moves the interceptors to FrigateInside_Strike
  (rivals.lua HULLS, backup/pre-interceptor-strike): untested in game, and the AI interceptor interior look/visit/back probes
  (bridge/ai_interior_*.lua.ready) are still not run. Not fixed upstream, so still ours to fix.
- 4. Your gunner on a taken ship (rivalcombat.lua checkStolen, rivals.lua shipTurrets, S.stolenTurrets). Works only in the raid
  where you took the ship; a ship taken in a later raid is not covered (their own note), and a hired gunner firing was not seen.
- Merge by hand when the time comes: main.lua, rivals.lua, rivalcombat.lua, debugactions.lua and interiors.lua changed upstream
  and overlap ours (boost, sky hide, god mode last helm rule, Strike interiors). shipspeed.lua and skyhide.lua are ours alone.
- Related and still open on our side: pod flash, extinguisher damage, why the native impact TakeDamage never lands (turret damage is
  worked around on fix/ship-turrets, see NOTES there).

## Stock backups and odd game paths (2026-12-25)
- mode.ps1 / pvemode.py kept the first backup of pgos_config.ini and the intro for good, so `online` could put back files
  from before a game update, or a modded copy. Backups are now retaken whenever the folder holds the game's own files, and
  never from ours. With no good backup, `offline` stops, and `online` still removes the mod but says to verify in Steam.
- Game paths with non-English letters (read as ANSI) or [brackets] (wildcards) broke the PowerShell scripts: `-LiteralPath`
  and `-Encoding UTF8` throughout.
- Checked outside the game only: a script that fails before the change and passes after it, plus the repo's own tests.

## Fan intro: the gritty cut (2026-12-25)
- The first Sculta intro read as cartoony: a bright red tug with white tiles, a teal nebula, flat paint. Same 21 s story, timing,
  voice and music; new look: a riveted gunboat, a near-black sky with one hard cold sun, a dark red planet, smoke-and-flame exhaust.
- `tools/intro/wear.py` paints the maps (steel, rust, soot, the hull number, the skull on the doors); `fetch_textures.py` downloads three
  CC0 photo sets from ambientCG, which `make_shots.py` lays over the paint. The images stay out of the repo.
- `build.py` needs a Sculta built from its 2026-12-25 main or later (photo textures, lamp shadows). `--no-paint` skips the slow
  repaint. Frames render in batches of 30 with one retry, because long runs can end with "memory allocation failed".
- Path tracing (`--photoreal`) was tried and dropped: 11-54 s a frame at 32 samples and 23-92 s at 96, against 2-3 s, for a small gain.
