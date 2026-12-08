# Spatial Index and Volumetric Fields

**Status:** Architecture direction accepted; implementation and native dependency gated by M007 evaluation  
**Decision:** [ADR-0020 — Spatial Indexing and Volumetric Fields](../decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md)

## Purpose

ORRERY's spatial world must support both discrete scene objects and continuous or sampled spatial phenomena. Examples include Workspace regions, Window presentation planes, native 3D objects, anchors, landmarks, occupancy, proximity fields, clouds, smoke, fog, dust and mist.

This architecture deliberately separates canonical scene description, derived spatial acceleration and visual rendering.

## Responsibility boundaries

| Concern | Authority / candidate | Responsibility |
|---|---|---|
| Entity identity and domain relationships | Node runtime | Stable IDs, lifecycle, assignment and authorisation |
| Composed spatial scene | OpenUSD | Hierarchy, transforms, geometry descriptions, authored bounds, asset references and composition |
| Discrete object broad phase | BVH / R-tree candidate | Bounds, frustum, ray and region candidate selection |
| Point and landmark indexing | OpenVDB PointIndexGrid / PointDataGrid candidate | Sparse point partitioning, range and nearest-point queries |
| Sparse volumetric fields | OpenVDB candidate | Density, occupancy, level sets and scalar/vector grids |
| GPU-oriented sparse field representation | NanoVDB candidate | Device-side sampling and volume-rendering support |
| Scene presentation and rendering | Presentation Engine / Rust + wgpu direction | Sampling, volume integration, compositing, LOD and final rendering |
| Native Wayland presentation | Smithay | Surface lifecycle, buffers, outputs, frame scheduling and input |

OpenUSD remains canonical. OpenVDB and conventional spatial indexes are derived representations. Neither may create entity identity or semantic relationships.

## Transport-neutral query contract

`packages/contracts/src/spatial.ts` defines the public contract used by runtime services and future Hyrx messages:

- A complete snapshot descriptor identifies the scene ID, scene revision, monotonically scoped index generation, canonical world frame, metre units and indexed entity/point/volume counts.
- Query requests carry both the expected scene revision and expected index generation. A request is therefore tied to the exact derived snapshot it expects.
- Supported query shapes are AABB range, unit-direction ray, six-plane frustum and nearest-points-within-radius.
- Results contain stable ORRERY entity IDs and optional distances in metres. Stale/unavailable/error responses cannot carry matches.
- Result counts are bounded; no USD prim path, OpenVDB object, native pointer or implementation-specific grid coordinate is exposed.

Runtime validation rejects malformed bounds, non-unit rays/planes, unsafe revisions/generations, unbounded result limits, duplicate IDs and stale responses carrying matches. These are payload contracts only: no Hyrx transport binding or query service has yet been wired.

## Derived index model

A derived index snapshot must carry at least:

- sceneId and sceneRevision identifying the exact composed source;
- indexGeneration identifying the atomically published derived snapshot;
- canonical coordinate-frame identifier and units;
- validated stage-to-world and index-to-world transforms;
- stable ORRERY entity IDs for discrete indexed points/bounds;
- grid metadata, value type, voxel transform and asset provenance for volumetric fields;
- explicit completeness/status so partial or stale data cannot masquerade as current.

The index builder consumes immutable composed scene snapshots or bounded scene deltas. It does not query OpenUSD synchronously from the compositor. Updates build off the critical path and publish a complete generation atomically. A result from an older scene revision or index generation is rejected or re-resolved.

USD prim paths may be retained as ephemeral diagnostics or service-local lookup addresses, but never as durable entity identity. Voxel coordinates and OpenVDB tree/node addresses are likewise implementation details.

## Initial CPU reference contract

The compositor's `spatial` module now contains a technology-neutral discrete-bounds baseline:

- `SpatialAabb` validates finite, ordered bounds in ORRERY world metres and supports inclusive intersection and containment.
- `SpatialBoundsRecord` associates bounds with an opaque stable ORRERY entity ID.
- `SpatialIndexSnapshot` is immutable and carries a source `scene_revision` plus `index_generation`.
- `SpatialPointSnapshot` provides the corresponding stable-ID point/landmark baseline and bounded nearest-​N-within-radius query, also revision-checked.
- Construction validates non-empty bounded IDs and rejects duplicates; records are sorted by stable ID for deterministic lookup/results.
- AABB-range, ray and six-plane frustum broad-phase queries require the caller's expected scene revision. A mismatch returns no result rather than silently serving stale spatial data.
- Ray queries use a bounded slab intersection and order hits by entry distance, then stable ID. Frustum queries use the positive-vertex AABB/plane test.

This is deliberately a **linear-scan reference implementation**, not a production acceleration structure. It supplies a correctness oracle and establishes the revision/identity/query contract before BVH, R-tree or OpenVDB candidates are introduced. Its immutable ownership makes it suitable for off-thread construction and atomic publication by a future index service; publication/concurrency orchestration is not yet implemented. A dependency-free benchmark harness now measures AABB, ray, frustum and nearest-point query costs at 100, 1,000 and 10,000 records. The API still lacks a composed-scene extractor, off-thread/atomic snapshot publisher and OpenVDB bindings.

## Query classes

### Discrete object queries

Use a BVH or R-tree candidate for object AABBs, frustum culling, ray broad phase and region intersection. The exact choice is benchmark-driven. OpenUSD bounds remain source geometry metadata; the acceleration structure is a rebuildable cache.

### Point and landmark queries

Evaluate OpenVDB point grids for spatial anchors, navigation landmarks and other point-like objects. Compare against a conventional k-d tree, R-tree or renderer-native point index. Do not introduce OpenVDB solely for this workload if simpler structures win.

