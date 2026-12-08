# wgpu density brick-atlas evaluation

This isolated executable runs the shared `spikes/openvdb-cpp/brick_atlas.wgsl` compute shader through wgpu 31's GLES backend. It is a validation harness, not a compositor dependency.

## What it verifies

- Uploads a compact 4³ brick map and contiguous scalar density values as storage buffers.
- Supplies a world-to-index transform and deterministic world-space sample positions.
- Executes the WGSL sparse-brick lookup and trilinear interpolation.
- Reads back all 65,536 samples and compares each result against a CPU reference.
- Reports adapter/backend identity, buffer sizes, checksum, error and dispatch/readback time.

The fixture matches the OpenVDB CPU benchmark's 49³ index-space spherical density field and 1,166 occupied 4³ bricks.

## Run

```sh
LIBGL_ALWAYS_SOFTWARE=1 EGL_PLATFORM=surfaceless cargo run --release -- --fallback
```

The evaluation workflow also runs formatting, Clippy and this compute/readback test on pushes to `development` and `main`.

## Verified software result

Rust OpenUSD evaluation [48081599023](https://github.com/zharia/orrery-window-manager/actions/runs/48081599023) passed on Mesa llvmpipe (LLVM 20.1.2):

- 65,536 samples; 1,166 bricks.
- Brick map: 8,788 bytes; voxel values: 298,496 bytes.
- Maximum and mean absolute error against CPU: 0.0.
- Checksum: 6146.245449244976.
- Dispatch/readback/synchronization: 239.193 ms.

The elapsed time includes CPU command submission, software execution, readback and synchronization. It is not isolated GPU kernel time and is not a physical-GPU performance result.

## Not established

This harness does not implement raymarching, opacity/depth compositing, volume animation, streaming, GPU residency management, or ORRERY compositor integration. It does not prove physical GPU support or zero-copy upload. Those remain separate gates.
## Depth-aware raymarch

The same WGSL module also exposes `raymarch_main`. The harness evaluates a 96×96 orthographic image in four depth scenarios: a shallow occluder, a mid-volume occluder, a full-volume traversal and a horizontally varying opaque-depth surface. Each ray integrates scalar density front-to-back using Beer–Lambert transmittance. The step count is explicitly capped at 96.

Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on llvmpipe: 36,864 rays; 63 occupied 4³ bricks; maximum GPU/CPU alpha error 1.4305115e-6; mean error 1.2183510e-7; zero integrated-sample-count delta. GPU and CPU aggregate alpha sums match within the OpenVDB C++ fixture's 0.5 tolerance. Dispatch/readback/synchronization was 195.136 ms on the software adapter.

This remains a scalar-density correctness experiment. The output is alpha/transmittance/sample-count diagnostics, not production RGBA shading. Real scene depth binding, perspective rays, transfer functions, lighting, scene compositing, streaming, compositor integration and physical-GPU performance are not yet implemented.