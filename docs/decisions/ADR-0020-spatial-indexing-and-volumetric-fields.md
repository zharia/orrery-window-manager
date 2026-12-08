# ADR-0020: Spatial Indexing and Volumetric Fields

- **Status:** Accepted architectural direction; native dependency and production integration gated
- **Date:** 2026-12-07
- **Related:** ADR-0017, ADR-0018, ADR-0019

## Context

ORRERY is a persistent spatial environment, not merely a collection of windows arranged on a plane. Its shared world is expected to contain Workspace regions, Wayland presentation planes, native 3D objects, anchors, navigational landmarks and eventually volumetric phenomena such as clouds, smoke, fog and other atmospheric or visual effects.

OpenUSD is already the canonical composed scene-description system. It provides hierarchy, composition, transforms, geometry schemas, authored bounds and durable asset references. It is not, by itself, a specialised acceleration structure for every spatial query, nor is it a volumetric simulation or rendering engine.

OpenVDB provides sparse hierarchical volumetric grids, point-indexing structures and algorithms for volumetric data. It is highly relevant to sparse fields and volumetric effects, but it should not be mistaken for a universal index of discrete scene objects or a complete renderer.

## Decision

Adopt a **Spatial Index and Field Engine** as a derived subsystem alongside OpenUSD, with OpenVDB as the preferred candidate for sparse volumetric fields and point-oriented spatial indexing, subject to a benchmark and integration gate.

### 1. Authority and representation

- OpenUSD remains the canonical composed scene description and the durable source for authored spatial arrangements, geometry descriptions, transforms, asset references and scene composition.
- Node remains authoritative for ORRERY entity identity, domain relationships, Workspace assignment, lifecycle and authorisation.
- Spatial indexes and field grids are derived, revisioned, rebuildable representations. They never create entity identity, membership, ownership or authorisation.
- Stable ORRERY IDs—not USD prim paths, voxel coordinates or OpenVDB tree addresses—identify indexed entities.
- Every derived spatial snapshot identifies its source scene revision, coordinate frame, index generation and relevant transform/calibration metadata. Stale results are rejected or recomputed.
- No OpenUSD object, OpenVDB object, native pointer, prim path or grid implementation type crosses TypeScript/Hyrx contracts. Public contracts use stable IDs, revisions, explicit coordinates and bounded typed query/result records.

### 2. Separate query structures by workload

Do not force all spatial queries through OpenVDB.

- **Discrete object bounds and broad phase:** evaluate a BVH or R-tree for AABB, frustum and ray broad-phase queries.
- **Point and landmark queries:** evaluate OpenVDB PointIndexGrid / PointDataGrid against simpler alternatives.
- **Sparse volumetric fields:** use OpenVDB grids for occupancy, density, signed-distance and other sampled scalar/vector fields where sparse hierarchical storage is advantageous.
- **Exact geometry and narrow phase:** use the owning geometry/query implementation after broad-phase candidates have been identified.

The chosen implementation may use more than one acceleration structure. A single universal spatial database is not a goal.

### 3. Volumetric content and effects

ORRERY should support authored and procedural volumetric content including clouds, smoke, fog, dust, mist and similar effects.

- OpenUSD owns the scene-level description: volume placement, transforms, bounds, material/visual parameters, asset references, ownership and composition.
- OpenVDB is the preferred candidate for sparse voxel data, density fields, level sets and simulation/cache interchange.
- The Presentation Engine owns volume sampling, view-dependent evaluation, compositing and rendering. OpenVDB does not itself provide ORRERY's final renderer.
- NanoVDB may be evaluated as a compact GPU-friendly representation for shader-side sampling. Its use depends on the selected wgpu/device path, upload costs, memory pressure and target hardware.
- The first implementation target is playback/rendering of bounded, precomputed volume assets. Real-time fluid simulation, weather simulation and physically based participating-media transport are not prerequisites.
- Volumetric effects are optional scene content. Their absence or failure must not impair the 2D desktop, native Wayland lifecycle, input routing or Workspace navigation.