### Volumetric field queries

Use sparse grids for genuinely volumetric data: density, occupancy, signed-distance/level-set and vector fields. The grid transform explicitly maps index coordinates into ORRERY world metres. Grid resolution is an asset/simulation property, not a hidden global scale.

## Volumetric scene content

Clouds, smoke, fog, dust, mist and similar effects are scene content, not compositor primitives.

A volume description in OpenUSD should identify:
- stable presentation/asset identity and owning scene prim;
- world transform and conservative bounds;
- volume asset URI/reference and content/version metadata;
- grid name(s), value interpretation and index-to-world calibration;
- material parameters such as extinction, scattering, emission, anisotropy and colour where supported;
- temporal sample/cache metadata when animated;
- memory, voxel-count, resolution and streaming budgets.

OpenVDB stores the sparse sampled volume data. OpenUSD composes its scene placement and asset reference. The Presentation Engine samples and renders it. This is a three-part contract, not an assertion that OpenVDB itself is a renderer.

The first target is playback of bounded precomputed assets. Procedural generation and real-time simulation may follow. Physically based participating-media transport is an implementation choice to evaluate; the architecture must at least support depth-aware translucent compositing and predictable interaction with opaque scene geometry.

## OpenUSD interoperability

Evaluate the supported OpenUSD volume schema and the relevant OpenVDB asset/plugin integration on the exact OpenUSD builds selected by ADR-0018. Verify authoring, composition, asset resolution, grid discovery, transform interpretation, save/reopen and clean-machine deployment.

Do not assume that a schema declaration alone supplies a working plugin, reader, renderer or GPU path. If native interoperability is unavailable or unsuitable, define a versioned service-local adapter that maps a USD volume description to OpenVDB assets. Keep implementation types out of public TypeScript/Hyrx contracts.

## Renderer-facing volume pass contract

`packages/contracts/src/volume-render-pass.ts` defines a backend-neutral, versioned frame descriptor for a volume pass. It binds the pass to a scene revision and output, declares the viewport and world-to-clip transform, identifies camera position in world metres, and fixes the opaque-depth interpretation to linear camera-space metres with volume-before-opaque ordering. Integration is bounded by a positive step size, non-negative extinction, a maximum of 4,096 steps and a transmittance termination threshold. Linear-light RGB is carried as material input; HDR values above 1 are allowed.

The descriptor contains no GPU handles, textures or native OpenVDB objects. The renderer adapter owns actual depth attachment binding and resource lifetime. A renderer must reject a descriptor whose scene revision or output no longer matches its prepared frame; validation alone does not schedule or execute a pass. The current wgpu brick-atlas spike remains an isolated evaluation harness and is not yet connected to the compositor's frame lifecycle.

The native compositor module also exposes `volume_march_budget`, a per-ray work planner. The renderer supplies the ray segment length after clipping it against the nearest opaque depth; the planner rejects non-finite, negative or beyond-far segments, returns zero samples for an empty segment, and otherwise computes a sample count bounded by the descriptor's maximum. The returned sample spacing divides the full clipped segment evenly. When the nominal spacing would exceed the sample ceiling, spacing increases to cover the segment rather than terminating early and leaving an unintegrated tail. This is an algorithmic admission helper only: the renderer still owns ray reconstruction, depth decoding, midpoint sampling, transmittance accumulation and early termination.

## Rendering and runtime constraints

- Rust/wgpu remains the selected strategic rendering direction; Smithay remains native presentation authority.
- NanoVDB is an evaluation candidate, not an unconditional dependency.
- Volume loading, decompression, grid construction, simulation and spatial-index rebuilds are asynchronous, bounded and cancellable.
- No expensive query, USD traversal, asset I/O, grid update or volume integration blocks input dispatch or DRM/frame scheduling.
- Use demand-driven rendering, frustum/region culling, level-of-detail, bounded working sets, streaming and eviction.
- Volume failure degrades the affected effect, not the desktop. The 2D fallback remains usable.
- Asset resolver policy, provenance, path restrictions, voxel/byte ceilings and memory limits apply to external and user-authored assets.

## Evaluation workloads and gates

M007 must benchmark at least:

1. Discrete object AABB/frustum/ray broad-phase queries at increasing scene sizes.
2. Point range and nearest-neighbour queries for anchors and landmarks.
3. Sparse occupancy/density and level-set sampling at multiple resolutions and sparsity ratios.
4. Scene update/invalidation cost after transform, reparent and deletion.
5. Precomputed smoke/fog/cloud playback during camera motion.
6. CPU memory, GPU memory, upload bandwidth, p50/p95/p99 query/frame times and worst-case bounded latency.
7. Startup, packaging, ABI and clean-checkout build on supported Linux targets.

Compare OpenVDB against a BVH/R-tree and simpler point/grid baselines. Promote dependencies only where they win on a demonstrated ORRERY workload. Hardware results must be distinguished from headless CI.

## Explicit exclusions

- OpenVDB as canonical scene graph or identity registry.
- OpenVDB as mandatory index for every window or prim.
- Real-time fluid simulation as a prerequisite for first usable ORRERY.
- Synchronous spatial queries in compositor input/frame paths.
- Unbounded volume assets or implicit global voxel resolution.

## Composed-scene extraction boundary

The current scene snapshot contract is not yet sufficient to populate a correct spatial index. It carries parent-local transforms and visibility for Workspace and Window presentation nodes, but it does not carry conservative geometry bounds or Window surface dimensions. The isolated Python stage adapter currently emits an empty `frameMappings` array, and its Window prims are transform-bearing Xforms rather than boundable geometry. Therefore, an extractor that simply indexes node origins or invents a fixed Window size would be incorrect.

