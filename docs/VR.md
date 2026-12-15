# Playing in VR with UEVR (community, experimental)

Players on the Discord are already raiding in VR with [UEVR](https://github.com/praydog/UEVR), praydog's free
injector that adds VR to most Unreal Engine 4/5 games. This page is the quick start. It isn't part of the mod and
isn't tested by the maintainers yet: what's here comes from how UEVR works in general and from the players' videos.
Tracking issue: #635.

**Offline only.** Inject UEVR into the game the launcher started (offline mode, no Easy Anti-Cheat). Never inject
into the online game.

## Quick start

1. Download the latest **UEVR** release from [github.com/praydog/UEVR/releases](https://github.com/praydog/UEVR/releases)
   and unzip it into its own folder (anywhere, not the game folder).
2. Start your headset's PC runtime: SteamVR, or the Meta / Oculus app with Link or Air Link, or Virtual Desktop.
3. Start Marauders from the **Marauders Offline launcher** as usual and wait for the main menu.
4. Run `UEVRInjector.exe`. Pick the process **`RaidGame-Win64-Shipping`**, pick **OpenXR** (or OpenVR for
   SteamVR), and press **Inject**.
5. Put the headset on. Press **Insert** on the keyboard (or both thumbsticks in, L3 + R3) for UEVR's menu.

UEVR keeps its settings per game in `%APPDATA%\UnrealVRMod\RaidGame\`. Delete that folder to start over.

## Settings that help

In UEVR's menu (Insert):

- **Rendering**: start with *Native Stereo*. If one eye flickers, shadows or lights differ between eyes, switch to
  *Synchronized Sequential* (steadier, costs more frame time).
- **Input > Aim method**: *Head* is the easiest start with mouse and keyboard; *Right controller* for motion aiming.
- **Decoupled pitch** on, so looking up or down doesn't tilt the world (less sickness).
- **UI**: the game's HUD and the mod's panels (minimap, F9 debug menu, F10 settings, crew panel) are drawn on a flat
  screen in front of you. Adjust its distance and size there if they're hard to read.
- Lower the in-game **resolution scale** and turn off **motion blur** for frame rate; VR renders the scene twice.

## Optional extras

- Community front ends such as Unreal Easy Injector download shared game profiles and inject for you; the steps above
  are the same underneath.
- A VRS fork of UEVR (foveated rendering) can help frame rate on supported NVIDIA cards.

## Known limits

- Mod panels are 2D overlays, not world-space: fine to read, not reachable with controller pointers.
- The mod's keys (F2, F3, F7-F10, N, M, B) still need the keyboard, or bind them to controller buttons in your VR
  runtime or Steam Input.
- Not tested yet: co-op with one player in VR, space flight in the ship's pilot seat.

## Motion controls (experimental)

A scripted motion-controls profile (weapon in the right hand, arms and mask hidden) is in [vr/](vr/README.md). Untested in a headset; see #696.

## Share your profile

If you've tuned a good setup, export it with the injector's *Export Profile* button and post the zip in the issue or on
Discord. Once it's tried by a few people we'll link a recommended profile here.
