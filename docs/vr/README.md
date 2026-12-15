# UEVR motion-controls profile (experimental, #696)

Copy the `RaidGame` folder over `%APPDATA%\UnrealVRMod\RaidGame\` (back that folder up first), inject as in
[../VR.md](../VR.md), then aim with the right controller. Offline mode only.

- `config.txt`: aim from the right controller, decoupled pitch.
- `scripts/marauders_motion.lua`: puts the held weapon in the right hand (re-attaches on weapon switch), hides the
  first-person arms and the FPS mask. Edit `OFFSETS` if the gun sits wrong, or turn `HIDE_ARMS` off.

Not tested in a headset yet. Feedback and tuned offsets welcome on #696.