The extraction implementation must resolve these distinct geometry sources:

1. **Authored USD geometry:** use composed world-space bounds from OpenUSD's boundable geometry/bounds machinery (for example, `UsdGeomBBoxCache`) at an explicitly selected time code and purpose set. Respect authored extent hints only under a documented validity policy. Convert the resulting range to the canonical ORRERY metre frame.
2. **Wayland Window surfaces:** obtain the current logical surface dimensions from the compositor's live surface state and combine them with the owner-specific `SceneFrameMapping` calibration. A surface plane's conservative world AABB is derived from its four calibrated corners. Do not infer physical size from global DPI, output scale or an arbitrary default.
3. **Workspace regions:** until a Workspace region/bounds contract exists, index the Workspace frame as a point or transform anchor only; do not fabricate a work-area AABB from its camera clipping range.
4. **Non-geometric semantic nodes:** keep them out of the bounds index unless they explicitly declare point/anchor semantics.

The scene adapter must publish the scene revision, composed world transforms and relevant geometry/calibration inputs as one coherent snapshot. Surface dimensions are runtime observations and must be revisioned or otherwise versioned with the surface-binding lifecycle so that a resize cannot be paired with stale calibration. A missing or invalid bound is an explicit omission/status, never a guessed extent.

The first extractor should be a correctness-focused evaluation adapter, not a frame-loop feature. It must test parent/child transform composition, rotated and non-uniformly transformed geometry, negative scale policy, nested Workspace transforms, surface resize, per-output calibration, invisible prims, authored extent hints, and stale scene/surface revisions. It should produce immutable records off the compositor hot path. Only after parity is demonstrated should a background builder publish a complete index generation atomically.

**Gate:** do not wire the spatial index into hit testing, culling or renderer scheduling until the extractor can prove stable identity, canonical world-space bounds and coherent revision pairing for both native USD geometry and Wayland surfaces.

## Geometry extraction adapters (evaluation increment)

The OpenUSD Python spike now exposes `extract_spatial_bounds()`, a separate evaluation-only operation returning stable-ID bounds in world metres, source scene revision, selected time code and explicit omissions. It uses a composed `UsdGeom.BBoxCache`, world bounds, inherited visibility and stage metres-per-unit. Prim metadata must provide `orrery.entityId`; duplicate IDs fail closed. Unidentified prims are not silently assigned identity. Workspace/Window presentation Xforms are not treated as geometry. CI run 85 passed the added world-transform, rotation, visibility, duplicate-identity and time-code tests.

The live Smithay adapter now snapshots each mapped root surface's **committed logical surface size** through `RendererSurfaceState::surface_size()` and pairs it with a monotonically advancing root-surface commit revision. This honours buffer scale/transform and viewporter destination size; it does not derive dimensions from output DPI. The TypeScript `SpatialSurfaceGeometrySnapshot` contract requires positive logical dimensions, a committed state and both scene and surface revisions. A calibration must separately be selected by exact `surfaceBindingId` owner; missing calibration means no world-space plane.

The Rust `SurfacePlane::bounds()` method now computes a conservative AABB from all four calibrated corners, including rotated planes. The `SpatialSnapshotPublisher` publishes a fully constructed immutable snapshot through an `Arc` behind a short `RwLock` critical section. Readers retain a stable prior generation while a newer generation is published; generation must strictly increase and scene revision may not regress.

**Geometry caveat:** the live adapter now aggregates the committed root and subsurface tree using each Smithay `SurfaceView` destination extent and logical offset, including negative child offsets. The root's own logical size is also retained separately. The tree extent is a conservative 2D logical rectangle; it still requires exact owner-matched frame calibration before conversion to world metres. Surface-tree aggregation has a pure rectangle-union test, while full protocol-level nested subsurface/viewport integration remains a hardware/client smoke-test gap.

## BVH acceleration candidate

The compositor now contains an immutable median-split `SpatialBvhSnapshot` for discrete AABB records. It builds over the longest node axis, uses bounded leaves, and supports AABB range, ray and frustum queries. The linear `SpatialIndexSnapshot` remains the correctness oracle. Deterministic tests compare candidate results and ordering against the linear implementation; the diagnostic benchmark records both build costs and query times at 100, 1,000 and 10,000 records, asserting equal hit counts.

The generic `SpatialSnapshotPublisher<T>` accepts either the linear snapshot or BVH candidate through a metadata trait. It rejects non-increasing generations and regressed scene revisions, and atomically swaps a complete `Arc` after the build has finished. A reader that already holds an older `Arc` continues querying that complete generation. This is a publication primitive; the background builder, scene-delta invalidation coordinator and production query service are not yet wired.

The next comparison must include an R-tree and workload-matched OpenVDB point/volume candidates, with build/update cost, memory and selectivity reported alongside query latency. The BVH is not yet selected as the production structure, and OpenVDB is not integrated.

The surface-tree snapshot is version-paired with the root commit revision. A child commit does not currently advance the root revision; therefore the compositor must treat any child commit as invalidating the aggregate tree revision before using it for a published spatial generation. The next integration step is to propagate descendant commit invalidation to the owning root (or compute a tree commit fingerprint) so a child resize/move cannot be paired with a stale root revision. Until then, the aggregate is an extraction input only and is not safe for production index publication.

## OpenVDB and volume interoperability evaluation

The isolated OpenVDB 10.0.1 evaluation workflow now builds against Ubuntu's `libopenvdb-dev` package and verifies:

- `PointIndexGrid` build/query parity with a linear radial reference (strict open-radius semantics).
- Sparse density and level-set grid persistence/reload.
- A CPU volume sampling/raymarch smoke prototype with Beer–Lambert attenuation and a synthetic opaque-depth clip plane.

