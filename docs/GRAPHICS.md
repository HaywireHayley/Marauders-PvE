# Graphics: DX12, upscaling, injectors

What has been tested for rendering and image quality, and what to tell players who ask. The full test notes are in
[notes/performance.md](notes/performance.md), "Upscaling: TAAU, sharpen, render scale, motion blur" (2026-12-05). Issues: #628 (open: upscaling and
micro-stutter), #648 (DX12 launcher option, closed).

## Summary

| Question | Answer | Source |
| --- | --- | --- |
| Which renderer does the game use? | D3D11 by default. The exe also has D3D12RHI, and `-dx12` renders the title, lobby and raids. | Measured 2026-12-05 |
| Is DX12 faster? | Same frame rate on a GPU-bound PC: frame 11.15 vs 11.17 ms, draw 4.14 vs 5.04 ms, RHI thread 2.51 vs 3.02 ms (DX12 vs DX11, `stat unit`, same spot). Long-play shader (PSO) stutter is untested. | Measured |
| How do players turn on DX12? | Launcher box "DirectX 12 (experimental)" (Windows only) writes `config/renderer.txt` = `dx12`, and `launch-offline.ps1` adds `-dx12`. | Code, #648 |
| DLSS, FSR, XeSS? | The game ships no DLSS, FSR or XeSS plugin. | Measured |
| OptiScaler? | Loads (as `dxgi.dll`) and opens its menu, but it can only swap an upscaler the game already feeds, and there is none. On DX12 too. Frame generation needs those inputs. Not useful here. | Measured, OptiScaler 0.9.5 |
| ReShade? | ReShade 6.8.0 with CAS works next to UE4SS. CAS is a subtler sharpen than the built-in one, so only worth it for ReShade's other filters. It takes the `dxgi.dll` slot. | Measured |
| Special K? | Loads, but does not change the hitches (see below). Not recommended for them. | Measured, 26.10.10 |
| What the mod does instead | `upscale.lua` sets TAAU, sharpen, render scale and motion blur through console variables (Features tab: TAAU 1, SHARPEN 0.5, RENDER_SCALE 0 = the game's slider, MOTION_BLUR 1). | Code |

## The game's own settings (read live, UE 4.26)

`r.ScreenPercentage` 100, `r.DefaultFeature.AntiAliasing` 2 (TAA), `r.TemporalAA.Upsampling` 0,
`r.Tonemapper.Sharpen` 0, `r.Upscale.Quality` 3, `r.MotionBlurQuality` 4. Read any cvar from Lua with
`KismetSystemLibrary:GetConsoleVariableFloatValue(name)`.

Image comparison at 1600x900: 67 % render scale with the game's spatial upscale leaves speckles on thin highlights.
67 % with TAAU is clean. Sharpen 0.8 visibly crisps native 100 %. The frame-rate gain from 67 % was not measured (that
PC was frame-limited).

Console-set values outrank the game's own settings and survive map travel. Setting one back sends the value read
before the first change. `RENDER_SCALE` > 0 overrides the game's slider until a restart.

Testing hook: `bridge/menu_toggle` with `set Features:<KEY> <value>`.

## Hitches are not a rendering problem

DX11, DX12 and Special K showed the same 40-60 ms hitch pattern (Space_Alpha ship interior, idle 120 s). Nearly every
one was the mod's own slowest tick: an object scan or the rivals update. Those were fixed in Lua (#336, census.lua).
See [internals/PERFORMANCE.md](internals/PERFORMANCE.md).

## Not tried

- `r.TemporalAA.Algorithm 1` (Gen5 TAA).
- DX12 over a long session (shader compile stutter).
