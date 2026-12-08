# wgpu density brick-atlas evaluation

This isolated executable runs the shared `spikes/openvdb-cpp/brick_atlas.wgsl` compute shader through wgpu 31's GLES backend. It is a validation harness, not a compositor dependency.

## What it verifies

- Uploads a compact 4³ brick map and contiguous `f32` voxel values as storage buffers.
- Supplies deterministic world-space sample positions and a world-to-index transform.
- Executes bounds-checked sparse-brick lookup and eight-corner trilinear interpolation.
- Reads back 65,536 density samples and compares every value against a CPU reference.
- Executes a depth-aware volume raymarch over a 96×96 pixel field with four opaque-depth scenarios.
- Compares per-ray alpha against a CPU raymarch reference and checks integrated sample counts.
- Reports adapter/backend identity, buffer sizes, checksums, error and dispatch/readback time.

The point-sampling fixture uses a 49³ index-space spherical density field and 1,166 occupied 4³ bricks. The raymarch fixture uses a separate radius-8 density sphere represented by 63 occupied 4³ bricks.

## Run

```sh
LIBGL_ALWAYS_SOFTWARE=1 EGL_PLATFORM=surfaceless cargo run --release -- --fallback
```

The Rust OpenUSD evaluation workflow runs formatting, Clippy, GLES device smoke, both compute paths, tests and reproducible lockfile generation on pushes to `development` and `main`.

## Verified software result

Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe (LLVM 20.1.2, software CPU adapter). Full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) also passed.

**Density sampling**

- 65,536 samples; 1,166 occupied 4³ bricks.
- Brick map: 8,788 bytes; voxel values: 298,496 bytes.
- Maximum and mean absolute CPU/GPU error: 0.0.
- GPU checksum: 6146.245449244976.
- Dispatch/readback/synchronization: 104.903 ms.

**Depth-aware raymarch**

- 36,864 rays: 96×96 pixels across four depth scenarios.
- Raymarch atlas: 63 occupied 4³ bricks.
- Maximum absolute alpha error: 0.000001431; mean absolute error: 0.000000122.
- Maximum integrated-sample-count delta: 0.
- GPU alpha sums: `[0.0, 3403.0997376, 4036.6619198, 2868.8842788]`.
- CPU alpha sums: `[0.0, 3403.1012937, 4036.6632439, 2868.8854136]`.
- Dispatch/readback/synchronization: 195.136 ms.

Both elapsed times include CPU command submission, software execution, readback and synchronization. They are not isolated kernel timings or estimates for physical GPUs.

## Scope and remaining work

The raymarch pass computes per-ray transmittance and alpha with opaque-depth clipping. It does not yet accumulate a lighting/color model, write a displayable color image, sample the compositor's live opaque depth buffer, or integrate with the ORRERY frame lifecycle.

The generated 192×192 PPM arranges the four depth scenarios in a 2×2 panel: fully occluded, near opaque-depth clipping, full volume, and varying depth. The run fails if the fully occluded panel contains visible volume pixels or if any of the other panels has no visible contribution. It reports an FNV-1a 64-bit checksum of the complete PPM bytes to make artifact comparisons easy; the checksum is diagnostic rather than a cross-driver golden image because floating-point output can vary by adapter.

The harness does not prove physical GPU support/performance, streaming, GPU residency management, temporal volume updates, or production suitability of the linear brick map. Next: add premultiplied color accumulation and deterministic image output, then integrate a depth source and volume pass into the compositor. Benchmark on a physical target GPU before selecting production upload formats or tuning step sizes.