The first 10k-point run took 2.10 ms to build the index; query time was 8.63 µs for the linear reference and 9.35 µs for OpenVDB. This workload does not justify OpenVDB as the 10k discrete-point query structure. A 100k run has been added to the workflow to identify the scale crossover. This is a point-index workload, not an AABB benchmark; the compositor BVH remains the current discrete AABB candidate. No production selection is made from these isolated numbers.

The USD schema test successfully authors and reopens `UsdVol.Volume` with an `UsdVol.OpenVDBAsset` field relationship, stable ORRERY entity ID, field name/type, asset path and extent. The TypeScript `VolumeAssetDescriptor` adds a revisioned, content-addressed resolver URI, SHA-256, grid semantic/class/type, world-metre bounds, affine index-to-world transform and voxel size. Absolute filesystem paths and path traversal are rejected at contract validation.

**Not yet production:** a privileged asset resolver/loader with byte and active-voxel budgets, cancellation, grid whitelist, content-hash verification and async streaming; OpenVDB-to-wgpu upload/texture representation; renderer-integrated volume compositing, temporal smoke/cloud animation and physical-GPU validation. The CPU raymarch is a capability smoke, not ORRERY's renderer.

## 100k BVH comparison and query-specific decision

CI run 714 passed with the expanded 100k benchmark (50 iterations at 100k; 500 at smaller datasets). On the Ubuntu runner:

| 100k records | Linear | Median BVH |
|---|---:|---:|
| Build | 8.90 ms | 123.56 ms |
| AABB query | 148.82 µs | 357.38 µs |
| Ray query | 1.319 ms | 0.793 µs |
| Frustum query | 643.65 µs | 2.821 ms |

Hit counts matched. The current median-split BVH is therefore **not** a general AABB/frustum winner for this distribution: its build cost is about 13.9× the linear snapshot and its AABB/frustum traversal is slower. It is an excellent ray-query accelerator (about 1,660× faster than the linear ray scan in this benchmark). The 10k data showed the same direction: faster ray queries, slower AABB and frustum queries.

The implementation decision is query-specific: retain linear AABB/frustum as the baseline for now; consider the BVH for ray picking/visibility rays only after amortisation and target hardware measurement. Next candidate for box/frustum workloads is an R-tree or SAH/packed hierarchy, with build/update cost and selectivity measured. Do not route all spatial queries through the current BVH simply because it is asymptotically appealing.
The latest OpenVDB run (10) measured 1.27 ms build / 7.61 µs linear / 10.02 µs VDB at 10k, and 2.32 ms build / 171.42 µs linear / 10.24 µs VDB at 100k (exact hit parity). The 100k point query is ~16.7× faster, with build amortisation around 15 repeated queries; at 10k the VDB query is slower. Latest CPU raymarch was 15.14 ms for 96×96. See the spike README for complete output and limitations.

## Background generation and final query measurements

A bounded `SpatialBvhBuildWorker` now accepts immutable record batches via non-blocking `try_send`, builds the BVH on a named worker thread, and publishes only complete generations. Queue saturation returns `QueueFull` instead of blocking a compositor caller. Tests cover publication, retained immutable generations, stale-generation rejection and zero-capacity rejection. It is not yet fed by a live OpenUSD/Wayland scene-delta service.

The final verified CI run 721 passed: Rust fmt, Clippy (`-D warnings`), 61 Rust tests, the extended 100k benchmark, compositor build and live Wayland smoke; TypeScript build/typecheck/tests passed.

Run 721's 100k BVH figures (runner-specific):

| Query | Linear | BVH |
|---|---:|---:|
| Build | 6.71 ms | 76.21 ms |
| AABB | 250.24 µs | 182.30 µs |
| Ray | 939.59 µs | 0.548 µs |
| Frustum | 500.37 µs | 1.829 ms |

At 100k, the BVH's AABB query was 1.37× faster in this run, but the extra ~69.5 ms build cost requires roughly 1,020 repeated AABB queries to amortise against that saving; other runs showed worse AABB traversal. Ray queries remain the clear winner, with the build cost amortising after roughly 74 queries for the measured ray workload. Frustum traversal remains slower. Retain linear fallback and treat BVH as a ray-focused candidate until repeatable workload and update-frequency measurements justify broader use.

OpenVDB run 12 passed with cloud, smoke, fog and level-set grids. It reported 2.18 ms build / 8.56 µs linear / 9.83 µs VDB at 10k, and 3.88 ms build / 107.65 µs linear / 10.06 µs VDB at 100k (109/109 and 112/112 hit parity). Three 96×96 CPU raymarch profiles passed with opaque depth clipping. These remain isolated evaluation assets and a CPU prototype, not production wgpu rendering.


## Revision-coherent scene feed

`packages/contracts/src/spatial-scene-feed.ts` defines the complete-snapshot boundary between the composed scene/presentation adapters and the derived spatial index. Each feed carries one scene identity and revision, a monotonic feed sequence, and a complete entity set. Entity records contain canonical metre-space bounds and visibility; Wayland-backed entities additionally carry the opaque surface binding, committed surface revision and calibration mapping ID.

The feed is a replacement snapshot, not a delta: absence means removal. Consumers must reject incomplete feeds, duplicate entity IDs, duplicate live surface bindings, invalid bounds and invalid surface revisions before scheduling a rebuild. The adapter must additionally join each surface tuple against the matching `SceneSnapshot.frameMappings` owner/mapping ID and `SpatialSurfaceGeometrySnapshot` scene/surface revisions. The structural validator cannot prove those cross-document joins in isolation; that is an explicit adapter responsibility.

