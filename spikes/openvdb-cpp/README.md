# OpenVDB evaluation spike

This is an optional, isolated C++ evaluation harness. It is not a production ORRERY dependency and does not place OpenVDB in the compositor's hot path.

## What it evaluates

- OpenVDB `PointIndexGrid` build and radial query against the same linear point array, with hit-count parity enforced.
- Index voxel size and active topology metrics.
- Sparse density and level-set grid creation.
- VDB file save/reopen and a world-grid sample sanity check.

The point-index workload is deliberately points/landmarks. It does not claim that PointIndexGrid is an AABB BVH or that a sparse voxel occupancy grid is the best discrete-object broad phase. Compare results with the compositor's linear and median-split BVH benchmarks, and include build/update cost and memory.

## Build and run

On Linux with the OpenVDB development package installed:

```sh
cmake -S spikes/openvdb-cpp -B build/openvdb-evaluation -DCMAKE_BUILD_TYPE=Release
cmake --build build/openvdb-evaluation --parallel
./build/openvdb-evaluation/orrery_openvdb_evaluation 100000
```

The executable accepts 1 to 5,000,000 deterministic points. It writes its temporary VDB file to the system temporary directory and removes it after round-trip validation.

## Interpretation

A faster point range query does not by itself justify OpenVDB for Window bounds. OpenVDB is a strong candidate for sparse point and volume workloads; BVH/R-tree remain the more natural candidates for object AABB broad phase. This harness is an initial API/feasibility benchmark; production selection still requires representative ORRERY distributions, p50/p95/p99, update/invalidation cost, memory and target-hardware runs.

The radial reference uses an **open radius** (`distance < radius`), matching OpenVDB's radial iterator semantics. Points exactly on the radius boundary are excluded; the deterministic test includes four boundary points so this convention is explicit.

## First verified CI result (OpenVDB 10.0.1, Ubuntu 24.04)

At 10,000 deterministic points and 1 m voxels, the successful run reported:

- Point-index build: **2.10 ms**
- Linear radial query: **8.63 µs**
- OpenVDB radial query: **9.35 µs**
- Hit parity: **109 / 109** (strictly inside the radius; boundary points excluded)

Thus PointIndexGrid did **not** beat the linear query at 10k in this workload, before amortising its build cost. It is not a candidate replacement for the compositor's AABB index on this size/distribution.

The same run round-tripped a density grid (2,109 active voxels) and a level set (4,982 active voxels). A 96×96 CPU raymarch prototype, clipped by a synthetic opaque depth plane at z=0, completed in **22.53 ms**, with 5,016 visible pixels. This validates sparse field sampling and basic front-to-back Beer–Lambert integration only; it is not the production wgpu renderer and has no ORRERY output integration.

The CI workflow now repeats the point benchmark at 100,000 points to measure the query/build crossover rather than extrapolating from 10k.

## Latest scale comparison (OpenVDB evaluation run 10)

| Points | Build | Linear radial query | OpenVDB radial query | Hits |
|---:|---:|---:|---:|---:|
| 10,000 | 1.27 ms | 7.61 µs | 10.02 µs | 109 / 109 |
| 100,000 | 2.32 ms | 171.42 µs | 10.24 µs | 112 / 112 |

The 100k query is about 16.7× faster; the ~2.32 ms build cost amortises after roughly 15 repeated queries for this exact workload. At 10k, OpenVDB is slower than linear and its build cost is not justified by a single query. Keep the index query-specific and benchmark real ORRERY point distributions.

The latest 96×96 CPU raymarch measured 15.14 ms, 5,016 visible pixels and mean alpha 0.36926, with an opaque depth clip at z=0. It remains an algorithmic smoke test, not a wgpu implementation.

## Cloud / smoke / fog field verification (OpenVDB run 12)

The evaluation now authors and reloads separate sparse fields for a cloud-like density volume, a vertically weighted smoke plume, broad low-density fog, and a level-set boundary. Latest successful CI output:

- Active voxels: cloud 2,109; smoke 2,485; fog 4,913; level set 4,982.
- At 10k points: index build 2.18 ms; linear query 8.56 µs; OpenVDB 9.83 µs; 109/109 hit parity.
- At 100k points: index build 3.88 ms; linear query 107.65 µs; OpenVDB 10.06 µs; 112/112 hit parity. This run's query speedup is about 10.7× and build amortisation about 40 repeated queries. Earlier CI runs varied, so treat this as a runner-specific diagnostic, not a stable service-level benchmark.
- Depth-clipped 96×96 CPU raymarch: cloud 22.60 ms / 5,016 visible pixels; smoke 23.43 ms / 5,130 pixels; fog 23.96 ms / 7,056 pixels.

