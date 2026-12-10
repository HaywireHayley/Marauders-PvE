# Linux, Steam Deck and Proton

How the mod starts on Linux, what has been verified, and how to collect logs. Issues: #127 (design), #161 (Proton
start, closed 2026-12-02 by #624). Details: [notes/linux.md](notes/linux.md), "Linux / Steam Deck via Proton", "Linux launch log, first Proton
reports" and "Linux: the steamclient64 message box found in the exe".

## How it starts

1. Marauders' Steam launch option is `"<project>/linux/marauders-offline.sh" %command%`. It runs
   `scripts/pvemode.py steam-run`.
2. `steam-run` does what the Windows launcher's PLAY does: picks the save (`config/linux_save.txt`, or the last one
   played), starts the stand-in and switches the game folder offline.
3. It then runs Steam's command with `RaidGame.exe` (the EAC bootstrapper) swapped for `RaidGame-Win64-Shipping.exe`
   plus `-nosplash`, and `WINEDLLOVERRIDES=dwmapi=n,b` so Wine loads UE4SS's proxy DLL.
4. On exit it stops the stand-in and puts the folder back to stock. An unclean exit leaves `backup/offline_applied`,
   and the next `pvemode.py` command cleans up.

- `pvemode.py steam off` makes the same launch option run the stock game.
- The Lua side gets the Wine form of the project path (`Z:/home/...`).
- If Steam passes `%command%` twice, only the last whole command runs.

## Why it failed, and the fix (#161)

Every Proton build showed "Unable to load library steamclient64.dll" and exited. The cause was UE4SS, not Steam:
UE4SS calls `SetDefaultDllDirectories`, and Wine's loader then fails the game's own `LoadLibraryExW("steamclient64.dll")`
(UE4SS issue #345). A player renamed UE4SS.dll's three DLL-directory imports and the game started.

On Linux, `Folder.offline()` now makes the same rename on the game folder's copy (`patch_ue4ss_for_wine`, a 51-byte
patch; `tools/ue4ss` and Windows stay stock). A UE4SS C++ mod that needs `AddDllDirectory` would fail; ours are Lua.

`config/linux_steamclient.txt` controls the older workaround: `remove` (default, moves the game's own
steamclient64.dll aside), `proton`, or `off`. Never ship Valve's steamclient64.dll.

## Status

| What | Status |
| --- | --- |
| UE4SS loads under Proton (`dwmapi=n,b`) | Seen in players' logs |
| The game starts with the import rename | Verified by a player (CachyOS); `server.log` answered for the first time. Not verified by the maintainers. |
| The Linux launcher window | Works on a real desktop (Nobara, Python 3.14, Tk + PIL) |
| Wayland/KDE dialogs | Fixed: they poll `winfo_viewable` instead of waiting for VisibilityNotify (#399) |
| Steam Deck Game Mode, controller layout, an SD-card library with spaces in the path | Not verified on hardware (the path case is covered by `test_pvemode.py`) |

`python3 scripts/test_pvemode.py` tests the scripts with a fake game and a fake Proton (Windows and WSL).

## Collecting logs from a player

- Launch option with `WINEDEBUG=+dialog PROTON_LOG=1` in front. The Proton log is `~/steam-<appid>.log`.
- `backend/linux_launch.log` (the wrapper), `backend/last_game.log` (UE4SS), `backend/server.log`. The report zip
  collects these.
- Logs can hold account IDs: ask for the lines you need.
