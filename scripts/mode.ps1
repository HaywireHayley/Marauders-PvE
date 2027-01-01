# Switches the Marauders install between ONLINE (stock, safe for the real servers) and
# OFFLINE (UE4SS mods loaded, backend pointed at localhost so nothing reaches the live servers).
#   powershell -File mode.ps1 offline|online|status
param([ValidateSet('offline', 'online', 'status')][string]$Mode = 'status')
$ErrorActionPreference = 'Stop'

$Project = Split-Path $PSScriptRoot -Parent
# The game folder (the one holding RaidGame\): config\game_path.txt when the installer has written it.
$Game = 'C:\Program Files (x86)\Steam\steamapps\common\PHtest'
$GamePath = Join-Path $Project 'config\game_path.txt'
if (Test-Path -LiteralPath $GamePath) { $Game = (Get-Content -LiteralPath $GamePath -TotalCount 1 -Encoding UTF8).Trim() }
$Bin = Join-Path $Game 'RaidGame\Binaries\Win64'
$PgosIni = Join-Path $Game 'RaidGame\Binaries\pgos_res\pgos_config.ini'
$Ue4ss = Join-Path $Project 'tools\ue4ss'
$OurMods = Join-Path $Project 'mods'
$Backup = Join-Path $Project 'backup'
# Every file/folder the offline mode adds to Win64 (incl. UE4SS output); online mode removes exactly these.
$Added = @('dwmapi.dll', 'UE4SS.dll', 'UE4SS-settings.ini', 'Mods', 'UE4SS.log', 'UE4SS_ObjectDump.txt',
    'CXXHeaderDump', 'Mappings.usmap', '..\..\Content\Paks\LogicMods',
    '..\..\Content\Characters\MainPlayer\Meshes\BodieF', '..\..\Content\Characters\MainPlayer\Meshes\HeadF',
    '..\..\Content\Characters\MainPlayer\Meshes\AccessorieF', '..\..\Content\Characters\MainPlayer\MesheF')

function Get-Mode {
    if (Test-Path -LiteralPath (Join-Path $Bin 'dwmapi.dll')) { 'offline' } else { 'online' }
}

if ((Get-Process RaidGame-Win64-Shipping, RaidGame -ErrorAction SilentlyContinue) -and $Mode -ne 'status') {
    throw 'Close the game first.'
}

New-Item -ItemType Directory -Force $Backup | Out-Null
$IniBackup = Join-Path $Backup 'pgos_config.ini.original'
# A backup is only good while it matches the game: take it again whenever the folder holds the game's own files (a game
# update changes them), and never from files we changed (a new copy of this project on a folder left offline).
$IniStock = (Test-Path -LiteralPath $PgosIni) -and @(Select-String -LiteralPath $PgosIni -Pattern '^(socket|http)_base_url\s*=').Count -ge 2 -and
    -not (Select-String -LiteralPath $PgosIni -Pattern '^(socket|http)_base_url\s*=\s*(wss|https)://127\.0\.0\.1:1\s*$' -Quiet)
if ($IniStock) { Copy-Item -LiteralPath $PgosIni $IniBackup -Force }
# The startup video: offline, the game's own, our fan intro, or the skip clip; online always the game's own.
$Intro = Join-Path $Game 'RaidGame\Content\Movies\LoadingScreen.mp4'
$IntroBackup = Join-Path $Backup 'LoadingScreen.mp4.original'
if ($IniStock -and (Get-Mode) -eq 'online' -and (Test-Path -LiteralPath $Intro)) {
    $Ours = 'assets\intro\LoadingScreen.mp4', 'assets\loading\skip_intro.mp4' | ForEach-Object { Join-Path $Project $_ } |
        Where-Object { Test-Path -LiteralPath $_ } | ForEach-Object { (Get-FileHash -LiteralPath $_).Hash }
    if ($Ours -notcontains (Get-FileHash -LiteralPath $Intro).Hash) { Copy-Item -LiteralPath $Intro $IntroBackup -Force }
}
# The game's own video unless config\fan_intro.txt is "on" (the launcher's "Fan-made intro video" box).
$IntroOurs = $IntroBackup
$FanIntroPath = Join-Path $Project 'config\fan_intro.txt'
if ((Test-Path -LiteralPath $FanIntroPath) -and (Get-Content -LiteralPath $FanIntroPath -TotalCount 1).Trim() -eq 'on') {
    $IntroOurs = Join-Path $Project 'assets\intro\LoadingScreen.mp4'
}
# config\skip_intro.txt "on" (the launcher's "Skip the intro video" box): a 1 s black clip instead. The game plays the
# 60 s startup video to the end before the menu, so this takes launch-to-menu from ~69 s to ~20 s.
$IntroSkip = Join-Path $Project 'assets\loading\skip_intro.mp4'
$SkipIntroPath = Join-Path $Project 'config\skip_intro.txt'
if ((Test-Path -LiteralPath $SkipIntroPath) -and (Get-Content -LiteralPath $SkipIntroPath -TotalCount 1).Trim() -eq 'on' -and (Test-Path -LiteralPath $IntroSkip)) {
    $IntroOurs = $IntroSkip
}