OpenUSD volume schema/plugin interoperability and the asset pipeline must be tested rather than assumed. If a target OpenUSD build cannot compose the required OpenVDB volume assets natively, an explicit versioned ORRERY asset adapter may bridge the formats without making OpenVDB objects part of public scene contracts.

### 4. Coordinate and revision invariants

- ORRERY world space remains right-handed, Y-up and metre-based as declared by the scene contract.
- Every OpenVDB grid has an explicit index-to-world transform compatible with the declared ORRERY coordinate frame. Grid voxel size is not inferred from array dimensions or renderer scale.
- Stage-to-world and grid-to-world transforms are explicit, validated and revisioned.
- Derived data records the exact source scene revision and index generation. Updates publish atomically; partial rebuilds are not visible as current state.
- Queries are bounded, cancellable and asynchronous where they may exceed a small deterministic budget. No grid construction, scene composition, volume loading or expensive spatial query is permitted synchronously in compositor frame/input hot paths.
- Asset loading has explicit provenance, path/resolver policy, byte/voxel limits, memory budgets, decompression limits and cancellation.

### 5. Rendering and performance

The preferred strategic renderer remains Rust/wgpu under ADR-0018, with Smithay retaining native Wayland presentation authority.

Volume rendering must be evaluated against the actual GPU interop path, not assumed from the existence of a wgpu backend. The prototype should compare CPU sampling, GPU texture/brick upload and NanoVDB-style device-side sampling where supported. It must include transparent compositing order, depth interaction with opaque geometry, temporal updates, camera movement and graceful degradation.

The implementation must preserve demand-driven rendering and bounded resource use. Volume data should be loaded as bounded working sets, with level-of-detail, streaming and eviction policies before large scenes are accepted.

## Consequences

### Positive

- ORRERY can represent and render volumetric atmosphere and effects as native spatial content.
- Spatial queries gain specialised acceleration without overloading the canonical scene graph.
- OpenVDB offers a mature sparse-grid and point-indexing foundation rather than requiring an ORRERY-specific voxel tree.
- Derived indexes can be discarded and rebuilt without changing canonical scene state.

### Costs and risks

- OpenVDB adds a substantial C++ dependency and native build/ABI/packaging burden.
- CPU sparse grids, GPU representations and OpenUSD asset composition introduce conversion, synchronisation and memory costs.
- A volume renderer, asset pipeline, streaming policy and compositing model still need to be designed and implemented.
- OpenVDB may be excessive for ordinary window picking; BVH/R-tree or renderer-native structures may be faster and simpler.
- OpenVDB integration must not force OpenUSD or OpenVDB into the compositor's critical event loop.

## Implementation and evaluation sequence

1. Specify and validate the transport-neutral spatial query/result and derived-index snapshot contracts in `packages/contracts/src/spatial.ts`.
2. Benchmark discrete object bounds, point/landmark lookup, range queries, ray broad phase and sparse volume sampling using representative ORRERY scenes. Compare BVH/R-tree, OpenVDB point grids and appropriate simpler baselines.
3. Prototype OpenUSD-to-derived-index extraction with stable ORRERY IDs, explicit coordinate transforms and scene-revision invalidation.
4. Prototype OpenVDB volume asset authoring/loading and verify OpenUSD schema/plugin interoperability on supported builds.
5. Build a small wgpu volume-rendering prototype for precomputed smoke/fog/cloud assets; compare CPU, GPU texture and NanoVDB sampling paths.
6. Measure startup, update, query, upload, frame-time, memory and streaming costs on software and representative physical GPU targets.
7. Promote OpenVDB to a production dependency only after correctness, deployment, licensing, ABI, performance and hardware gates pass.

## Non-goals

- Replacing OpenUSD or duplicating its scene graph.
- Making OpenVDB the universal index for all scene entities.
- Treating voxel membership or spatial proximity as semantic ownership or Workspace membership.
- Requiring real-time fluid/weather simulation for the first volumetric release.
- Introducing a second renderer or synchronous query dependency into Smithay's frame/input paths.

## References

