# VODKA on AMD Radeon: this fork's notes

This fork follows [skuza-oss/vodka](https://github.com/skuza-oss/vodka) and adds no runtime code of
its own at the moment. Upstream has experimental Radeon support since 0.7.0 (from
[vodka-rdna](https://github.com/VGLALALA/vodka-rdna), larp-amd and LarpCity).

## Why the fork's own fixes are gone

Before 0.7.0 this fork carried AMD fixes on top of 0.6.2, most of them ported from
[larp-amd](https://github.com/iceboerg00/larp-amd) 4.6.1. Upstream 0.7.0 has the same fixes or
better ones, so the fork was rebased onto it and they were dropped:

| This fork on 0.6.2 | Upstream 0.7.0 |
|---|---|
| View heap of 1,000,000 views (the replacement shaders have its slots built in) | The same on AMD (`LARP_UNCAPPED_VIEWS=1` undoes it) |
| A size query's own handle for buffers only (VODKA 0.4.7 gave every view one, and `amdxc64.dll` faulted at `+0xe8f875`) | The same (`size_view_handle`), and plain integer forms (`LARP_PLAIN_INTS`) |
| SEH guard around pipeline creation | `LARP_COMPILER_GUARD`, with the whole SEH frame in C; it takes near-null reads in `amdxc64.dll` only |
| `LARP_HEAP_FIRST_LANE`, `LARP_BVH_FENCES`, `LARP_NO_LIVE_QUADS` for five programs | The same switches; `LARP_NO_LIVE_QUADS` for every such program, with `LARP_KILLS_GO_ON` |
| Breakable-glass prepass left out on every AMD card | Left out on RX 9000 and unknown cards only |
| larp-amd's translations of four compute programs | Not needed: they compile |
| No split-join widening in compute programs (larp-amd #348, RX 9070 XT) | Not there; the program it was for (c1eee35dbc50a9ef) compiles on an RX 7800 XT |

Upstream also has what this fork did not: globally coherent views in compute programs that meet at
group barriers (`LARP_COHERENT_VIEWS`) and shadow mask fixes for 32-lane waves.

## State on an RX 7800 XT

Windows 11, driver 32.0.32029.2010, Ryzen with 12 threads, 32 GB.

- Offline (`vodka prepare-shaders --prepare-mode full`, no game): 8,128 of the 19,048 shaders the
  title had created in earlier runs went through translation and pipeline creation with no fault
  in AMD's compiler; the run was stopped there, before its count of other refusals. The four
  programs that faulted on 0.6.2, c1eee35dbc50a9ef and the glass prepass (cad3ecfdcdcf2a7d) all
  make their pipelines.
- In game: **not tested yet on 0.7.0.** The last build on 0.6.2 ran the world for two minutes at
  about 35 fps (1080p, FSR Native AA, 40 fps cap) with wrong lighting on cars and blocky shadows;
  with the four compute programs compiling it stopped on entering the world, in
  `amd_fidelityfx_framegeneration_dx12.dll` (a read at 0). Upstream's notes on that fault
  (`ffx::device_removed`) say the device was already lost by then.
- A first start is slow: the heaviest compute programs take 4 to 5 s each in AMD's compiler, with
  larp-amd's translations too. Later starts load them from the cache.

## Running it from a launcher that builds from source

- Build: `cargo build --release --locked -p larp`; executable: `target\release\vodka.exe`.
- Arguments: `run "<game executable>" --execute -- -skipToIIS` (`-skipToIIS` skips the opening
  videos, as upstream's launcher does by default).
- Environment: `LARP_SHADER_REPLACE=<checkout>\target\shader-replace`, `LARP_FSR_PATH=<folder of
  the FidelityFX DLLs>`, `LARP_RESOLUTION=1920x1080` (taken at launch only, never from
  `settings.ini`), and folders of their own in `LARP_CACHE_DIR` and `LARP_DATA_DIR` if another larp
  build is installed. `LARP_D3D12_DRED=1` adds device-removed details to crash reports.
- `scripts\get-runtimes.ps1 -Components D3D12,FSR,SDL3` downloads the runtimes an AMD card uses.

## A 1080p profile

In `<LARP_DATA_DIR>\<title id>\settings.ini`, or F10 in game. On the test machine the CPU sets the
frame rate: options that add draw passes (mirrors, reflections, particles, grass) cost frames,
the ones that only shade more cost little.

```ini
display_mode = borderless
frame_rate = 40
upscaler = fsr
upscaler_mode = native
upscaler_sharpening = 0.5
frame_generation = off
motion_blur = off
global_illumination_quality = high
lighting_quality = high
shadow_soft_shadows = high
volumetrics_quality = medium
water_quality = medium
mirror_quality = low
reflection_quality = low
particle_quality = low
grass_lod = 0.5
```

## Checking shaders without the game

`vodka translate --pipelines` translates shader containers and makes their pipelines on the card,
with the game's own AMD settings. `LARP_SHADER_SAVE=<folder>` during a run saves the containers.

```powershell
.\target\release\vodka.exe translate --pipelines --list <folder with .cdxil files>
```

## Following upstream

```powershell
git remote add upstream https://github.com/skuza-oss/vodka
git fetch upstream
git rebase upstream/main
```