switch ($Mode) {
    'status' { "Mode: $(Get-Mode)"; break }
    'offline' {
        Copy-Item -LiteralPath (Join-Path $Ue4ss 'dwmapi.dll'), (Join-Path $Ue4ss 'UE4SS.dll') $Bin -Force
        Copy-Item -LiteralPath (Join-Path $Project 'config\UE4SS-settings.ini') $Bin -Force
        $mods = Join-Path $Bin 'Mods'
        if (Test-Path -LiteralPath $mods) { Remove-Item -LiteralPath $mods -Recurse -Force }
        Copy-Item -LiteralPath (Join-Path $Ue4ss 'Mods') $mods -Recurse
        # The new map's DLLs go in only while its switch is on (Features:NEW_MAP in F10 or SETTINGS), so off means off.
        $NewMapOn = Join-Path $Project 'bridge\new_map_on'
        if (Test-Path -LiteralPath $NewMapOn) { Remove-Item -LiteralPath $NewMapOn -Force }
        $Tuning = Join-Path $Project 'config\ai_tuning.txt'
        $NewMap = (Test-Path -LiteralPath $Tuning) -and [bool](Select-String -LiteralPath $Tuning -Pattern '^\s*Features:NEW_MAP\s*=\s*1(\.0*)?\s*$' -Quiet)
        Get-ChildItem -LiteralPath $OurMods -Directory | Where-Object { $NewMap -or $_.Name -ne 'PvEMap' } | ForEach-Object { Copy-Item -LiteralPath $_.FullName $mods -Recurse -Force }
        Copy-Item -LiteralPath (Join-Path $Project 'config\mods.txt') $mods -Force
        # The mods find the project's files (saves, art, native\*.dll) through require("pveproject").
        $root = "return `"$(($Project -replace '\\', '/').TrimEnd('/'))/`"`n"
        foreach ($m in 'PvEDirector', 'PvEBridge') {
            $scripts = Join-Path $mods "$m\Scripts"
            if (Test-Path -LiteralPath $scripts) { [IO.File]::WriteAllText((Join-Path $scripts 'pveproject.lua'), $root) }
        }
        $MapDlls = Join-Path $mods 'PvEMap\dlls'
        if (Test-Path -LiteralPath $MapDlls) {
            [IO.File]::WriteAllText((Join-Path $MapDlls 'pveproject.txt'), "$(($Project -replace '\\', '/').TrimEnd('/'))/`n")
            [IO.File]::WriteAllText((Join-Path $mods 'PvEMap\enabled.txt'), '')
        }
        if (Test-Path -LiteralPath $IntroOurs) { Copy-Item -LiteralPath $IntroOurs $Intro -Force }
        # The female outfits: loose cooked assets (tools/female/make_female.py), read through pve_loose_assets.
        $Female = Join-Path $Project 'assets\female\pak\RaidGame\Content'
        if (Test-Path -LiteralPath $Female) { Get-ChildItem -LiteralPath $Female | ForEach-Object { Copy-Item -LiteralPath $_.FullName (Join-Path $Game 'RaidGame\Content') -Recurse -Force } }
        if (-not (Test-Path -LiteralPath $IniBackup)) {
            throw "No backup of pgos_config.ini and the game's copy is already changed: verify the game's files in Steam."
        }
        # Backend → localhost port 1: every PGOS request fails locally instead of reaching the live service.
        (Get-Content -LiteralPath $IniBackup) -replace '^socket_base_url\s*=.*', 'socket_base_url = wss://127.0.0.1:1' `
            -replace '^http_base_url\s*=.*', 'http_base_url = https://127.0.0.1:1' |
            Set-Content -LiteralPath $PgosIni -Encoding ascii
        'Mode: offline'
    }
    'online' {
        foreach ($f in $Added) {
            $p = Join-Path $Bin $f
            if (Test-Path -LiteralPath $p) { Remove-Item -LiteralPath $p -Recurse -Force }
        }
        if (Test-Path -LiteralPath $IntroBackup) { Copy-Item -LiteralPath $IntroBackup $Intro -Force }
        if (-not (Test-Path -LiteralPath $IniBackup)) {
            throw "No backup of pgos_config.ini: verify the game's files in Steam to get it back."
        }
        Copy-Item -LiteralPath $IniBackup $PgosIni -Force
        'Mode: online (stock files restored; launch through Steam as usual)'
    }
}
