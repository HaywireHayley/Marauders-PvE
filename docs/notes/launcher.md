# Launcher and settings

The launcher, saves, settings pages, window mode, raid length, stash size and crew gear.

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Launcher and saves (2026-11-07)
- launcher/launcher.pyw (tkinter, trailer style) + launcher/saves.py. Marauders Offline.lnk here and on the desktop. backend/saves/<id>/{state.json, meta.json, before-last-raid.json}. Play copies a save to backend/state.json (stand-in and scripts still use that path), backend/active_save.txt names it, and closing the game copies it back, stops the stand-in and goes to stock (backend/last_game.log keeps the UE4SS log). Started by launcher: cleanup waits until the game has been seen, or it kills the backend during boot (first version did: "connecting to backend" crash).
- New save: capture seed with stats, XP, factions, skills, cosmetics and stash reset, keeps Body01/Head01/voice gifts, adds a P08, ammo, bandages, 10,000 cash. Seed's contracts stay as they were. Cheat: state["cheat"], stand-in forces cash to 999999999 on every write; stash from assets/saves/items.json (tools/offline-audit/itemsizes.py; row+0x14 is u8 col,row).
- Contract board refresh (2026-11-24, #333, not tested in game): once per stand-in run, masterstartfunction moves playerstats contractstarttime back 8 days (nakama_standin.refresh_board) so the client should roll a new board; skipped when the board's fields after the six rows aren't all zero (their meaning isn't decoded: maybe progress/payout), and when config/contract_refresh.txt says "off". New saves get the same backdated start time instead of the seed's (the ContractTable dump, bridge/contracts_table.txt, isn't in the repo, so the board itself isn't rolled here). Unverified: that the client re-rolls on an old start time at all. Tests: tools/test_standin_flow.py.
- Kits (2026-11-24, #385, not tested in game): launcher KITS button (beside Give items) sells the presets in config/kits.json. saves.kits() prices each kit as the sum of gear.lua prices (parsed in Python from its `{ "Row", price` entries, so gear.lua stays the one price list; ammo, which gear.lua doesn't list, uses items.json's price) x KIT_MARKUP 1.15; VENDOR_PRICE and faction-level unlocks are not applied. saves.buy_kit places every item with the give() grid code into the in-memory state first and writes once, taking cash last: short cash, a full stash or the save being active (active_save.txt) cost nothing. Cheat saves don't pay. Tests: launcher/test_ui.py Kits (enough/short cash, full stash, in play, every row real and priced). Unverified: that the game shows the bought items at the next login (it should: same strings give() writes).
- Double stash: config/stash_rows.txt (written on activate, per save). pve_stash_rows sets the InventoryContainerSizes TMap (32-byte elements at comp+0x128, size at +0x10); the grid widget has its own InventoryGridSize and builds at menu start, so main.lua rebuilds it (ClearChildren, InventorySlots:Empty, InitializeGrid) before items land. 59 items, 28 below row 15, all placed.
- Voice lines must not load during map travel: crash at bad RIP through UE4SS hook, in raid load. They now load only in the menu, 3 a frame, not while a match is pending. Lines not loaded are skipped.
- bridge/menu.sh waits for the splash before Play (fixed sleeps crash in nakama-cpp). rt.sh/zone_test.sh use backend/state.before-voice-model-work.json.
- Waist: width 0.885 at z108, 0.905 at z120, depth 0.86/0.9. Not looked at in game.

- Arms (2026-11-07): ANSUR II medians (ergoassessment.cam ANSUR II explorer), taken at equal height: biceps/forearm 0.92, wrist 0.95, neck 0.90, calf 1.03. make_female slims each arm around its bind-pose centreline (ARM_Z/ARM_Y), 0.88 at the shoulder to 0.97 at the hand; neck 0.9-0.96; calf 1.03. Checked on the lit lobby character, male vs female.
- Hands (2026-11-20, #35): the women's fingers were mangled. Two causes, both in make_female.female(). (1) The arm
  branch only took z > 100, but the hands hang across it (bind pose: hand mesh at |x| 52-69, z 93-112), so the top of a
  hand got the arm shift (+2.2 across) and the bottom the waist/hip WIDTH (-1.4 .. +2.0): fingers torn up to 3.6 apart.
  (2) Any move of a hand vertex at all: the skeleton is the man's, so moved skin sits off its finger bones (fingers looked
  longer and missed the weapon grips in first person). Now WRIST fades the whole reshape out from |x| 36 to 52, and the
  hands are the man's vertices exactly (checked on Bandit: every hand vertex unmoved). Wrist width is now male; the
  forearm takes back the arm's 2.2 shift over 16 units. Scanned every listed mesh: below z 100 nothing but the hands
  reaches past |x| 30. Verified by the user in first person (fingers on the rifle match the man's). Not looked at: the
  lobby stands (#151 may be a different cause), bots up close.
- Not changed: `math.copysign(TORSO * (shoulder - 1), x)` drops the sign, so the arms move OUT 2.2 where the comment
  says in. The shoulders were tuned by eye with it in place; fixing it moves the arms in ~4.4.
- Bust 8.3, waist width 0.91/0.925, depth 0.885/0.915 (user, 2026-11-07).
- PLAY preflight (2026-11-15): launch-offline.ps1's output used to be thrown away, so a wrong config/game_path.txt, a
  missing tools/ue4ss or Steam not running all showed as "The game didn't start" after START_TIMEOUT (90 s). launcher.pyw
  preflight() checks the game exe, tools/ue4ss (dwmapi.dll, UE4SS.dll, Mods) and steam.exe first; if the script still
  fails, the status line shows its first error line and the launcher tidies up at once.
- Update check (2026-11-16): the release zip now ships `version.txt` (`public-test-<build>`, written by
  build_release.py). launcher/update.py asks `api.github.com/repos/HaywireHayley/Marauders-PvE/releases/latest` (6 s
  timeout, background thread, fixed User-Agent, nothing about the player) and compares tags as (YYYYMMDD, .N; no suffix
  = 1). Newer -> a "! UPDATE TO BUILD ..." badge top right; same/older, offline, rate-limited or no version.txt (dev
  checkout, builds 1-3) -> nothing. Toggle "Check for new builds" -> config/update_check.txt (missing = on). UPDATE
  downloads the MaraudersOffline-*.zip asset to %TEMP%, checks it against the asset's `digest` (sha256 from the GitHub
  API; no digest -> no UPDATE button, only "What's new"), then writes the zip's files over the folder. Kept if they
  already exist: config/* except mods.txt and UE4SS-settings.ini (shipped, not player settings), bridge/*,
  backend/saves/*, backend/state*.json, cover/* (cover.lua appends the player's own points). Files the zip doesn't
  hold (saves, logs, loadout) aren't touched. Every replaced file is backed up first and restored if a write fails
  (tested with a read-only UE4SS.dll). Files removed from a later release stay behind (harmless so far). Builds 1-3
  have no update.py, so those players update by hand once.
  - Dependencies (2026-11-20, after #35): since build 20261119 UE4SS.dll and the female meshes are only in the
    `-deps-*.zip` assets, so an update never brought a remade mesh (the #35 hand fix would have reached nobody who
    updates). The release zip now holds `deps.json` (part name -> {file: sha256}, written by build_release.py
    package()). The updater reads it from the downloaded zip, hashes the files here and downloads only the parts that
    differ (each checked against its GitHub digest), then installs them all as one (shared backup and rollback). The
    launcher's startup check also repairs: if the installed deps.json doesn't match the files (a build-15-or-older
    launcher installed the main zip only, or files went missing) it fetches those parts from the installed build's own
    release (`releases/tags/<tag>`), with PLAY off meanwhile. So the first release with deps.json reaches players in
    two steps: the old launcher installs the main zip, the restarted new one fetches the parts. Tested with fake
    releases (file:// URLs: changed part only, unchanged build = main zip only, repair, damaged and missing part) and
    the real 20261120.15 release's asset list; not yet against a real published release or in the launcher window.
- Launcher audit fixes (2026-11-16):
  - One launcher at a time: a named mutex (Local\MaraudersOfflineLauncher, single_instance() in launcher.pyw). Before,
    a second launcher opened between PLAY and the game appearing ran settle(): it filed state.json away before the
    raid and removed active_save.txt, so when the game closed the first launcher had nothing to put back, and the
    next activate() overwrote that raid. A second launch now brings the first window forward and exits. The updater's
    restart passes --after-update, which waits up to 15 s for the old launcher to exit.
  - Closing the launcher while the game runs asks first, and while it's saving it's refused. If it was closed anyway,
    the next start finishes the job: with the game still running it watches it as if PLAY had started it, otherwise
    it settles the save, keeps the log and runs mode.ps1 online, with PLAY off until that's done. Before, the game
    folder stayed in offline mode.
  - Save names that are Windows device names (con, prn, aux, nul, com0-9, lpt0-9) get "-save" on their folder:
    "Nul" made the folder but no files, and the new-save dialog closed with nothing made. Create errors now show
    in the dialog.
  - Copies into a save slot (settle, activate, undo, adopt) go through saves._copy (.tmp + os.replace), so a
    crash mid-copy can't cut a save off. A save whose meta.json or state.json can't be read is listed as DAMAGED
    (only Delete works) instead of silently vanishing from the list.
  - Settings boxes write through App.write_setting, which says so on the status line if the file can't be written.
  Tested outside the game: saves.py and the launcher with stubbed game/PowerShell (26 checks), and real launcher
  processes for the single-instance cases.
- Stand-in start and windowed size (2026-11-16, issue #75): launch-offline.ps1 started the stand-in with
  `Start-Process python -ArgumentList '-I', <path>`. Windows PowerShell joins -ArgumentList with plain spaces and no
  quotes, so with a space anywhere in the install path Python got a cut-off path and exited. Nothing checked, so the
  game sat on CONNECTING TO BACKEND forever. Reproduced on a folder named "with space"; re-extracting to a plain
  path "fixed" it, as the reporter found. Now scripts/launch-helpers.ps1 Start-Standin quotes the path, waits up to
  15 s for 127.0.0.1:7350 to accept a connection, and otherwise fails PLAY with a reason. The reason is the last line
  of backend/standin_err.log, where nakama_standin.py now writes a startup crash (port, state.json, no write access),
  or a timeout. Don't use Start-Process -Redirect* for it: that turns on handle inheritance, the stand-in keeps the
  launcher's stdout pipe, and the launcher's ps() call never returns. The stand-in now starts before mode.ps1 offline,
  so a failed start leaves the game stock.
  Windowed mode was a fixed -ResX=1600 -ResY=900, which ran off a 1366x768 screen. Get-WindowedSize uses 1600x900 when
  it fits, else the biggest 16:9 within 90% of the width and (height - 120) for the title bar and taskbar, in steps of 16,
  960x540 at least (1366x768 -> 1152x648). It reads the first video controller, so on two monitors it's sized for the
  first.
- New saves start as a new live account did (2026-11-16, issue #56). On the first login of an account with no
  social/created (the seed has none, so every fresh save), the game runs its new-player setup: it writes
  social/created + accouttype, adds 65,000 credits (statChangeArray TotalCash) and a 34-item kit (2 KlobbSMG, 3
  Mat49Rifle + 2 wooden stocks, 3 BrodieHelmet, M1FlakChest, 2 LeatherJerkinChest, 2 LightBag, SmallContainer,
  BasicSupplyDrop, 2 HuntingKnife, a P08, 9 x 32Ammo, 2 x 9mmAmmo, 7 BandageAid), and opens the Guide (its YouTube
  video can't load offline). The launcher used to add START_CASH 10,000 and its own P08 kit as well: the lobby showed
  10,000, then 75,000 after the first stash refresh. Now START_CASH = 0 and the launcher kit is gone (saves.py), so a
  normal save gets exactly the game's start; cheat saves are marked as set up (_set_up_already) so the kit doesn't land
  on their packed stash. Tested: fresh normal save 0 / 3 items -> after login 65,000 / 37 items, lobby shows 65,000
  straight away; fresh cheat save 999,999,999 / 32 items -> unchanged, no setup writes in server.log.
  Gear and money apart (2026-11-19, #204): NEW SAVE has two boxes, "Start with lots of gear" and "Infinite money".
  saves.create(name, gear, money, rows): gear = packed stash + _set_up_already, and since that also skips the
  setup's 65,000 credits, saves.NEW_PLAYER_CASH is written instead; money = state["cheat"] + CHEAT_CASH (the stand-in
  forces cash on every write, so the setup's own cash write on a money-only save's first login is overwritten too).
  meta "cheat" still means infinite money (CHEAT tag, panel toggle); meta "gear" is a record only. pvemode.py new
  takes --gear / --money (--cheat = both). Tested: launcher/test_ui.py makes all four combinations through the dialog
  and checks stash, cash, setup marker, meta and the list tag. Not run in game (the stand-in path is unchanged).
  The new-player Guide (Guide_Widget_C:FreshAccount_RunGuide; a popup on the game instance, not the lobby's embedded
  Guide_Widget) is closed by lobbylabel.lua with ForceCloseTheGuideWidget if it shows within 60 s of the session's
  first lobby (it opened ~15 s in). Tested on a fresh save: "lobby: closed the new-player guide", clean lobby.

**Levels in the launcher (2026-11-27, #561).** The Give items dialog also sets player level and trader XP, so a lost save can be rebuilt. lobby.lua writes the game's XP table (`GetXPForLevel(1..)`, comma list) to `config/xp_levels.txt` the first time it reads the level in the menu; the launcher turns a level into XP with it (level n = XP >= table[n], new player is level 0), or edits raw XP until that file exists. `factions` is `a-b-c-d-e` faction XP; the trader order shown (United, Republic, Kingdom, Pirate, Guild, from DT_FactionShops) is **assumed, not checked**, and the faction XP needed per trader level is unknown (MAX writes 999999 each). Tested with a scratch script and test_ui.py; not in game.
**Damaged saves (2026-11-27, #555).** `saves.listing()` called a save DAMAGED when only meta.json was missing or broken; it now writes a plain meta.json (name from the folder, cheat off) and lists the save normally. When state.json itself doesn't read but the slot's `before-last-raid.json` does, Undo last raid stays enabled and restores it; the broken state.json is kept as `state.damaged.json` for diagnosis. Tested with a scratch script (meta missing, state truncated with and without a before-raid copy) and `launcher/test_ui.py` (30 ok). What actually damaged spacedork_'s save is still unknown (needs their folder).

## F3/F9 in the lobby, borderless fullscreen (2026-11-09)
- F3/F9 did nothing in the lobby: they looked up FindFirstOf("MainPlayerController_C"), and the lobby's controller is
  MenuPlayerController_C (in a raid it could also be the last map's). Now F3/F6/F9 all use Hire.lastPc() (the ticking
  controller), each closes the other two, and Tuning/Debug tick from every ticker like the crew menu. Closing in the lobby
  gives the lobby its mouse UI back (menuClosed in main.lua); Z-order 5000/5010 so they draw over the lobby pages.
  Bridge-flag path (bridge/menu_toggle, debug_cmd) unchanged. Real key presses still NOT tested after this change.
- Launcher "Borderless fullscreen" box -> config/window_mode.txt (borderless|windowed). launch-offline.ps1: borderless
  writes FullscreenMode=1 (+ desktop resolution from Win32_VideoController) into %LOCALAPPDATA%/RaidGame/Saved/Config/
  WindowsNoEditor/GameUserSettings.ini and drops -windowed/-ResX/-ResY; windowed keeps the old 1600x900 args.
  Superseded 2026-11-20 (#292), see "Window mode lives in VideoSettings.sav" below.
- Window mode lives in VideoSettings.sav (2026-11-20, issue #292; scripts/videosettings.py, launch-offline.ps1).
  Players: loading into a raid put the game back into a small window, and fullscreen picked in the raid's Settings
  reverted. Cause: the game keeps its own video settings in Saved/SaveGames/VideoSettings.sav (SG_VideoSettings_C:
  ScreenResolution IntPoint, EWindowMode as a ByteProperty holding the enum's name, MotionBlur, FovModifier, UIScale,
  VideoVersion) and applies them over GameUserSettings.ini at start-up (it rewrote the borderless box's ini values to
  FullscreenMode=0 1920x1080 from the save, so that box likely never did much once a save existed). The only thing that
  made the window windowed was -windowed -ResX -ResY, and UE4 re-applies command-line overrides whenever settings are
  applied. Now launch-offline.ps1 passes no window switches; videosettings.py rewrites those two properties in the save
  (exact round trip checked on a real save) and only when the launcher's choice ("<mode> <W>x<H>") differs from
  config/window_applied.txt, so a choice made in the game's Settings afterwards stays. No save yet (first run): the
  game's default, applied from the next launch. launch-joiner.ps1 (second instance on one PC) keeps the switches: both
  instances share the one save.
  Tested in game: launch -> UnrealWindow 1616x939 with a caption, GameUserSettings FullscreenMode 2 1600x900;
  SetFullscreenMode(1) + ApplySettings(false) -> 1920x1080 popup, still so after `open /Game/Maps/MainMenu`.
  Same steps with the old `-windowed -ResX=1600 -ResY=900`: the map load put it back to the 1616x939 captioned window
  while GameUserSettings still said FullscreenMode 1 (the bug, reproduced).
  Not tested: a real raid load, the game's own Settings menu by mouse, a fresh install with no save.
- F9 gun and ammo picker (2026-11-16, debuggive.lua; Debug.addActions appends its rows): Gun: <name> (click = next),
  Previous gun, Give me the <gun>; Ammo: <name> (click = next), Give me <stack> <ammo>. In a raid, on foot. Rows,
  kinds (0 long gun, 1 pistol) and magazines / stacks are from assets/saves/items.json (12 of 45 magazines I had
  typed from memory were wrong; Klobb and Sawed-off are type 1, so pistol slot). Both go through
  SIGISPlayerController:Server_AwsN_EquippedItemsReturned, the loadout path: one item string
  "<id>-<Row>-<Stack>-100-<Col>-<Row>-0-<Container>" registers the item, spawns the weapon, loads it and equips it,
  mid-raid too. Guns: first free of Prim, Sec (Pistol for type 1), read from StashedItems' MotherItemGUID; a second
  gun into a taken slot (tried by bridge) left the first in your hands with its item hidden behind the new one, so
  a full set is refused. Ammo: first free PocketLeft/PocketRight cell (ItemInSlot.Column/Row).
  Tested via bridge/debug_cmd: M45 36 -> Prim, Thompson 30 -> Sec, third gun "No free gun slot", SPP-1 4 -> Pistol,
  second pistol refused, 60 9mm and 60 .45 in separate left-pocket cells; the inventory screen showed all of it.

## Settings on the title screen and in the lobby (2026-11-21, issue #293; mods/PvEDirector/Scripts/gamesettings.lua)
Players could reach the game's Settings only from the pause menu in a raid.
- The Settings widget already exists outside a raid: SIGIS_MainOverlay_C ("In Game Overlay Menu", on the game instance,
  so it lasts the session) holds SIGIS_Options (collapsed) with tabs MM_GenericTabBtn_Video/Audio/Gameplay/Social/
  Controls/MISC and pages WB_Options_Video/Audio/Gameplay/Social/Controls/Misc. Its lobby button,
  MM_SecondaryOptionsBtns_Settings (Which_SecondaryOptions = 1), is in the collapsed Border_BottomBar_Old.
- Called from Lua (bridge), none of these opened it: overlay SwitchToOptions (Lua error, a UE4SS error object),
  OptionsPressed (ran, nothing shown), SIGIS_MasterMenu_C:SwitchToOptions (error), the hidden button's
  BndEvt__Btn_Main_..._OnButtonClickedEvent (ran, nothing), Switch_Options_State with 0 or 1 args (error). UFunction
  ForEachProperty also failed on these functions, so their parameters weren't read.
- What works: SIGIS_Options:SetVisibility(0), the Video page SetVisibility(4) and
  WB_Options_Video:InitializeVideoSettings() (until then Resolution, Window Mode and UI Scale are empty dropdowns).
  Then real clicks on its tabs switch pages, and its X (BndEvt__BACKBTN_...) collapses it. A change made there
  (Motion Blur) was written to SaveGames/VideoSettings.sav when it closed.
- gamesettings.lua: a SETTINGS button on the title screen (SIGIS_LoginWidget_C, a copy of MM_GenericSmallBtn01_Exit
  plus a Spacer, after PLAY), and a SETTINGS tab after SOCIAL in the lobby's top bar (as quit.lua's QUIT,
  Which_CoreMenuState 99). Clicks are polled (Btn_Main:IsPressed, a release after a press).
- UPanelWidget InsertChildAt / ShiftChild aren't Blueprint functions, so UE4SS can't call them. Putting a widget
  mid-row means taking the later children out and adding them back. Done to the title row, PLAY then no longer
  started the game; so the title button goes at the end, and the lobby tab only moves our own QUIT tab (state 99).
- A synthetic click needs the cursor already over the button (a first click right after moving there did nothing)
  and a press held long enough for a poll to see it (250 ms worked, 80 ms was missed). The helper process must be
  DPI-aware (SetProcessDPIAware) or its cursor coordinates are scaled; Slate also wants real mouse-move events
  (mouse_event MOVE), SetCursorPos alone isn't seen.
- The lobby top bar (HorizontalBox_Core_MM_Tabs) is centred, and the money readout starts right where its five 180-wide
  tabs end: QUIT alone already ran into the "$", and with SETTINGS too, QUIT went under the money. All tabs in the bar
  are now 130 wide (WidthToUse + PreConstruct(false)). PreConstruct and a take-out-and-add-back both clear our tabs'
  labels (the designer text is empty), so labels are read first and set again.
- Tested in game, 2026-11-21, on a throwaway save (stutter-test-295): title row EXIT · PLAY · SETTINGS and PLAY
  starts the lobby; lobby bar LOADOUT TRADE PLAY CONTRACTS SOCIAL SETTINGS QUIT, all labelled, clear of the money;
  SETTINGS opens Settings over the blurred lobby, X closes it, TRADE works after; QUIT's first click still arms it
  (SURE?). Not tested: Settings in the lobby after a raid, gamepad.

## Raid length from the launcher (issue 159, 2026-11-18; raidtime.lua, launcher "Raid length")
- The raid's countdown: RaidGameState.RemainingTime (seconds) and bTimerPaused; RaidGameMode (gs.AuthorityGameMode,
  also for the SpaceGameMode_C subclass) RoundTime 1500 (25 min), WarmupTime 15, GameOverideTime 0,
  TimeTillEvacSpawn 300 (space gate). GameState.ElapsedTime doesn't match the round (128 vs 175 s gone), don't use it.
- During the warmup RemainingTime holds the warmup's 15 s countdown, and the round then restarts it from RoundTime.
  Writing RemainingTime or pausing in the warmup is wrong: a length came out wrong, and a pause would hold the warmup.
- raidtime.lua: config/raid_length.txt = minutes (5-240) | "default" | "none". Sets gm.RoundTime at once; once
  RemainingTime > WarmupTime + 1 the round is running: "none" sets bTimerPaused; a raid first seen already running
  gets the time gone carried onto the new length. Once per raid (raid.lengthSet).
- Launcher: a "Raid length" slider (25 min default, 15, 30, 45, 60, 90, 120, no limit). Both sliders are one row now
  (label, slider, value): with the new one the settings column clipped at 150 % scaling.
- Tested in game (Space_Solo_01, relaunched each time): 60 -> "raid length: 60 min", 3541 s left a minute in, RoundTime
  3600; 15 -> 883 s left at the round start, RoundTime 900; none -> paused at 1488 s and still 1488 ten seconds later,
  raid started normally. Hand-written RemainingTime 2700 counted down (2693 after 7 s). launcher/test_ui.py 12/12.
  NOT tested: a land map, what happens when a set length runs out (#159 noted one process exit at timer end), whether
  the space gate's arrival depends on the round time.

## Launcher SETTINGS page and presets (2026-11-21, #324; launcher tested headless, NOT in game)
Inspired by SPT's SVM: every F3 setting before a raid, with presets to save, share and load.
- The mod stays the owner of the settings. `tuning.lua writeSchema` writes `config/settings_schema.json` at every start
  (each tab and row: id, label, min, max, step, default, help; and each difficulty level's values from `presetValue`).
  Defaults are the tables' values taken before the saved file or a raid condition is applied.
- `launcher/settings.py` reads the schema and edits the same files F3 does: `config/ai_tuning.txt` (only values that
  differ from the default; ids the schema doesn't know are kept) and `config/ai_presets.txt` (F3's Saved setups). A
  shared preset is one `[name]` block with a `# Marauders Offline settings preset` header line.
- `launcher.pyw show_settings`: tabs on the left, sliders with a Default button and help on the right, difficulty
  buttons and My presets (Load, Save as, Delete, Export, Import) on top, Reset this tab / Reset all. Each change is
  written at once. The game reads the file when it starts; F3 changes things live in a raid.
- Before the game has run once with this build there is no schema: the page says so.
- Tested: `launcher/test_ui.py` (16 OK, incl. the new settings test and every dialog on screen with the grab); the
  JSON writer checked with lupa. Not tested: a real schema from the game (179 rows) and loading the result in game.
- Feature switches (same day): `features.lua` holds 1/0 switches (death screen, lore on the loading screen and on
  arrival, minimap kill/drop/crew markers, the frames: log line). tuning.lua shows them as a "Features" tab, so F3 and
  the launcher's SETTINGS page both have them; each feature reads its switch where it runs. Not tested in game.

## Crew gear from your stash (#418, 2026-11-25; launcher Crew gear, saves.set_crew_gear, hire.lua kitOf, crew.lua)
- Discord ask: give a hired crewmate gear from the stash so they don't go in without a helmet. Done: the launcher's
  CREW GEAR dialog (beside Kits) lists the save's hired crewmates and offers, per slot (gun, helmet, chest, bag), the
  stash items gear.lua lists for that slot (guns only with an ammo row, no LPOFlamethrower: the botGuns rule, #413).
- Storage: the item leaves state.json's stash and its row goes on the crewmate's record in the save's crew.lua as
  r.gear = { gun = row, helmet = row, chest = row, bag = row }. hire.lua H.kitOf(r) lays r.gear over the rolled r.kit
  (a gun row is looked up in Gear.guns for its ammo); crew.lua muster and the hire menu's kit line use it. A promotion
  re-rolls r.kit and leaves r.gear alone. Gear is theirs until they die (H.died drops the record) or are dismissed;
  setting a slot back to "Their own kit" returns the item to the stash (fresh condition: the stash string, condition
  and attachments, isn't kept on the crewmate). Refused while the save is in play; all or nothing (no room to return
  an item = nothing changes). Undo last raid stays consistent: state.json and crew.lua roll back together.
- The launcher reads/writes crew.lua with a small reader for what hire.lua ser() writes (saves._lua_load/_lua_dump);
  checked against real Lua (lupa) for strings with quotes, backslashes and newlines.
- A chosen helmet is worn even when it doesn't fit the face (Gear.fits): the player picked it. May clip (#195 look).
- Tested: launcher/test_ui.py CrewGear (equip, swap, return, refusals, full stash, reader round trip) and the dialog
  (opens with and without crew, APPLY moves a helmet). NOT tested in game: that a crewmate spawns wearing and holding
  the chosen gear (rivalbodies equipKit with the rows), and that the mod keeps r.gear through its own saves.
- Not done from #418: crew roles.

## Stash size of an existing save (2026-11-27, #565; launcher tested headless, NOT in game)
A save's stash height lives only in its meta.json (`stash_rows`). #555's `_rebuild_meta` wrote a meta.json without it,
so a recovered save fell back to 15 rows (reported: 20 -> 15, build 45).
- `saves.rows_in_use(state)`: the rows the stash items reach (Grid footprints). `_rebuild_meta` and, for a meta.json
  with no size (already rebuilt by build 45), `_repair_rows` in `listing()` set `stash_rows` to max(15, that), capped at
  STASH_MAX; written once.
- `saves.set_stash_rows(sid, rows)`: 10-25, refused below the rows in use. Launcher: "Stash rows" + SET ROWS in the
  "Give items, cash or levels" dialog. Takes effect at the next play (activate writes config/stash_rows.txt).
- Tested: launcher/test_ui.py (31 OK, new test_stash_rows_kept_and_changed). Not tested: the game showing the new size.

## Full crew: dismiss and "comes on raids" (#359, 2026-11-27; hire.lua, launcher Crew gear; NOT tested in game)
- Report (Discord, spacedork_): with a full crew there seems to be no way to dismiss anyone or keep them out of a raid.
- Read, not reproduced: the controls never depend on a free slot. hire.lua's YOUR CREW tab builds one card per
  `CFG.MAX_CREW` (hire.lua:543) with COMES ALONG / STAYS HOME, MAKE GUNNER and DISMISS (:556-558), all shown whenever
  the crewmate exists (refresh, :600) and handled in H.tick's card loop (:777-785) with no free-slot test; only
  `hire()` (:252) and the HIRE buttons (:592) need room. The cards end at y 650 of the 896 px panel, so nothing is off
  screen. What a full crew did lose was the way in: no free "+" lobby slot to click, and the HIRE tab just greyed out
  (the same finding as the issue's closing comment; #386 asks for a proper page). The lobby's CREW tab (pvemenu.lua),
  F11 and a click on a filled slot all open YOUR CREW.
- Changes: a line under the tabs when the crew is full ("Crew full: dismiss someone on YOUR CREW to hire another" on
  HIRE; "DISMISS makes room to hire; STAYS HOME keeps one off raids" on YOUR CREW), and hire()'s refusal now says
  where to dismiss. Launcher Crew gear dialog: a "Comes on raids" checkbox per crewmate (saves.set_crew_bring writes
  `bring` in the save's crew.lua, same field the mod reads; saves.crew_gear returns it). test_ui.py CrewGear covers it.
- Checked: luacheck hire.lua (124 locals spare), py_compile, ruff, launcher/test_ui.py (32 ok). Not run in game: the
  new line's placement (PY+88, between the tabs and the first row) and a click through full-crew dismiss.

## Builds 63-66 never saw an update: version.txt without the date (2026-12-17)
- Report (Discord): build 65, the update button greyed out on UP TO DATE with build 66 out.
- Cause: those builds were made with `build_release.py 65` instead of `20261211.65`, so version.txt said
  `public-test-65`. The release tags were right. `update.build_key()` needs the date, gave None, and `newer()` read that
  as "nothing newer". Checked in the published zips: 61 and 62 are dated, 63 to 66 aren't.
- It can't be fixed from GitHub: the updater on the player's disk reads its own version.txt. Those players need one step
  by hand: version.txt's line to `public-test-20261211.65`, then reopen the launcher and UPDATE.
- Changes: `newer()` compares an undated build by its running number; a version that can't be read at all shows CAN'T
  CHECK; build_release.py refuses a name without the date (and --repackage under another name than version.txt's).
  The greyed-out button checks again when clicked, and a launcher left open checks every hour.
- After publishing, check the real thing: an unzipped previous build's `python launcher/update.py check` must say
  `behind: True`.

## Imports, undo and reports: four fixes (2026-12-25)
- Import left crew.lua behind, and with it the crew's gear. The game runs crew.lua (`dofile`), so an imported one is parsed
  and rewritten as data, never copied; one that can't be read is left out.
- Undo last raid refuses a copy that can't be read, and drops crew.lua's `raid` entry so the undone raid isn't credited.
- The report zip adds `save/live_state.json` when the game is still open (#554: the slot copy is from before the raid), and
  a locked file becomes a line of text instead of ending the report (#555). Neither explains the lost ship or the bad save.
- Checked outside the game only: a script that fails before the change and passes after it, plus the repo's own tests.

## CAN'T CHECK on build 69: GitHub changed certificate authority (2026-12-26)
- Report (Discord, two players): the button says CAN'T CHECK, checking is on, nothing blocked. One had build 65 with
  `version.txt` corrected, then unzipped 69 over it: the same.
- `api.github.com` got a new certificate dated 26 Dec 00:16 UTC, from Let's Encrypt (roots ISRG X1/X2). `github.com` itself is
  still Sectigo, so the website opens as usual. `release-assets.githubusercontent.com` (the downloads) is Let's Encrypt too.
- Python on Windows trusts only the roots already in the Windows store. Windows adds a root the first time one of its own
  programs needs it, but not for Python, so a PC that never needed ISRG's fails with CERTIFICATE_VERIFY_FAILED. `latest()`
  turned every error into None, so nobody could tell.
- Reproduced with the published build 69 by hiding the ISRG roots from Python (3.13 and 3.14). **Not confirmed on a
  player's PC**: a VPN's shared rate limit looks the same from the outside. The command in docs/RELEASING.md tells them apart.
- Changes: after a certificate error `update._open()` tries again with the system's roots plus the list inside pip (the
  installer needs pip for Pillow, so it's there); the certificate is still verified. It covers the check, the downloads and
  the installer zip. `update.last_error` says what failed: hover text on the button, the installer, `update.py check`.
- It doesn't help build 69 and older: the failing code is the one on the player's disk. They update by hand once.
- `tools/release/check_updater.py` runs shipped updaters with no Windows roots at all, before and after publishing.
