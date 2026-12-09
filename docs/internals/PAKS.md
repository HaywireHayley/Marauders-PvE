# Paks, encryption and signing

What is known about loading content that isn't in the game's own pak. Open questions are at the end. This page is the
main place where outside research is wanted.

Source tags are the same as in [ENGINE_LAYOUT.md](ENGINE_LAYOUT.md).

## The game's pak

- One pak: `RaidGame/Content/Paks/pakchunk0-WindowsNoEditor.pak` (~10 GB). Version 11 footer, encrypted index and
  data, zlib compression. (Measured)
- It has a `.sig` file next to it, so chunk signing is on. (Measured)
- A maintainer has the AES key locally, read from their own install's memory. **The key is never committed, posted or
  shared**, so don't ask for it. Tools that need it read `backup/keys/pak.key`, which is gitignored. (Code:
  tools/female/make_female.py)

## What we've tried

| Attempt | Result | Source |
| --- | --- | --- |
| A repak-built pak of our own in `Content/Paks/` | Did not load; put down to signing | Measured (NOTES.md, "Female outfits", 2026-11-07) |
| Loose cooked files under `RaidGame/Content/` | Works once `pve_loose_assets` empties `FPakPlatformFile.ExcludedNonPakExtensions`. `scripts/mode.ps1 offline` copies them and `online` removes them | Code: pvepatch.c, mode.ps1 |
| Loading a loose asset | UE4SS `LoadAsset` only sees the asset registry, so `pve_load` calls LoadAsset_Blocking (RVA 0x3172480) with a TSoftObjectPtr | Code: pvepatch.c |

The loose-file route is how the mod ships new meshes today. It needs our native helper, so it only works in offline mode.

## Test pak for signed versus unsigned

`tools/paktest/make_test_pak.py` writes `zzz_PvETest_P.pak`: version 11, unencrypted, uncompressed, no `.sig`. It holds
a single text file of ours (`RaidGame/Content/PvETest/pvetest.txt`), so it's safe to share. Run it with
`python tools/paktest/make_test_pak.py out.pak`.

Tested 2026-12-09, offline mode, current Steam build: with the pak in `Content/Paks/` the game started and reached the
main menu with no error and no crash. A read-only memory search then found the game's own pak name 14 times as an
engine string (UTF-16) and ours 0 times, with none of its file paths loaded. The pak was skipped without any message.
(Measured)

That matches the earlier repak result. It doesn't yet prove signing is the reason: a pak the engine can't parse is also
dropped. A pak built by another tool, tested the same way, would separate the two.

## Open questions

1. Does the build refuse unsigned paks outright, or skip them quietly? Where is the check: `FPakPlatformFile::Mount`,
   or the chunk signature check on read?
2. Can a mod pak be signed with a key of its own? (It probably can't, because the public key is in the exe.) Or can the
   check be patched in memory for offline mode only, the way `pvepatch.c` patches other gates?
3. Does a pak in `Content/Paks/LogicMods/` (UE4SS's BPModLoader) behave any differently?
4. The smallest real asset test: a DataTable or a material cooked from an empty 4.26.2 project, loaded with
   `StaticLoadObject` (#636).

Write up what you find with [the research template](../research/TEMPLATE.md).
