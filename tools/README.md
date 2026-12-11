# tools/: research and build tools

Nothing here is needed to play. These are how we find out what the game does, since there's no source code or
documentation: we read its Blueprint bytecode and machine code from the running game and from its paks.

| Folder | What it's for |
|---|---|
| `release/` | `build_release.py` makes the player zip; its install/uninstall scripts and README ship inside it |
| `offline-audit/` | Blueprint bytecode tools. `kdis.py` decompiles a function from live memory; `bpbranch.py` and friends find code that only runs on clients or behind `OnRep_*` callbacks, which never run offline (see its README and OFFLINE_AUDIT.md) |
| `profile/` | Machine-code side: disassembling around a crash address, sampling hot threads, finding string references |
| `recoil_test/` | In-game recoil measurements: the view's climb shot by shot for the automatic guns, single shot guns and pistols, aimed and at the hip, plus the weapon sound test (see NOTES.md, recoil and shotgun sound) |
| `attachments_table.py`, `attachments_check.py`, `t_attachments.lua` | Weapon attachment data from the cooked files, the live read only probe and the comparison (see ATTACHMENTS.md) |
| `test_attachfix.py` | Stub tests of `attachfix.lua` (taking a part off in a raid) |
| `t_attach_log.lua` | Logs every inventory and attachment call (fit, take off, move, drop) with the gun slots and inventory changes before, after and 6 s later, to bridge/attach_log.txt; finds where a removed part goes |
| `t_weapon_census.lua` | Counts weapon actors around the raid loadout call (every gun had two actors, 2026-12-10); census before, right after and 0.5, 2, 10, 30 s after, plus on equip and swap calls. Output `bridge/weapon_census.txt`. Read only apart from hooks. Run once per launch. |
| `attach_test/` | The attachment modifier test: `attach_test.lua` (bridge run, no menu) builds every gun with each of its own parts and reads the slot actors, magazine size, sight FOV, recoil and damage sums, fire socket and the mod's suppressed verdict (layer 1), then fires aimed at a wall for the guns whose parts move vertical recoil (layer 2). `summarise.py` checks the results, `test_attach_test.py` is the stub test. Output `bridge/attach_test_sweep.txt`, `attach_test_fire.txt`. Single purpose runs, set as a global before the script is run: `ATTACH_TEST_ONLY = { { "ThompsonSMG", "bare" } }` (redo chosen aimed builds), `ATTACH_TEST_FOV = true` or `"manual"` (the camera field of view with and without a sight, aiming by server call or by hand, output `attach_test_fov.txt`), `ATTACH_TEST_SOUND = true` (each muzzle part's socket, fire sound and the mod's radius, output `attach_test_sound.txt`). |
| `test_attach_damage.py` | Stub test of the attachment damage refund and suppressed shot detection |
| `armour_test/` | In-game damage and armour measurements (see DAMAGE_REFERENCE.md) |
| `launcher_test/` | Fires the China Lake and the Mini Thumper by itself and logs whether a round goes off in your hands (see docs/internals/LAUNCHERS.md) |
| `extinguisher_test/` | Hurts your ship, you mend it with the fire extinguisher, and it logs the repair rate, round after round (see NOTES.md, the fire extinguisher section) |
| `space_test/` | F9 test tools for space maps: start a space raid, spawn turrets, mines, explosions and wrecks, kill them and log what appears, read the salvage chain (see docs/internals/SPACE_OBJECT_DEATH.md) |
| `minimap/`, `make_minimap_art.py` | Minimap images, including aligning Ahtu's illustrated maps |
| `female/`, `headfit/` | Build the optional female outfits from your own copy of the game |
| `coop/` | Co-op research hooks |
| `test_*.py` | Tests for the stand-in backend and ship handling |
| `ue4ss/` | Where `setup-dev.ps1` puts UE4SS (downloaded, not committed) |
