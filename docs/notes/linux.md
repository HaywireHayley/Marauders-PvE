# Linux, Steam Deck and Proton

Summary: [../LINUX.md](../LINUX.md).

Part of the research log ([index](README.md)). Sections are in the order they were written; add new ones at the end, dated, with the issue number and what was and wasn't tested.

## Linux / Steam Deck via Proton (issue 127; scripts/pvemode.py, linux/)
- Design (the issue's option B): Marauders' Steam launch option `"<project>/linux/marauders-offline.sh" %command%`
  runs `pvemode.py steam-run`, which does what the launcher's PLAY does: settle/activate the save (config/linux_save.txt
  or the last played), start the stand-in, switch the folder offline (same files as mode.ps1), then run Steam's command
  with RaidGame.exe (EAC bootstrapper) swapped for RaidGame-Win64-Shipping.exe plus -nosplash, and
  `WINEDLLOVERRIDES=dwmapi=n,b` so Wine loads UE4SS's proxy instead of its own dwmapi. On exit: stand-in stopped,
  folder back to stock, save settled. Steam supplies Proton, its prefix and steam_api.
- Unclean exits: offline() writes backup/offline_applied; every pvemode command (and steam-run first thing) puts the
  folder back when it's there and no game is running. SIGTERM/SIGINT/SIGHUP (Steam's stop) tidy up in a finally.
- Safety: `pvemode.py steam off` (config/linux_offline.txt) makes the same launch option exec Steam's command unchanged.
- pveproject.lua gets the Wine form of the project path (`Z:/home/...`): the Lua runs inside the game. pvenet.dll finds
  the project from its own module path, which Wine reports in the same form.
- Tested: scripts/test_pvemode.py on Windows and on Linux (WSL Ubuntu, Python 3.12), with a fake game folder and a fake
  Proton: play and tidy up, SIGTERM mid-game, switched off, unclean-exit recovery, libraryfolders.vdf with an SD-card
  library with a space in its path; linux/install.sh and the wrapper on a copy of the project.
- **Not tested: anything under real Proton.** Open questions in #127: does UE4SS 3.0.1 load with dwmapi=n,b, does
  pvenet's WinHTTP redirect work under Wine, does the Shipping exe start without EAC under Proton, where the prefix keeps
  Saved/ (crash reports, GameUserSettings.ini). Not done: a Linux GUI launcher (the Tk one is Windows-only), report.py
  in the prefix, a Steam Input layout.