The feed is not yet connected to the OpenUSD extractor, Smithay commit stream or background BVH worker. It establishes the typed and tested hand-off contract without pretending that the production data path exists.


The adapter publication gate is now explicit as `isSpatialSceneFeedConsistent`. It rejects a feed whose scene ID/revision differs from the composed `SceneSnapshot`; a surface whose binding is not represented by a Window node; a missing or wrongly owned surface-local calibration; and committed geometry whose scene revision, mapping ID or surface revision does not match the feed. This is still a pure contract-level join, not a live adapter: it establishes the invariant and test surface before wiring Node/OpenUSD/Smithay producers.


## Native spatial-build hand-off

The scene-feed contract now exposes `createSpatialSceneIndexBuildInput`. It is deliberately a pure conversion step: it first requires the cross-document consistency gate to pass, then emits a plain record set containing scene ID/revision, index generation and stable entity IDs with canonical metre-space AABBs. The feed sequence is reused as the index generation so the adapter does not invent a second ordering counter. Visible entities enter the active presentation broad phase; invisible entities remain authoritative in OpenUSD and are omitted from this visibility-scoped index.

The returned object, record array, records and coordinate tuples are frozen before crossing the native boundary. A failed join returns no input at all—never a partially populated index request. The Rust worker already accepts a bounded request containing scene revision, generation and owned records, and publishes only a fully built BVH snapshot. The remaining integration work is the actual Node/Rust transport/ownership boundary and the lifecycle policy that keeps feed-sequence and publisher-generation scopes aligned across service restarts.


## Versioned native spatial-build envelope

The Node contract now serializes a complete spatial.index.build JSON envelope
(protocol version 1) containing sceneId, sceneRevision, indexGeneration
and the complete visible-entity AABB record set. The envelope validator enforces
the same stable-ID and finite ordered-bound rules as the source feed, rejects
duplicate IDs, requires positive safe-integer generations, and caps one request
at 1,000,000 records. Property order is deterministic for reproducible payloads.

This is a wire-contract increment, not a live bridge. No Rust JSON decoder,
Unix-socket endpoint, Hyrx transport, acknowledgement path or end-to-end
publication/query service is connected yet. Rust's current publisher tracks
scene revision and index generation but not scene identity; a native integration
must add scene identity to snapshot metadata and reject cross-scene publication
before accepting requests. Feed sequence monotonicity is scoped to a scene
service lifetime, so transport/session restart semantics must also be explicit
before a long-lived publisher is reused. Do not treat the current builder as
safe for cross-scene multiplexing.


## Scene-scoped native BVH publication

The Rust BVH snapshot now supports an optional stable scene identity. The scene-scoped constructor validates a non-empty, trimmed ID of at most 256 bytes. The bounded builder accepts scene-scoped submissions and carries that identity through its worker-owned build request into the immutable snapshot. The publisher rejects a candidate whose scene identity differs from the currently published generation, even if its revision or generation would otherwise pass the numeric ordering checks. This prevents a lower-revision scene from replacing a different scene merely because the publisher is shared.

Legacy unscoped constructors remain available for existing isolated tests and single-scene callers. A publisher cannot mix scoped and unscoped generations: an absent ID and a present scene ID are distinct identities. Production integration must use the scoped API exclusively. Feed sequence still resets with the scene service lifetime; the eventual transport session must either create a fresh publisher per session or add a session epoch to the protocol. This increment does not yet implement JSON decoding or transport.


Scene-scoped BVH snapshots also expose scene-aware AABB, frustum and ray query entry points. These require both the expected scene ID and revision to match; revision equality alone is not sufficient because independent scenes may share the same numeric revision. Legacy revision-only query methods remain for compatibility and must not be used by a multi-scene production query service.


## Native spatial build admission and Hyrx boundary

Rust now defines a typed `SpatialSceneIndexBuildRequest` admission model matching the versioned Node envelope's semantic fields: scene identity, scene revision, index generation and AABB records. Construction validates scene/entity IDs, positive generation, the one-million-record ceiling, finite ordered AABB bounds and duplicate entity IDs before a request can reach the bounded BVH worker. `SpatialBvhBuildWorker::submit_request` consumes the validated request and uses non-blocking bounded admission; the returned receiver reports the eventual build/publication result. Tests cover wire-record conversion, malformed bounds, duplicate identity, invalid generation and worker publication.

This remains a typed native admission API, **not a JSON decoder or live ORRERY spatial-index Hyrx endpoint**. ADR-0001 and `COMPOSITOR_RUNTIME_IPC.md` designate HyrxCore/HyrxMQ as ORRERY's owned messaging substrate; do not add another ORRERY-specific UDS/RPC protocol. HyrxCore's embedded API is Mojo-oriented, while HyrxMQ exposes the AMQP 0-9-1 interoperability adapter. Node/amqplib and Rust/Lapin have passed broker-level interoperability tests, but the ORRERY spatial-index application envelope has not yet completed its end-to-end Node-to-Rust request/admission/result path. Keep this admission API transport-neutral until that application-level integration is implemented.


### Native identifier parity

The Rust native admission boundary now enforces the same stable-ID alphabet as the TypeScript envelope: ASCII alphanumeric first character, followed only by ASCII alphanumeric characters or `.`, `_`, `:`, `-`, with a 256-byte maximum. Scene-scoped BVH construction and the underlying bounds snapshot apply the same rule, preventing a payload accepted by one language boundary but rejected or interpreted differently by another. Invalid scene/entity identifier regression cases are included in the native request tests.

 
## HyrxMQ cross-language transport feasibility (2026-12-08)

A fresh source audit changes the previous assessment: a practical HyrxMQ cross-language route exists at the protocol boundary, although ORRERY has not yet integrated it.

