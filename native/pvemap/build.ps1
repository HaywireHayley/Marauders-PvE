# Builds the raid map's two DLLs into mods\PvEMap\dlls: pve_map.dll (Rust, src\) and main.dll (the C++ loader, loader\).
#   native\pvemap\build.ps1 -References <folder>      both
#   native\pvemap\build.ps1                            pve_map.dll only
# Needs Rust (x86_64-pc-windows-msvc) and Visual Studio 2022's C++ tools. <folder> holds the loader's headers, which are not
# ours and are never committed (UEPseudo is made from Epic's source: it needs a GitHub account linked to Epic Games):
#   RE-UE4SS at d935b5b, UEPseudo at d09b721, imgui 1.89, ImGuiColorTextEdit, zydis 4.1.0 with its zycore submodule
#   as RE-UE4SS-d935b5b, UEPseudo-d09b721, imgui-1.89, imguicolorTextEdit-src, zydis-v4.1.0
param([string]$References)
$ErrorActionPreference = 'Stop'
$Here = $PSScriptRoot
$Root = (Resolve-Path (Join-Path $Here '..\..')).Path
$Out = Join-Path $Root 'mods\PvEMap\dlls'
New-Item -ItemType Directory -Force $Out | Out-Null

Push-Location $Here
# the full path of whoever builds must not end up in the DLL
$env:RUSTFLAGS = "--remap-path-prefix=$HOME=home --remap-path-prefix=$Here=pvemap -C target-feature=+crt-static"
try { cargo build --release --target x86_64-pc-windows-msvc; if ($LASTEXITCODE) { throw 'cargo failed' } }
finally { Pop-Location; Remove-Item Env:RUSTFLAGS }
$Target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Here 'target' }
Copy-Item (Join-Path $Target 'x86_64-pc-windows-msvc\release\pve_map.dll') $Out
"built $Out\pve_map.dll"
if (-not $References) { return }

$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { throw "Visual Studio 2022's C++ tools aren't installed" }
cmd /c "`"$vs\VC\Auxiliary\Build\vcvars64.bat`" >nul && set" | ForEach-Object { if ($_ -match '^(INCLUDE|LIB|PATH)=(.*)$') { Set-Item "Env:$($Matches[1])" $Matches[2] } }

$Work = Join-Path $Target 'loader'
New-Item -ItemType Directory -Force $Work | Out-Null
# UE4SS.dll's import library, from its own exports
$exports = dumpbin /nologo /exports (Join-Path $Root 'tools\ue4ss\UE4SS.dll') | ForEach-Object { if ($_ -match '^\s+\d+\s+[0-9A-F]+\s+[0-9A-F]{8}\s+(\S+)') { $Matches[1] } }
@('LIBRARY UE4SS.dll', 'EXPORTS') + $exports | Set-Content "$Work\ue4ss.def"
lib /nologo /machine:x64 "/def:$Work\ue4ss.def" "/out:$Work\ue4ss.lib" | Out-Null

$ue = Join-Path $References 'RE-UE4SS-d935b5b'
$ps = Join-Path $References 'UEPseudo-d09b721'
$include = @("$Here\loader\include", "$ue\UE4SS\include", "$ue\UE4SS\generated_include", "$ps\include", "$ps\include\Unreal",
    "$ps\include\Unreal\Core", "$ps\generated_include", "$References\imgui-1.89", "$References\imguicolorTextEdit-src",
    "$References\zydis-v4.1.0\include", "$References\zydis-v4.1.0\dependencies\zycore\include")
$include += Get-ChildItem "$ue\deps\first" -Directory | Where-Object Name -ne 'Unreal' | ForEach-Object { Join-Path $_.FullName 'include' } | Where-Object { Test-Path $_ }
$define = 'UNICODE', '_UNICODE', 'NOMINMAX', 'UE_GAME', 'UE_BUILD_SHIPPING', 'PLATFORM_WINDOWS', 'PLATFORM_MICROSOFT',
    'OVERRIDE_PLATFORM_HEADER_NAME=Windows', 'UBT_COMPILED_PLATFORM=Win64', 'ZYDIS_STATIC_BUILD', 'ZYCORE_STATIC_BUILD'
$flags = @('/nologo', '/MD', '/O2', '/EHsc', '/std:c++latest', '/Zc:preprocessor-', '/utf-8', '/W0', '/MP') +
    ($define | ForEach-Object { "/D$_" }) + ($include | ForEach-Object { "/I$_" })
cl @flags /c "/Fo$Work\" (Get-ChildItem "$Here\loader\src\*.cpp").FullName
if ($LASTEXITCODE) { throw 'the loader did not compile' }
link /nologo /dll /noimplib /noexp "/out:$Out\main.dll" "$Work\calls.obj" "$Work\dllmain.obj" "$Work\ue4ss.lib" user32.lib
if ($LASTEXITCODE) { throw 'the loader did not link' }
"built $Out\main.dll"