- [OpenVDB](https://github.com/AcademySoftwareFoundation/openvdb)
- [OpenVDB documentation](https://www.openvdb.org/documentation/doxygen/)
- [NanoVDB documentation](https://www.openvdb.org/documentation/doxygen/NanoVDB_8h.html)
- [OpenUSD volume schemas](https://openusd.org/release/api/usd_vol_page_front.html)
- [ADR-0017: OpenUSD as the Canonical Scene Graph](ADR-0017-openusd-canonical-scene-graph.md)
- [ADR-0018: Rust OpenUSD and wgpu Rendering Architecture](ADR-0018-rust-openusd-wgpu-rendering.md)

## Initial NanoVDB evaluation evidence

An isolated OpenVDB 10.0.1 / NanoVDB 10.0.1 host evaluation converts one sparse FloatGrid and validates 65,536 deterministic world-space trilinear samples and active flags. CI [48075986502](https://github.com/zharia/orrery-window-manager/actions/runs/48075986502) measured 2.775 ms conversion, 2,829,016 bytes for the OpenVDB tree and 2,829,600 bytes for the NanoVDB buffer. Median host sampling was 76.924 ns/sample for OpenVDB and 61.377 ns/sample for NanoVDB (1.253× speedup), with exact active-count and checksum parity. This supports further evaluation of NanoVDB as a read-heavy derived representation, not a production decision.

NanoVDB's topology is static; the derived grid should be rebuilt when source topology changes. The pointerless PNanoVDB surface has C99/GLSL/HLSL-oriented access, but ORRERY's chosen wgpu path uses WGSL. A WGSL traversal port and parity tests against the CPU reference are therefore explicit work, not an assumed capability. The CPU benchmark does not include GPU upload or shader execution. Production adoption remains gated by licensing review and target-GPU measurements.
## Pointerless traversal and WGSL boundary

The OpenVDB 10.0.1 evaluation now exercises PNanoVDB's C-mode pointerless traversal with 32-bit offsets and buffer bounds checks. It performs map inversion, sparse root/tree lookup, active-mask queries and eight-corner trilinear interpolation over the contiguous NanoVDB buffer. The 65,536-sample result matches the OpenVDB and NanoVDB C++ references within 1e-4 value tolerance and exact active-flag parity. CI [48076840784](https://github.com/zharia/orrery-window-manager/actions/runs/48076840784) measured 43.175 ns/sample for pointerless C, compared with 41.131 ns/sample for NanoVDB C++ and 48.117 ns/sample for OpenVDB.

This is the reference implementation for a future WGSL port, not the GPU implementation itself. The official NanoVDB documentation describes static topology, contiguous pointerless storage, and C99/GLSL/HLSL access; WGSL is not listed as a supported language. A minimal WGSL subset must therefore be implemented and validated against the C reference. The evaluated 10.0.1 NanoVDB headers declare MPL-2.0, so production integration and any derived shader port require licensing review.
## Initial density brick-atlas comparison

A CPU-only density-brick prototype partitions the active voxel bounding box into 4³, 8³ or 16³ bricks. It stores a dense brick-index grid and contiguous float values, allocating only bricks that contain active density voxels. On the 65,536-position synthetic sphere workload, 4³ bricks used 307,284 bytes, built in 2.224 ms and sampled at 40.385 ns/sample; 8³ used 378,204 bytes and 40.577 ns/sample; 16³ used 491,776 bytes and 41.111 ns/sample. OpenVDB evaluation [48077607396](https://github.com/zharia/orrery-window-manager/actions/runs/48077607396) verified every interpolated value against OpenVDB.

This is a promising upload-friendly representation for compact density fields, but its dense brick map spans the active bounding box and may waste memory for distant disconnected regions. It also assumes zero-background density voxels and does not yet preserve all OpenVDB tile semantics. It is not a texture or GPU implementation. The next gate is a WGSL storage-buffer sampling prototype with CPU/GPU parity, followed by sparse-cluster stress tests and device-memory measurements.
## WGSL brick-atlas kernel

A compute-stage WGSL kernel now reads the CPU brick-atlas representation from storage buffers: dense brick map, contiguous float values and world-space positions. A uniform block supplies active-bounds origin/extent, brick dimensions and size, sample count and world-to-index transform. The kernel performs bounds-checked brick lookup and trilinear interpolation. Naga CLI 27.0.0 parsing and semantic validation passed in CI [48078326044](https://github.com/zharia/orrery-window-manager/actions/runs/48078326044).

This is not a wgpu runtime proof. Device creation, buffer upload, dispatch, readback, CPU/GPU parity, camera-depth compositing and target-GPU performance remain open.
## WGSL compute execution evidence

The density brick-atlas shader is now executed, rather than merely parsed, by a standalone wgpu 31 GLES harness. It binds the sparse brick-index map and contiguous scalar values as storage buffers, transforms world-space positions into index space, traverses the 4³ brick map, and performs trilinear interpolation. The harness compares all 65,536 GPU outputs with a CPU implementation.

Rust OpenUSD evaluation [48081599023](https://github.com/zharia/orrery-window-manager/actions/runs/48081599023) passed on Mesa llvmpipe (software CPU adapter): 1,166 bricks, 8,788-byte map, 298,496-byte values, maximum and mean absolute error 0.0, checksum 6146.245449244976. Dispatch/readback/synchronization took 239.193 ms. This is software execution and is not a performance estimate for physical GPUs.

This establishes a portable compute correctness baseline for the shader and storage-buffer layout. It does not establish physical GPU performance, GPU upload/streaming costs, a volume rendering pass, compositor integration, or OpenVDB/NanoVDB replacement. The next gate is a WGSL raymarch/compositing pass with opaque-depth clipping and deterministic image readback, then physical-GPU measurements.
## Depth-aware raymarch proof of execution

The brick-atlas shader now exposes a depth-aware `raymarch_main` compute entry point. It performs orthographic volume integration using Beer–Lambert transmittance, a per-pixel opaque-depth cutoff and a hard 96-step bound. Four depth scenarios exercise near clipping, partial-volume clipping, full-volume traversal and a varying depth surface. GPU alpha and integrated sample counts are compared with the CPU reference; aggregate alpha is also compared with the existing OpenVDB C++ fixture.

Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on llvmpipe: 36,864 rays, 63 occupied 4³ bricks, maximum GPU/CPU alpha error 1.4305115e-6, mean error 1.2183510e-7 and zero sample-count delta. The GPU alpha aggregates were `[0.0, 3403.0997376441956, 4036.6619198322296, 2868.8842787742615]`; CPU aggregates were `[0.0, 3403.101293683052, 4036.6632439494133, 2868.8854135870934]`. Dispatch/readback/synchronization took 195.136 ms on the software adapter.

This is a bounded correctness fixture, not a finished volume renderer. It uses orthographic rays, scalar density and alpha/transmittance output. It does not yet bind a real scene depth texture, produce lit RGBA output, support perspective cameras, stream volume bricks, or integrate with the ORRERY compositor. Physical GPU performance remains unmeasured.

## Depth-aware WGSL raymarch evaluation

The standalone wgpu 31 GLES harness now dispatches a raymarch entry point over the 4³ density brick atlas. Each ray samples density with trilinear interpolation, accumulates Beer–Lambert transmittance and terminates at its supplied opaque-depth limit. The test compares the GPU's per-ray alpha and integrated sample count with a CPU implementation across four depth scenarios.

Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe: 36,864 rays (96×96 × four scenarios), 63 occupied bricks, maximum alpha error 1.4305e-6, mean error 1.2184e-7, and zero sample-count delta. Full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) passed. The 195.136 ms dispatch/readback/synchronization measurement is software-renderer diagnostic only.

This proves a compute-stage depth-aware volume transmittance pass, not a displayable rendered image. Premultiplied color/light accumulation, live compositor depth input, frame lifecycle integration, streaming/residency and physical-GPU performance remain open. The next gate is deterministic RGBA output and a compositor-side integration prototype.