- Hyrx Core's embedded API remains Mojo. That does not imply every consumer must bind directly to the Mojo API: HyrxMQ exposes the AMQP 0-9-1 interoperability adapter.
- HyrxMQ v0.0.4's sign-off records a passing multi-client interoperability gate for independent Python, Node.js (amqplib), Java and Go clients. Its Node interop harness exercises connection, exchange/queue declaration, binding, publish, consume, delivery, acknowledgement and publisher confirms. The current HyrxMQ README reports this as passing; the older initial-failure observations in the interop report are explicitly superseded by its later corrected run and the v0.0.4 sign-off.
- ORRERY's Node runtime can therefore use the already-demonstrated amqplib client against HyrxMQ. A Rust AMQP 0-9-1 client is the remaining language-side feasibility gate. The project has deliberately upgraded its Rust toolchain and declared MSRV to 1.89.0 to use Lapin 4.13.0 rather than remain on the older 3.x line. Lapin 4.13.0 requires Rust 1.89 and includes relevant transport hardening: bounded frame negotiation and oversized-frame rejection, ordered publisher-confirm tags and correct concurrent confirm waiting, safer reconnect negotiation, and fixes for cancellation/connection shutdown hangs. Lapin 4.12.x would have fit Rust 1.88, but 4.13.0's fixes justify the additional minor toolchain step. This is a dependency selection decision, not a proven HyrxMQ integration; no Rust/HyrxMQ end-to-end result is claimed.
- HyrxMQ's documented current gaps matter to topology: it is single-instance (no clustering), and it does not support multiple consumers on one connection. A consumer role must therefore own a dedicated connection. Do not design ORRERY around clustered broker semantics or multiple consumers multiplexed over one connection.

### Proposed spatial build service contract — design, not implementation

Use HyrxMQ's AMQP 0-9-1 adapter as the cross-language boundary. The basic Node/amqplib and Rust/Lapin broker interoperability gate has passed; the remaining work is the ORRERY-specific request/reply contract. This is HyrxCore/HyrxMQ, not Hyrx++ and not a second ORRERY-specific socket/RPC protocol.

- Node publishes the existing spatial.index.build v1 JSON envelope to a versioned spatial service exchange/routing key. The JSON body remains the domain contract; AMQP message properties carry transport metadata (type, contentType, messageId, correlationId, replyTo). Do not duplicate AMQP correlation metadata in the JSON body.
- A Rust service consumes on a dedicated connection and dedicated Tokio runtime/thread, never on the Smithay/calloop dispatch thread. It decodes and validates the complete envelope, then submits the owned typed request through the existing bounded BVH worker.
- The AMQP delivery acknowledgement means only that the message has been safely admitted or definitively rejected. It does not mean the BVH has finished building or been published. The service emits a separate correlated application outcome after asynchronous build/publication; distinguish accepted, published, stale, rejected and failed outcomes.
- The reply queue is session-scoped and ephemeral. The producer uses publisher confirms. The consumer uses bounded prefetch aligned with native worker capacity. Queue length and payload-size limits must be explicit; queue saturation must be visible to the producer rather than hidden behind unbounded buffering.
- Treat each request as a complete replacement snapshot. Include a producer/session epoch in the domain envelope before persistent service use, so a restarted producer cannot accidentally reuse an old generation namespace. The idempotency key is (sceneId, producerEpoch, indexGeneration); an identical retry is harmless, while the same key with a different canonical payload is a conflict. Stale generations must not replace newer published state.
- On broker or service restart, do not replay stale transient scene snapshots as authoritative state. Reconnect by re-establishing the session and publishing a fresh complete snapshot from the canonical scene feed. The compositor must continue operating on its last valid immutable generation while disconnected.

### Next feasibility gate

1. **Complete:** an isolated Lapin 4.13.0 spike now exists outside the compositor workspace. Both Tokio and smol profiles compile under Rust 1.89.0 in [CI run 758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914).
2. Run both profiles against the actual HyrxMQ broker with the same queue/publish/consume/ack lifecycle intended for the Node `amqplib` peer.
3. Verify AMQP properties needed for request/reply (correlationId, replyTo, messageId, type, contentType), publisher confirms, QoS/prefetch, reconnect and consumer cancellation. Do not infer these from basic publish/consume success.
4. Add a Node `amqplib` peer test and exchange the same versioned spatial-index request and correlated response across Node and Rust.
5. Measure payload throughput and latency at realistic scene sizes; test queue saturation and broker restart.
6. Only then add a production Rust client adapter. Keep the compositor event loop isolated from broker I/O and keep the existing typed admission API as the sole native validation path.

Until that gate passes, AMQP is a viable candidate boundary, not an integrated transport. The JSON decoder, producer epoch, service topology, Rust client, application-level outcomes and end-to-end publication/query path remain outstanding.


### Rust toolchain decision for Lapin

The Rust workspace toolchain and declared minimum supported Rust version are now 1.89.0. CI installs the same exact toolchain. This is intentional: Lapin 4.13.0 declares Rust 1.89 and is preferred over the 3.x compatibility fallback. Lapin 4.13.0's release notes include fixes directly relevant to an asynchronous messaging boundary: frame buffers grow only to the negotiated limit (with oversized frames rejected), publisher-confirm tags follow send order, concurrent waiters observe all pending confirms, reconnect renegotiates limits, and cancellation/connection shutdown paths avoid several hangs. Lapin 4.12.x would permit Rust 1.88, but 4.13.0 is the selected candidate because these corrections strengthen delivery and recovery semantics. The dependency is not yet added to the compositor, Cargo.lock is unchanged, and no HyrxMQ connection has yet been tested. The toolchain upgrade must pass the complete existing CI suite before the transport spike proceeds.