This verifies sparse grid creation, file round-trip, sampling and a basic density-compositing algorithm for three effect profiles. It does not integrate the grids into ORRERY's USD asset resolver, scene lifecycle or wgpu renderer.


## Native grid metadata extraction gate

The round-trip harness now inspects the grids reopened from the VDB file rather than relying only on the in-memory grids used to write it. For each selected FloatGrid it extracts the grid name, OpenVDB value type, active voxel count and active index-space bounding box, and rejects empty or non-finite results. This is the first native metadata-extraction slice for the eventual adapter.

This remains an evaluation executable, not the production loader: it does not yet map ORRERY semantic labels, calculate world-space bounds, expose a stable C ABI, enforce descriptor byte/digest limits itself, or bind into Node/Rust. Those responsibilities remain explicit follow-on gates.


## Normalized native metadata output

The round-trip probe now emits one schema-versioned JSON object per inspected grid. Each record contains the grid name, native scalar field type, ORRERY semantic, normalized grid class, file grid count, active voxel count, isotropic voxel size, the 4×4 index-to-world matrix in ORRERY's row-vector convention, and world-space AABB derived by transforming all eight active index-bound corners.

The matrix and world bounds are derived from the reopened grid transform, not from the authoring parameters. The probe rejects transforms whose basis is not isotropic and orthogonal, because the current descriptor contract carries a scalar voxel size and cannot faithfully represent shear or anisotropic voxels. Asset byte count and SHA-256 remain resolver-owned inputs and are intentionally absent from native metadata output.

These JSON records are a versioned-boundary prototype, not yet a stable C ABI or production decoder. The evaluation workflow parses every record and checks required fields, finite numeric values, expected grid identity/class, matrix convention, voxel scale, and world bounds recomputed independently from the emitted index bounds and transform.


## TypeScript metadata adapter boundary

`@orrery/volume-service` exports `adaptOpenVdbMetadata(stdout, verifiedAsset)`. It parses the evaluation probe's line-oriented JSON records and maps the four supported reopened FloatGrid records into `VolumeGridMetadata`. It rejects unknown schemas, duplicate/unexpected grids, incomplete grid sets, invalid field semantics/classes/counts, non-finite/singular/non-isotropic/sheared transforms, and world bounds that do not recompute from active voxel-cell bounds. Byte count and SHA-256 are injected only from the resolver's verified staged-asset result. This is a metadata adapter, not a voxel decoder, process supervisor, stable C ABI or production native binding; the injected `VolumeDecoder` remains the decode boundary.


## Versioned native C ABI (initial integration boundary)

The evaluation build now produces `liborrery_openvdb_native.so.1` with a C ABI in `openvdb_c_api.h`. The ABI major remains 1; the current version is `0x00010001`. ABI 1.0 introduced metadata inspection for the four supported ORRERY FloatGrid profiles, while ABI 1.1 adds bounded batch sampling. The caller supplies a resolver-staged VDB path and grid name, then receives a schema-v1 JSON record in a caller-owned buffer. A size query reports the required capacity; no C++ allocation, OpenVDB object or native pointer crosses the ABI. Return codes distinguish invalid arguments, file errors, missing grids, unsupported grid contracts, invalid transforms, insufficient capacity and unexpected native exceptions.

The C ABI smoke test writes a real VDB fixture and checks ABI versioning, buffer sizing, successful metadata extraction, no partial writes on undersized buffers, missing-grid handling and invalid arguments. The API does not resolve URIs, verify SHA-256 or own resolver staging; those remain resolver/service responsibilities. This section describes the initial metadata-only ABI release. Subsequent increments added the Rust dynamic-loader wrapper, opaque decoded-grid handles, metadata retrieval from live handles, scalar world-space sampling, deterministic release and ABI 1.1 batch sampling. It remains an evaluation integration rather than a packaged production runtime.


## Native batch sampling boundary