## Linux launcher window and Deck controls (issue 127, 2026-11-18; launcher.pyw IS_WIN, pvemode.desktop_entry)
- The launcher runs on Linux. There it doesn't switch the folder or run the stand-in: Steam's launch option
  (pvemode.py steam-run) does. Its PLAY writes config/linux_save.txt, switches config/linux_offline.txt back on, and
  opens steam://rungameid/1789480 (app id from steamapps/appmanifest_1789480.acf). watch() then sees the game through
  pvemode.game_running (/proc cmdlines), and finish() waits for backup/offline_applied to go (steam-run's tidy-up),
  calling pvemode.recover() after 60 s if it's still there.
- linux_launch_option() reads every Steam user's userdata/*/config/localconfig.vdf: if Marauders' block (until its
  first "}") has no marauders-offline.sh, PLAY says to paste the launch option instead of starting the stock game. No
  config found = can't tell, PLAY goes ahead.
- Startup on Linux never settles a save (steam-run may be starting a game right then). It only recovers when the dirty
  marker is older than START_TIMEOUT (90 s) and no game runs.
- Also Linux-only: a flock in /tmp for the single instance, xdg-open for folders and steam:// links, the .ico through
  PIL + iconphoto, and no "Borderless fullscreen" box (launch-offline.ps1 applies it; on Linux the game's own video
  settings do).
- install.sh (pvemode install) adds ~/.local/share/applications/marauders-offline.desktop when Tk and Pillow import,
  else says which packages are missing.
- Deck controls: README table (back grips F6 / F3 / N / M, D-pad down B, View + D-pad K / J, right trackpad as
  mouse), set up by hand in Steam's layout editor. No .vdf layout file shipped: can't make or check one without a Deck.
- Tested: test_pvemode.py in WSL Ubuntu (15 tests, 2 new: desktop entry, launch-option check). The real launcher
  window in WSLg: opens, says why PLAY can't start with the Windows game path. Full PLAY cycle against a fake game and
  fake Steam (the dirty marker and a process named like the game for 6 s): "Steam is starting the game" -> "Saving..."
  -> "Saved", save written, launch option switch back on. Windows: launcher/test_ui.py 12/12.
  NOT tested: a real Steam / Proton / Deck, the window on a real desktop (WSLg wouldn't give a screenshot), Game Mode.

## Linux launch log, first Proton reports (#161, 2026-11-23)
- Report (Pöhlbert, CachyOS): `unable to load library steamclient64.dll` at PLAY with GE-Proton 10-34, 11-3, 11-7,
  Proton Experimental, Proton Stable and CachyOS's Proton; the stock game starts. Install output was correct.
- Ruled out here: pvenet.dll hooks only WinHTTP and name lookups (no LoadLibrary); steamclient64.dll, steam_api64.dll
  and steam_appid.txt (1789480) beside the Shipping exe are stock game files. libsteam_api.so is irrelevant: the game
  is a Windows exe under Proton, whose steamclient64 is Proton's lsteamclient bridge. The difference from a stock start
  is our swap of RaidGame.exe (EAC bootstrapper) for RaidGame-Win64-Shipping.exe in Steam's command: NOT yet known why.
- steam-run now writes backend/linux_launch.log every launch: Steam's command, Steam/Proton env (SteamAppId,
  SteamGameId, STEAM_COMPAT_*, PROTON_*, pressure-vessel paths, WINEDLLOVERRIDES), the command run, the game's and
  Proton's stdout/stderr, and the exit code. Tested by test_pvemode.py (Windows, WSL); not under real Proton.
- Second report (2026-11-23, Proton Experimental 11, CachyOS): Steam's PROTON_LOG shows our command ran
  (RaidGame-Win64-Shipping.exe, WINEDLLOVERRIDES dwmapi=n,b), dwmapi and UE4SS.dll loaded, UE4SS threw two caught C++
  exceptions, SteamAPI_Init loaded steamclient64 OK, then a message box (window class #32770 with a Button) came up and
  the game sat on it. Its text isn't in the log. UE4SS.log would say, but Folder.online() deleted it with the rest:
  it's now copied to backend/last_game.log first (the Windows launcher already did). Still unknown: what the box says.
  No linux_launch.log in the tester's backend/ although steam-run clearly ran: steam-run now prints the log's path to
  stderr (it shows in Steam's log) and creates backend/ if missing; maybe the launch option points at an older copy.
- Same tester: SETTINGS and NEW SAVE "don't open" in the launcher. Dialog.show() blocked in wait_visibility(), which
  waits for a VisibilityNotify a compositing window manager may never send. Reproduced once in three runs under WSLg
  (Wayland); now polled with winfo_viewable() before grab_set(). Also: Tk callback errors go to
  backend/launcher_errors.log (and the status line), and the report zip takes it and linux_launch.log.
  Tested: test_ui.py (Windows, 16 OK), the dialogs under WSLg; not on the tester's KDE.
- Third log, same day: Proton's Command was our Shipping exe followed by Steam's WHOLE chain (steam-launch-wrapper,
  reaper, _v2-entry-point, proton waitforexitandrun .../RaidGame.exe -nosplash): steam-run got %command% twice (the
  launch option as typed, probably) and game_command swapped the first RaidGame.exe, so the game ran with Steam's chain
  as arguments: that's the error box. game_command now runs only the last whole command and says so in the log.
  Tested by test_pvemode.py; not under real Proton.
- 2026-12-02, root cause (a player's report, CachyOS, Wineland 11.0; same on every Proton): the box comes from UE4SS,
  not steamclient. UE4SS's init calls SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) + AddDllDirectory
  (UE4SS issue #345, same "steamclient64.dll" box in other UE4SS games on Deck); Wine's loader then fails the game's own
  LoadLibraryExW("steamclient64.dll", LOAD_WITH_ALTERED_SEARCH_PATH). The player renamed UE4SS.dll's three KERNEL32
  imports (SetDefaultDllDirectories, AddDllDirectory, RemoveDllDirectory -> GetCurrentProcess / GetStdHandle /
  GetCurrentProcess; the name starts after the 2-byte hint, writing over the hint corrupts the next names) and the game
  started, with server.log answering /v2/account etc. for the first time. Folder.offline() now does that rename to the
  game folder's copy on Linux (patch_ue4ss_for_wine; tools/ue4ss stays stock, Windows untouched). Our patch gives the
  player's exact file (sha256 205bcc58..., 51 bytes). Caveat: a UE4SS C++ mod needing AddDllDirectory for its deps
  would fail to load them; ours are Lua. The steamclient64.dll move-aside (above) is left as it was: the player's
  working run had it too. Not tested here under Proton.

## Linux: the steamclient64 message box found in the exe (#161, 2026-11-29)
- Three Proton logs (Experimental, dwproton 11.0-14, Proton-EM 10.0-34) all stop the same way: UE4SS loads,
  SteamAPI_Init loads Proton's C:/Program Files (x86)/Steam/steamclient64.dll OK, the overlay loads, then comctl32 +
  msimg32 (a message box) and the main thread goes quiet until exit 0.
- Static read of RaidGame-Win64-Shipping.exe (capstone + pefile; the code is in the obfuscated .xcode section): at RVA
  0xb4d28c5 it calls LoadLibraryExW("steamclient64.dll", 0, LOAD_WITH_ALTERED_SEARCH_PATH) and, on null,
  MessageBoxW("Unable to load library steamclient64.dll", "Error"). A sibling at 0xb4d1922 tries
  "<dir>\Plugins\x86_64\steam_api64.dll" with LoadLibraryW, then "steam_api64.dll" the same way.
- Proton's copy in Binaries/Win64 (builds 26-49) didn't help. steam-run now moves the game's own copy aside for the
  offline start (config/linux_steamclient.txt: "remove" default, "proton" old behaviour, "off"); Folder.online()
  restores it. Tested: test_pvemode.py (Windows). NOT tested under Proton. Why the stock (EAC) start passes this check
  is unknown. A WSL + Wine repro was started and abandoned.