The repository's toolchain guard now enforces parity across all four declarations: the exact version in `rust/rust-toolchain.toml`, the workspace `rust-version` MSRV, the compositor's inherited workspace MSRV, and the exact Rust toolchain installed by CI. This prevents a future Lapin upgrade or CI-only toolchain edit from silently leaving local development and Cargo's declared compatibility contract inconsistent.

### Lapin runtime isolation constraint

Lapin 4.13.0 is asynchronous and its default feature selects Tokio; the crate also offers mutually exclusive `smol` and `async-global-executor` runtime integrations. The current compositor dependency graph has no Tokio, smol or async-global-executor runtime. Do not allow Lapin to introduce an implicit runtime into Smithay/calloop's event loop. The interoperability spike must compare the smallest viable runtime arrangement (initially Tokio on a dedicated broker-I/O thread versus Lapin's `smol` integration on a dedicated thread), measure idle and loaded overhead, and prove orderly shutdown/cancellation. The selected runtime must remain outside frame scheduling and input dispatch. No runtime feature choice is approved until that spike is compiled and exercised against HyrxMQ.

### Isolated Lapin compatibility spike — implementation started

The repository now contains `spikes/lapin-interop`, deliberately outside the compositor Cargo workspace. It pins Lapin 4.13.0 and async-rs 0.8.14, and exposes two mutually exclusive compile profiles: `runtime-tokio` and `runtime-smol`. Both profiles use Lapin's `default_runtime()` abstraction; the spike does not introduce either runtime into `orrery-compositor`.

The probe source implements a live AMQP round trip when `AMQP_ADDR` is supplied: connect, create channel, set prefetch to one, enable publisher confirms, declare an exclusive auto-delete queue, consume, publish with `correlation_id` and `reply_to`, validate the received body and correlation ID, acknowledge, and close. Without `AMQP_ADDR`, the binary exits after reporting that it is in compile-only mode.

CI now has a separate Lapin compatibility job which compiles both runtime profiles on Rust 1.89.0. This is intentionally a compile gate, not a broker integration test. The probe still requires execution against the actual HyrxMQ broker, and Node-to-Rust interoperability, reconnect/cancellation, bounded admission and runtime performance remain unverified. No Lapin dependency has been added to the compositor and the compositor lockfile remains untouched.

The first Lapin compile CI attempt exposed an important MSRV trap: although Lapin 4.13.0 itself targets Rust 1.89 and was released against `amq-protocol` 10.7.0, its compatible dependency range resolved `amq-protocol` 10.9.0 and related 10.9 subcrates, which require Rust 1.91. The isolated spike now pins `amq-protocol = 10.7.0` directly to constrain that resolver choice. This keeps the compositor's Rust 1.89 baseline intact while the spike verifies the actual selected graph. A committed spike lockfile is still required before this dependency graph can be considered reproducible; the compositor's Cargo.lock remains unaffected.


### Lapin compile gate passed — live interoperability remains open

CI run [758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914) passed the isolated Lapin 4.13.0 Tokio and smol compile profiles on Rust 1.89.0. The same run passed the TypeScript workspace and Rust compositor jobs. Two probe-source API issues were corrected during this pass: the connection-close reason is converted to AMQP `ShortString`, and the owned correlation-ID value is borrowed for assertion. This is not a live HyrxMQ test: no broker endpoint was supplied to CI, and the Node/Rust cross-client request/reply path remains unverified. The spike's lockfile/reproducibility and live broker test remain outstanding.


### Live HyrxMQ interoperability established for Lapin primitives (2026-12-08)

