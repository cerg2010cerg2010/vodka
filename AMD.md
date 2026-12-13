# VODKA on AMD Radeon: this fork's notes

This fork is [skuza-oss/vodka](https://github.com/skuza-oss/vodka) 0.7.0 plus the Radeon fixes that
upstream has not merged yet and a few defaults of its own (see
[below](#running-it-from-a-launcher-that-builds-from-source)). Upstream's own Radeon support (experimental, since 0.7.0) comes from
[vodka-rdna](https://github.com/VGLALALA/vodka-rdna), larp-amd and LarpCity, and so do these.

## What is added to upstream

Each is a commit of its own with its author, so a rebase drops it once upstream has it.

| Fix | What it is for | From |
|---|---|---|
| The first 60 tracing frames are held back (`LARP_RT_HOLD_FRAMES`) | Device hung on entering the world (measured on an RX 7600) | vodka-rdna aa1e59c |
| Five pixel programs leave at the kill; no split-join widening on AMD | Device hung, RX 7000 and 9000 | vodka-rdna e48536b (v1.3.3) |
| Freed buffer slots are held until the GPU is done with them | Device hung on a null texture read as a buffer | upstream PR 1163 |
| Committed triangle fields are read only after a ray hits | Undefined reads on a miss | vodka-rdna 18c5722 |
| Branches on a negated condition are turned around | No direct sunlight or sun shadows (AMD's compiler gets it wrong, measured on an RX 7800 XT) | upstream PR 1158 |
| Classifier tile flags as `R32_UINT` (`LARP_CLASSIFIER_UINT`) | Rectangular blocks on roads, cars and shadows | upstream PR 1159 |
| No fast float math (`LARP_AMD_FAST_FP=1` brings it back) | Black patches in shaded areas | upstream PR 1157 |
| A repeated test behind a join is folded | Broken people in reflections and shadows | upstream PR 1162 |
| In-place structure updates keep `ALLOW_COMPACTION` | Objects missing from reflections and lighting | upstream PR 1160 |
| Shadow draws wait for their pipeline (`LARP_SHADOW_WAIT`) | Missing shadow casters | vodka-rdna 35afbfb |
| 512 MiB of address space held below 4 GiB | Assertion at `+0x19f4f58` on startup, some Radeon cards | upstream PR 1376 |

Not taken: vodka-rdna v1.4.0's faster rule for float math (fast flags `0x19`). It is hours old, and
bit 0 of those flags stands for all of them in LLVM 3.7, so whether the driver keeps the NaN checks
with it is not verified here.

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
| No split-join widening in compute programs (larp-amd #348) | Not there; back in this fork, see above |

Upstream also has what this fork did not: globally coherent views in compute programs that meet at
group barriers (`LARP_COHERENT_VIEWS`) and shadow mask fixes for 32-lane waves.

## State on an RX 7800 XT

Windows 11, driver 32.0.32029.2010, Ryzen with 12 threads, 32 GB.

- Offline (no game), with the fixes above: all 19,048 shaders the title had created in earlier runs
  make their pipelines, with no fault in AMD's compiler. `vodka prepare-shaders <folder>
  --prepare-mode full` made 19,043 of them in 15 minutes (8 workers); the 5 it skips do not
  translate and are replaced by `shaders/replace`, and `vodka translate --pipelines` makes those.
- Tests: 1,149 passed, none failed (`cargo test --locked --lib -p larp-gpu -p larp-shader -p larp-hle
  -p larp-game` and `cargo test --locked -p larp`).
- In game: a session of three hours (2026-12-13) with no GPU error, no stall over a second and about
  31 fps in the world, where the last build on 0.6.2 stopped on entering it. It ran at a 3840x2160
  output with the title's own upscaler, medium quality and no frame generation, and held up to 14.2
  of 15.4 GB of card memory. At 1080p with FSR Native AA and frame generation only a minute in the
  world has been played, at about 32 fps: the CPU sets the frame rate.
- A first start is slow: the heaviest compute programs take 4 to 5 s each in AMD's compiler, with
  larp-amd's translations too. Later starts load them from the cache.

## Running it from a launcher that builds from source

- Build: `cargo build --release --locked -p larp`; executable: `target\release\vodka.exe`.
- Arguments: `run "<game executable>" --execute`.
- `scripts\get-runtimes.ps1 -Components D3D12,FSR,SDL3` downloads the runtimes an AMD card uses.

Nothing else is needed. Where the launcher gives no value, this fork uses its own
(`apps/larp/src/fork_defaults.rs`), and the log names each one it used:

| Value | This fork's default | To change it |
|---|---|---|
| `LARP_DATA_DIR`, `LARP_CACHE_DIR` | `%LOCALAPPDATA%\vodka-amd\data` and `cache`, not larp's folders; `data` and `cache` beside the executable still win | Set them |
| `LARP_RESOLUTION` | `1920x1080` | Set it, or set it empty for the title's own size |
| `LARP_FSR_PATH` | `fsr` beside the executable, if the FidelityFX loader is there | Set it |
| Opening videos | Skipped (`-skipToIIS`) when the title is given no arguments | `LARP_SKIP_INTRO=0` |

They are in the code because a launcher's update can reset its own list of runners: upstream's
defaults then put this build's saves in larp's folder and bring back 4K and the videos.

`LARP_D3D12_DRED=1` adds device-removed details to crash reports and stays off by default.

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

[vodka-rdna](https://github.com/VGLALALA/vodka-rdna) is worth a look at each update: Radeon fixes
land there first.