The C ABI minor version is now 1 (`0x00010001`). It adds `orrery_openvdb_grid_sample_world_batch_v1`, accepting 1–65,536 interleaved XYZ world-metre positions and writing scalar values plus nearest-voxel active flags into caller-owned arrays. A batch acquires shared grid ownership once under the registry mutex and constructs one box sampler; the registry mutex is released before sampling begins. It avoids one FFI crossing per sample. The Rust wrapper exposes `OpenVdbGrid::sample_world_batch`, validates finite coordinates and count bounds, and returns owned `GridSample` values. The original scalar sampling symbol remains available. ABI 1.0 libraries remain loadable by the Rust bridge; batch sampling is exposed only when the optional ABI 1.1 symbol is present. The native evaluation and Rust integration workflow passed run [48067234532](https://github.com/zharia/orrery-window-manager/actions/runs/48067234532), including the real VDB fixture, batch checks, sparse-volume round-trip and metadata verification. This is a CPU reference API; it is not a GPU upload path and no performance claim is made until representative benchmarks are added.


## Scalar versus batch C ABI sampling benchmark

The dedicated `orrery_openvdb_sampling_benchmark` compares the scalar and batch C ABI against the same reopened synthetic density grid and deterministic 65,536-position workload. It exercises active and background regions, warms each path twice, records seven measured passes, and reports median nanoseconds per sample for batch sizes 1 through 65,536. It checks every value and active flag for parity; timing is diagnostic and is never a CI pass/fail threshold.

The benchmark preallocates coordinate and output buffers, so its timed loops exclude per-pass application-side allocation. Scalar calls incur one ABI crossing and sampler construction per point; batch calls amortise that boundary and sampler construction across each chunk. Registry lookup now briefly acquires shared ownership and releases the mutex before sampling. The reported comparison therefore measures the actual current public C ABI paths, not an isolated sampler microbenchmark. Results are runner- and workload-specific; use target hardware and representative scene distributions before choosing a production batch size.


### Latest CI measurement (2026-12-08)

OpenVDB evaluation run [48068648056](https://github.com/zharia/orrery-window-manager/actions/runs/48068648056), on Ubuntu 24.04 / OpenVDB 10.0.1, completed the benchmark successfully. For the 65,536-position workload, scalar sampling measured **167.433 ns/sample**. Batch results were:

| Batch size | Batch ns/sample | Speedup |
|---:|---:|---:|
| 1 | 169.585 | 0.99× |
| 16 | 91.005 | 1.84× |
| 64 | 85.141 | 1.97× |
| 256 | 83.355 | 2.01× |
| 1,024 | 82.890 | 2.02× |
| 4,096 | 82.827 | 2.02× |
| 16,384 | 82.733 | 2.02× |
| 65,536 | 82.582 | 2.03× |

The principal improvement appears between batch sizes 1 and 16; gains largely flatten by 256. This supports bounded batches and argues against unbounded accumulation solely for throughput. It does **not** establish a production batch size: the workload is synthetic, timings are from a shared CI runner, and the registry mutex protects only handle lookup and shared-ownership acquisition; sampling proceeds outside the registry lock. Target-hardware measurements and representative scene distributions are still required. The benchmark checks value and active-flag parity; CI has no timing threshold.

### Pre-refinement concurrent-reader baseline (2026-12-08)

OpenVDB evaluation run [48070329415](https://github.com/zharia/orrery-window-manager/actions/runs/48070329415) passed the scalar/batch parity checks and the concurrent-reader diagnostic. The benchmark launches 1, 2, 4 and 8 workers against one immutable grid; each worker processes 65,536 positions in 4,096-point batches with private output buffers. Five trials are reduced to median elapsed time, and every worker's checksum is checked against the scalar reference.

| Workers | Total samples | Samples/second | Scaling vs. one worker |
|---:|---:|---:|---:|
| 1 | 65,536 | 17.24 M | 1.00× |
| 2 | 131,072 | 18.11 M | 1.05× |
| 4 | 262,144 | 18.74 M | 1.09× |
| 8 | 524,288 | 18.63 M | 1.08× |

This diagnostic calls the C ABI directly and therefore isolates native-side contention from the additional Rust bridge mutex. At the time of this baseline, the native registry mutex was held across each complete sampling operation, so the weak scaling was consistent with serialisation at that boundary. The timer starts after all worker threads have been created, and includes barrier release, worker execution and joins. The shared CI runner is not a controlled performance environment; the numbers are diagnostic, not a throughput claim. The next engineering gate is to establish and test concurrent-read and release semantics before changing handle ownership or lock scope. In particular, an in-flight sample must retain the grid after concurrent handle release, and stale handles must never alias subsequently loaded grids.

### Concurrent native and Rust readers (2026-12-08)

The native handle registry now stores shared ownership of immutable decoded grids. Each ABI operation resolves its opaque token under the registry mutex, copies a `shared_ptr`, then releases the mutex before metadata inspection or sampling. Handle tokens are monotonically allocated IDs carried through the existing opaque `void*` ABI; they are not dereferenced or reused, preventing a released handle from aliasing a later allocation. Releasing a handle removes it from the registry, while in-flight operations retain their own shared reference and may complete safely. New lookups of a released token return the stale-handle status.

The Rust bridge no longer serializes calls behind a process-wide mutex. Its library/function pointers are immutable after load, and `OpenVdbGrid` is `Send + Sync` under the native lifetime and immutability contract. The native C ABI smoke test exercises eight concurrent readers, release during reader activity, stale-handle rejection and token non-reuse. The Rust native integration test performs eight concurrent batch readers against one grid.

OpenVDB evaluation [48073216944](https://github.com/zharia/orrery-window-manager/actions/runs/48073216944) and full CI [48073216887](https://github.com/zharia/orrery-window-manager/actions/runs/48073216887) both passed on commit `1c8415327d294d588d09d063d6d694a5c7e27cf1`.

The same OpenVDB evaluation runner measured concurrent C ABI throughput as follows:

| Readers | Samples per second | Scaling vs. one reader |
|---:|---:|---:|
| 1 | 11.79 M | 1.00× |
| 2 | 23.65 M | 2.01× |
| 4 | 27.49 M | 2.33× |
| 8 | 23.30 M | 1.98× |

The best observed throughput occurred at four readers; eight readers regressed, consistent with saturation or contention elsewhere in the shared runner. Thread creation is excluded, while barrier release, worker execution and joins are included. These synthetic CI measurements validate that the previous near-flat scaling was not an unavoidable property of the API, but do not establish target-hardware scaling or an optimal production worker count.

### Post-refinement scalar/batch and concurrent-reader measurements (2026-12-08)

After narrowing registry locking and removing the Rust bridge-wide mutex, OpenVDB evaluation [48073216944](https://github.com/zharia/orrery-window-manager/actions/runs/48073216944) measured the following scalar/batch results for 65,536 positions:

| Batch size | Batch ns/sample | Speedup vs scalar |
|---:|---:|---:|
| Scalar | 176.563 | 1.00× |
| 1 | 171.177 | 1.03× |
| 16 | 91.496 | 1.93× |
| 64 | 85.345 | 2.07× |
| 256 | 83.574 | 2.11× |
| 1,024 | 83.085 | 2.13× |
| 4,096 | 82.802 | 2.13× |
| 16,384 | 82.802 | 2.13× |
| 65,536 | 82.803 | 2.13× |

The batch curve still flattens near 256 samples. The concurrency test on the same runner measured 11.79 M, 23.65 M, 27.49 M and 23.30 M samples/s at 1, 2, 4 and 8 readers (1.00×, 2.01×, 2.33× and 1.98×). Four readers were fastest in this run; eight readers regressed. Neither result selects a production batch size or worker count.

## Per-pixel depth-aware CPU volume compositing reference (2026-12-08)

The CPU reference raymarch now consumes a 96×96 per-pixel opaque-depth buffer rather than a single hard-coded depth plane. Each orthographic ray integrates front-to-back from camera Z=12 metres and stops at that pixel's first opaque depth. Depth samples are checked for finiteness and camera-range bounds. The prototype reports accumulated alpha and visible-pixel counts; it does not yet produce a displayable image or integrate with wgpu/Smithay.

OpenVDB evaluation [48074234239](https://github.com/zharia/orrery-window-manager/actions/runs/48074234239) passed the depth invariants: a depth plane in front of the volume produced zero volume alpha; a plane through the volume produced accumulated alpha 3,403.10; the full volume produced 4,036.66; and a horizontally varying depth buffer produced 2,868.89. The varying-depth case integrated 443,182 sample positions. The same 96×96 CPU diagnostic measured approximately 14.68 ms for cloud, 15.37 ms for smoke and 16.25 ms for fog on the shared runner. These timings are diagnostic only.

This establishes a CPU reference for per-pixel opaque-depth clipping and front-to-back density accumulation. It does not yet satisfy S007-05's GPU rendering, camera-motion presentation or hardware-performance exit criteria.

## NanoVDB conversion and host sampling evaluation (2026-12-08)

The evaluation now converts the same sparse OpenVDB FloatGrid into NanoVDB using the OpenVDB 10.0.1 `openToNanoVDB` API. It validates 65,536 deterministic world-space samples, trilinear interpolation values and nearest-voxel active flags before timing either representation. Both paths use two warm-up passes and seven measured passes; the median is reported. Memory reports compare OpenVDB `memUsage()` with NanoVDB's contiguous `GridHandle::size()`.

OpenVDB evaluation [48075986502](https://github.com/zharia/orrery-window-manager/actions/runs/48075986502) passed on Ubuntu 24.04 / OpenVDB and NanoVDB 10.0.1:

| Metric | OpenVDB | NanoVDB |
|---|---:|---:|
| Representation bytes | 2,829,016 | 2,829,600 |
| Median sampling time | 76.924 ns/sample | 61.377 ns/sample |
| Throughput | 13.00 M samples/s | 16.29 M samples/s |
| Active samples per pass | 16,258 | 16,258 |

NanoVDB conversion took 2.775 ms. Its buffer was 584 bytes (0.021%) larger than the OpenVDB tree's reported memory. Host sampling was 1.253× faster for this workload, with identical accumulated checksum and active-sample count. At this workload size the measured sampling-time saving is about 1.02 ms per 65,536-sample pass, so the one-time conversion cost would be amortised after roughly three such passes. This is a synthetic CPU benchmark; it excludes GPU upload, shader traversal, memory residency, and real scene sampling distributions.

NanoVDB is a static-topology representation: it is suited to read-heavy volume playback/rendering, not topology mutation as a substitute for OpenVDB authoring/simulation. The 10.0.1 `PNanoVDB` surface is pointerless and provides C99/GLSL/HLSL-oriented access; it is not a WGSL implementation. The wgpu path therefore still needs a deliberate WGSL traversal port or another compatible representation. No GPU sampling or rendering claim is made.

The GitHub Actions workflow now retains the 10k/100k evaluation logs, metadata records, scalar/batch benchmark and NanoVDB comparison CSV as a 14-day artifact for each run. The artifact for [48075986502](https://github.com/zharia/orrery-window-manager/actions/runs/48075986502) is `openvdb-evaluation-f32fcdc8d8313630251eba5130fe6159305eb851`.

### Pointerless NanoVDB C traversal parity (2026-12-08)

The comparison now includes the OpenVDB 10.0.1 `PNanoVDB.h` pointerless C API, compiled in C mode with 32-bit offsets and buffer bounds checks enabled. The evaluation constructs a pointerless buffer view over the same contiguous NanoVDB `GridHandle`, applies the embedded inverse map, traverses the root/tree using a read accessor, and performs eight-corner trilinear interpolation. It compares 65,536 deterministic world-space samples against OpenVDB and the higher-level NanoVDB sampler; value tolerance is 1e-4 and nearest-voxel active flags must match exactly.

OpenVDB evaluation [48076840784](https://github.com/zharia/orrery-window-manager/actions/runs/48076840784) passed. On that runner:

| Representation | Median ns/sample | Throughput |
|---|---:|---:|
| OpenVDB | 48.117 | 20.78 M/s |
| NanoVDB C++ accessor | 41.131 | 24.31 M/s |
| PNanoVDB pointerless C traversal | 43.175 | 23.16 M/s |

All paths reported 16,258 active samples. OpenVDB and NanoVDB checksums matched; pointerless C differed by 0.0002 in the aggregate checksum while meeting the per-sample 1e-4 tolerance. The pointerless C path was about 1.114× faster than OpenVDB and about 5% slower than the higher-level NanoVDB accessor in this synthetic CPU workload. The same conversion produced a 2,829,600-byte NanoVDB buffer from a 2,829,016-byte OpenVDB tree in 1.821 ms.

This is a useful reference for the eventual WGSL port: it validates address arithmetic, root/tree traversal, map inversion, active masks and trilinear reconstruction against the official NanoVDB accessor. It is still CPU C code, not WGSL or GPU execution. The NanoVDB 10.0.1 `PNanoVDB.h`, `OpenToNanoVDB.h` and related headers declare MPL-2.0; production use and any shader-porting work require an explicit licensing review. The documented graphics-language surface includes C99/GLSL/HLSL but not WGSL, so WGSL traversal remains ORRERY implementation work.

## Sparse linear brick-atlas CPU evaluation (2026-12-08)

A density-only brick atlas is now evaluated alongside OpenVDB and NanoVDB. It partitions the active voxel bounding box into 4³, 8³ or 16³ bricks, allocates only bricks containing active density voxels, and stores a dense `u32` brick-index map plus contiguous `f32` brick values. Sampling performs the same eight-corner trilinear interpolation as the OpenVDB reference. Every one of the 65,536 deterministic world-space samples is checked to 1e-5 before timing.

OpenVDB evaluation [48077607396](https://github.com/zharia/orrery-window-manager/actions/runs/48077607396) passed. Results on the same runner and workload:

| Brick edge | Bricks | Map bytes | Value bytes | Total bytes | Build | Median sample | Throughput |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 4 | 1,166 | 8,788 | 298,496 | 307,284 | 2.224 ms | 40.385 ns | 24.76 M/s |
| 8 | 184 | 1,372 | 376,832 | 378,204 | 2.342 ms | 40.577 ns | 24.64 M/s |
| 16 | 30 | 256 | 491,520 | 491,776 | 2.565 ms | 41.111 ns | 24.32 M/s |

For this compact spherical density field, 4³ bricks were both smallest and fastest: 307 KB total, about 9.2× smaller than the 2.83 MB NanoVDB buffer and 2.83 MB OpenVDB tree report. Throughput was about 1.54× the NanoVDB C++ sampler and 1.89× OpenVDB in this run. Build time was 2.224 ms. These figures are synthetic and runner-specific.

Important limitations: this is a density-only derived layout with zero background and a dense brick-index grid spanning the active bounding box. Widely separated active regions can make that map sparse and wasteful; inactive non-zero tiles and non-density grid semantics are not covered. The representation is a pair of linear CPU arrays suitable for a wgpu storage-buffer experiment, not an actual GPU texture, WGSL shader or renderer.

The next test should move these arrays unchanged into WGSL storage buffers, implement world-to-index and trilinear sampling, and compare GPU outputs with this CPU reference. GPU upload lifetime, device memory, sparse map strategy and camera-depth compositing remain unverified.

## WGSL brick-atlas sampling kernel — syntax/validation gate

Added `brick_atlas.wgsl`, a compute-stage storage-buffer sampler for the CPU brick-atlas layout. Bindings are: dense `u32` brick map, contiguous `f32` voxel values, world-space sample positions, result storage, and a uniform block containing active-bounds origin/extent, brick dimensions/size, sample count and world-to-index matrix. The kernel performs bounds-checked brick lookup and eight-corner trilinear interpolation.

OpenVDB evaluation [48078326044](https://github.com/zharia/orrery-window-manager/actions/runs/48078326044) passed WGSL parsing and semantic validation using Naga CLI 27.0.0. Full CI [48078326093](https://github.com/zharia/orrery-window-manager/actions/runs/48078326093) passed all seven jobs.

This is shader validation only. No wgpu device, storage-buffer upload, compute dispatch, readback, GPU/CPU parity or physical GPU timing has yet been exercised. The next increment is a small wgpu compute harness that uploads the exact CPU brick buffers, dispatches this kernel and compares every result against the OpenVDB/CPU-brick reference.

## WGSL compute execution and CPU parity (2026-12-08)

The same 4³ linear brick-atlas layout now executes through a standalone wgpu 31 GLES compute harness in `spikes/wgpu-brick-atlas`. The harness uploads the `u32` brick map and contiguous `f32` brick values as storage buffers, supplies deterministic world-space positions and the world-to-index matrix, dispatches `sample_main`, reads the results back, and compares every density value against the CPU reference.

Rust OpenUSD evaluation [48081599023](https://github.com/zharia/orrery-window-manager/actions/runs/48081599023) passed on Mesa llvmpipe (LLVM 20.1.2, software CPU adapter):

- 65,536 samples; 1,166 occupied 4³ bricks.
- Brick map: 8,788 bytes; voxel values: 298,496 bytes.
- Maximum absolute CPU/GPU difference: 0.0; mean absolute difference: 0.0.
- GPU checksum: 6146.245449244976.
- Dispatch + readback + synchronization: 239.193 ms on llvmpipe.

The reported time includes command submission, software execution, readback and synchronization; it is not isolated shader time and must not be used as a hardware performance estimate. This proves that the shader's storage-buffer traversal, sparse-brick lookup, world-to-index mapping and trilinear interpolation execute correctly through wgpu GLES on a software adapter. It does not prove physical GPU support, zero-copy upload, renderer integration or production performance.

Run locally with Mesa software rendering using:

```sh
LIBGL_ALWAYS_SOFTWARE=1 EGL_PLATFORM=surfaceless cargo run --manifest-path spikes/wgpu-brick-atlas/Cargo.toml --release -- --fallback
```

The OpenUSD evaluation workflow now formats and lints the standalone harness, runs the compute/readback parity check, and retains both Cargo lockfiles as a short-lived workflow artifact. Changes to the harness or the shared WGSL shader trigger this workflow on `development` and `main`.

## Depth-aware WGSL volume raymarch parity (2026-12-08)

The shared brick-atlas shader now has a second compute entry point, `raymarch_main`. It integrates density front-to-back using Beer–Lambert transmittance, samples the same sparse 4³ brick layout, and stops at a per-pixel opaque-depth limit. A 96-step maximum bounds execution. The harness uses a fixed orthographic camera and four depth scenarios (near clipping, mid-volume clipping, full-volume traversal, and a horizontally varying depth surface). It compares alpha and integrated sample counts against the CPU reference and the existing OpenVDB CPU evaluation's aggregate alpha sums.

Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe (LLVM 20.1.2, software CPU adapter):

- 96×96 pixels × 4 depth scenarios = 36,864 rays.
- 63 occupied 4³ bricks for the radius-8 density fixture.
- Maximum absolute GPU/CPU alpha error: 0.0000014305115.
- Mean absolute GPU/CPU alpha error: 0.0000001218351.
- Maximum integrated-sample-count delta: 0.
- GPU alpha sums: `[0.0, 3403.0997376441956, 4036.6619198322296, 2868.8842787742615]`.
- CPU alpha sums: `[0.0, 3403.101293683052, 4036.6632439494133, 2868.8854135870934]`.
- Visible pixels by scenario: `[0, 5016, 5104, 4080]`.
- Dispatch/readback/synchronization: 195.136 ms on llvmpipe.

The GPU aggregate alpha sums also remain within 0.5 of the C++ OpenVDB reference aggregates. The timing includes command submission, software execution, readback and synchronization; it is not isolated shader time or a physical-GPU performance result.

This is a density-only orthographic raymarch correctness experiment. It does not yet implement perspective rays, a production transfer function, coloured lighting, real compositor depth-texture binding, scene compositing, temporal accumulation or volume streaming. It is not integrated into ORRERY's compositor. Physical GPU execution and performance remain unverified.


## wgpu depth-aware volume raymarch parity — 2026-12-08

The wgpu 31 GLES harness now executes both the density sampling kernel and a depth-aware raymarch entry point from `brick_atlas.wgsl`. The raymarch traverses the 4³ sparse brick atlas, applies Beer–Lambert transmittance accumulation, clips each ray against a supplied opaque-depth value, and returns per-ray alpha, transmittance and integrated sample count.

Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe (LLVM 20.1.2, software CPU adapter); full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) passed:

- 36,864 rays across a 96×96 field and four depth scenarios.
- 63 occupied 4³ bricks in the raymarch fixture.
- Maximum absolute GPU/CPU alpha error 0.000001431; mean error 0.000000122.
- Maximum integrated-sample-count delta: 0.
- GPU alpha aggregates: 0.0, 3403.0997376, 4036.6619198, 2868.8842788.
- CPU alpha aggregates: 0.0, 3403.1012937, 4036.6632439, 2868.8854136.
- Raymarch dispatch/readback/synchronization: 195.136 ms on llvmpipe.

The raymarch timing includes software execution, command submission, readback and synchronization; it is not a physical-GPU performance result. This is a compute-stage transmittance/alpha proof, not a displayable color image or compositor integration. Lighting/color accumulation, live opaque-depth input, frame lifecycle integration, streaming/residency, and physical-GPU performance remain open.