CI [live interop run 6](https://github.com/zharia/orrery-window-manager/actions/runs/48002163181) passed with HyrxMQ pinned at `1bceeaaddbcfead1af130266b3783dc3ff01691e`. The workflow built the real HyrxMQ AMQP listener and ran Lapin 4.13.0 under both Tokio and smol against that process. Both profiles completed queue declaration, prefetch=1, publisher confirms (`Ack(None)`), publish/consume, body validation, `correlation_id` and `reply_to` preservation, explicit acknowledgement and connection close. This closes the basic Rust-client/broker compatibility gate for the tested protocol primitives.

A further runtime-context defect was found and corrected during this test: Lapin's Tokio `default_runtime()` is `tokio_current()` and requires an ambient Tokio runtime. The standalone probe now owns a Tokio runtime with `async_rs::Runtime::tokio()`; the smol profile uses Lapin's global smol runtime. The HyrxMQ listener's runtime library also needs to be staged in `build/` and the process launched from the HyrxMQ repository directory; the CI harness now mirrors those runtime-layout requirements.

The live workflow has now been extended to execute HyrxMQ's existing Node `amqplib` interop script against the same broker instance. Its result is pending. The next contract-level test must exchange the same versioned spatial-index build request from Node to Rust and a correlated result back, using the agreed AMQP properties. Do not conflate the existing Node basic interop test with that ORRERY-specific contract test.


### Node and Rust AMQP clients both pass against HyrxMQ (2026-12-08)

CI [live interop run 8](https://github.com/zharia/orrery-window-manager/actions/runs/48002504770) passed with the same pinned HyrxMQ listener. In addition to the two successful Lapin 4.13.0 runtime profiles, the workflow ran HyrxMQ's existing Node `amqplib` interop script. Node completed handshake, exchange/queue declaration, bind, consume, ten publishes, publisher confirms, body validation and acknowledgements; it also received `basic.return` for a mandatory unroutable message (reply code 312). The broker process was shared across the Rust and Node checks.

This closes baseline AMQP client interoperability for the two runtimes ORRERY is considering. It is not yet the ORRERY application-level protocol test: the Node spatial-index build envelope has not yet been sent to Rust, admitted through `SpatialSceneIndexBuildRequest::new`, processed by the BVH worker and answered with a correlated result. That cross-language request/reply path is the next implementation gate.


## Volumetric asset contract hardening — 2026-12-08

The versioned VolumeAssetDescriptor is now stricter about two inputs that could otherwise produce silent spatial errors or unsafe resolver behaviour:

- assetUri is a resolver-relative POSIX path, not a URL or host filesystem path. The contract rejects absolute/drive paths, URI schemes, query/fragment components, backslashes, empty path segments, control characters, malformed percent escapes, and decoded traversal/separator segments. The asset resolver must still enforce its configured root and resource ceilings; lexical validation is not a substitute for resolver sandboxing.
- indexToWorld must be affine and its three grid basis vectors must be mutually orthogonal with the declared isotropic voxelSizeMeters. Anisotropic scale or shear is rejected rather than represented by a misleading scalar voxel-size field. Rotation and translation remain valid.

The contract tests now cover encoded traversal, URI/path attacks, singular matrices, mismatched voxel scale, shear and a rotated isotropic basis. This is validation-only: no VDB file is loaded by the TypeScript contract, and no OpenVDB object crosses the service boundary. Grid class/semantic compatibility, bounds-versus-asset verification, byte/voxel budgets and resolver enforcement remain loader responsibilities.


## Volume admission boundary

A structurally valid descriptor is not sufficient authority to publish a decoded grid. The TypeScript contract package now exposes a two-stage, I/O-free admission gate:

1. `validateVolumeAssetBytes` is called by the resolver after streaming the asset and verifying its SHA-256. It enforces a configurable byte ceiling and rejects stale scene revisions before native decoding.
2. `validateVolumeGridMetadata` is called by the OpenVDB adapter after extracting file/grid metadata. It checks the asset identity, grid count, requested grid name, field type, semantic, class, active-voxel ceiling, voxel size, index-to-world transform and world bounds.

The default policy caps a VDB file at 512 MiB, grids per file at 128 and active voxels in the selected grid at 100 million. These are initial defensive defaults, not measured production limits; they must remain configurable and be tuned against representative cloud, smoke and fog assets. The native adapter must enforce byte limits while streaming (not after buffering an unbounded file), hash the exact bytes it decodes, and reject rather than truncate or silently substitute a grid.

Admission is not a decoder, sandbox or renderer. The native OpenVDB reader remains outside the compositor hot path; accepted grids must next be converted into immutable, revision-tagged scene snapshots, with cancellation and lifecycle ownership in the volume service.


## Resolver staging implementation

The new @orrery/volume-resolver package implements the pre-decode byte gate as a Node-owned service boundary. It resolves the descriptor URI beneath a configured asset root, checks canonical-path confinement, rejects a final-component symlink/non-regular file, and stages the asset into a private temporary directory. SHA-256 is calculated over the exact stream written to staging; the file is returned to the caller only after the digest matches.

The resolver enforces the caller-supplied byte ceiling both from file metadata and incrementally during streaming, and supports AbortSignal cancellation. The returned staged asset has explicit dispose() ownership: the native decoder must use it and dispose it after decode, including failure paths. The resolver does not parse VDB or expose native grid handles.

Filesystem root confinement is enforced through realpath checks and a no-follow final open, but it is not a complete capability sandbox against hostile concurrent filesystem mutation. The asset root and staging root must be owned by the ORRERY service account and not writable by untrusted processes. Production integration must also guarantee cleanup in a finally block and apply the descriptor scene-revision admission check before scheduling native decode.


## Revision-safe volume service boundary

`@orrery/volume-service` now composes the resolver and the existing two-stage admission contract. Its injected decoder receives only a staged, SHA-256-verified file. Byte admission occurs before decode; grid metadata admission occurs after decode and before snapshot return. The service checks the scene revision before work, before decode, and after decode, and observes cancellation at each boundary. A revision change during native decoding rejects publication and releases the decoded grid.

The returned snapshot owns the decoded native resource and exposes idempotent disposal. Descriptor and metadata are copied and deeply frozen so callers cannot mutate the admitted transform or bounds after publication. The staged file is removed before ownership transfers to the snapshot; all error paths dispose decoded resources and staged files. The decoder remains an injected interface: no native OpenVDB decoder, grid handle implementation, or renderer is claimed by this package.


### Volume payload transport is a choice, not a prohibition

The volume resolver's current local-file staging path is retained as one implementation. It is not an architectural rule that volume bytes must remain out-of-band or that Hyrx may carry references only. HyrxMQ MAY carry OpenVDB asset bytes or bounded chunks when remote delivery, deployment topology or measured performance makes that appropriate. The choice must account for broker message/frame limits, streaming/chunking overhead, memory pressure, backpressure, integrity verification, retries, cancellation and broker recovery. For large local assets, direct resolver-to-native staging may remain more efficient. Evaluate both paths against representative assets before selecting a default. In either case, verify the complete asset identity before native decode and keep decoding/loading off the compositor frame/input path.

### Native frame admission

The Rust compositor now exposes `rust/compositor/src/volume_pass.rs` as the native counterpart to the TypeScript descriptor. It validates finite transforms and camera coordinates, viewport bounds, depth range, integration limits and non-negative linear radiance (including HDR). `validate_volume_pass_for_frame` additionally requires the prepared descriptor's scene ID/revision and output ID to match the live frame before renderer preparation. A stale scene or replaced output is rejected rather than silently retargeted. This is a typed native admission seam with unit tests, not JSON deserialization, GPU execution or compositor frame-loop integration; those remain subsequent work.
