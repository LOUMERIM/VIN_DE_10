# Windows 10 + RDNA1 (no mesh shaders): what this branch changes

This branch starts from `avatarmanz/VIctory-7900XTX` at `0dec5dc` and adds
two upstream pull requests that the fork does not carry, plus one fix found
while testing both on an RX 5700. The rest of the tree is unchanged.

Tested on one machine: Windows 10 19045, Ryzen 5 3600, 16 GiB, Radeon RX 5700
8 GB (RDNA1, `MeshShaderTier = 0`), driver 32.0.21045.29003.

## What was added

| Change | Where | What it does |
|---|---|---|
| Agility SDK (upstream PR #969) | `victory-shader/src/emit/agility.rs` (new), `emit/host.rs`, `victory-gpu/src/{host,pipeline/host}.rs` | Loads an app-local `D3D12Core.dll` through `ID3D12SDKConfiguration1`, so Windows 10 reaches shader model **6.6** and accepts the `0xc01` (1.1 heap-indexing) root-signature flags. Without it every host pipeline is refused on Windows 10. |
| Mesh → compute fallback (upstream PR #961) | `emit/mesh_vs.rs`, `emit/shader.rs`, `emit/lower.rs`, `emit/mod.rs`, `victory-gpu/src/{pipeline,draw}.rs`, `pipeline/host.rs` | Runs a mesh program as a compute dispatch plus a fallback vertex shader, for GPUs with no mesh shader. Bindings move to spaces 8/9 (`MESH_COMPUTE_SPACES`) so they stay clear of the pixel shader's. Adds the `mesh-compute` subcommand to measure coverage. |
| Static sampler spaces per stage | `victory-gpu/src/pipeline/host.rs` | Each stage's static samplers now get their own space (`SAMPLER_SPACE_PER_STAGE`). Before, a pixel shader's `s0` and the compute form of a mesh program's `s0` both named space 0, which makes a root signature D3D12 refuses. |

## Status on this machine

Measured, in this order:

1. **Menus work.** Language selection, legal notice, main menu: 30 fps,
   1.9 GB VRAM, 7.8 GB private memory.
2. **Every mesh program translates.** `victory mesh-compute <game dir>`:
   `9282 programs, 9282 translated as compute, 0 failed`, layout
   128 threads / 128 vertices / 128 primitives a group.
3. **The world does not survive its first frame.** Entering story mode ends
   the run in `a host command list did not close (0x80070057)` — a command
   D3D12 refuses — or in a device removal (`0x887A0006`). This happened in
   **9 of 9 runs**, on a different pipeline each time.

What was ruled out, each by a run: game files (208.6 GB, 0 imports missing),
shader translation, the per-frame pipeline wait budget (30 s: the crash only
moved later), dropped dispatches (`-Safe`: none dropped, still crashed),
VRAM (a 3 GB texture budget and residency limits: still crashed), resolution
(720p at half scale: still crashed), pipeline worker concurrency (1 worker:
still crashed), descriptor-heap synchronisation, and RTSS/Afterburner hooks
(stopped: still crashed).

The D3D12 debug layer could not be used here: `d3d12SDKLayers.dll` from
Agility 1.620.2 fails to give `ID3D12Debug` on this system (`0x887A002D`).

## Reproducing

```powershell
$env:VICTORY_GAME_DIR = '<your dump>'
$env:VICTORY_UPSCALER  = '6'        # the title's own upscaler; FSR4's
                                    # DeserializeComputePipelineStateX fails here
$env:VICTORY_LEVELS_ON_DEMAND = '1'
$env:VICTORY_PIPELINE_WAIT_MS = '0'
$env:VICTORY_SCREEN_WAIT_MS = '60000'

target\release\victory.exe run '<dump>\game_scarlett_master.exe' `
    --execute --console series-s
```

`VICTORY_PIPELINE_WORKERS=1` and `VICTORY_EARLY_ALL=1` change how far the
first frame gets, but not whether it ends.

## Where a fix would start

The refusal is deterministic and always in the world's first frame, whose
content differs from run to run only in which pipeline is named. Two facts
worth knowing for anyone picking this up:

- The pipeline is **created successfully** (`host pipeline shaders=[...]`)
  before the list is refused, so it is not a pipeline-creation failure.
- With a "close tolerant" switch (`CLOSE_TOLERANT=1`, added on a private branch, not
  here) a refused list can be dropped instead of ending the process; the run
  then dies in `D3D12Core.dll` with `rdi = 0x80070057`, i.e. the runtime's
  own state is already inconsistent by then. Dropping the list is therefore
  not a fix.

The next step is the D3D12 debug layer on a system where it loads, or a
binary search over what the first world frame records (bindings, indirect
arguments, depth twins, texture tables) until the refused command is found.

## Licence and asset policy

Same as the tree it comes from: GPL-3.0-or-later. No game files, no
screenshots, no dumps, no derived data are in this branch; `cargo xtask
policy` passes (`267 files ok`). The one exception the repository already
carries, `crates/victory-formats/src/bcpack-tables.bin`, is unchanged.
