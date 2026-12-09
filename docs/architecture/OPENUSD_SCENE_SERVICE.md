# OpenUSD Scene Service Boundary

**Status:** Contract baseline; Rust OpenUSD is the preferred implementation candidate under [ADR-0018](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md). Production integration remains gated by conformance and deployment evidence.

## Responsibility split

- **OpenUSD scene service:** owns the composed `UsdStage`, layer stack, edit targets, composition, stage persistence and scene revisions.
- **Node runtime:** owns Workspace/window/Context/ApplicationInstance identity, canonical Workspace assignment, lifecycle, authorisation and durable domain facts.
- **Smithay compositor:** owns Wayland protocol objects, native surface lifecycle, buffer ownership, input/focus, outputs, frame scheduling and actual presentation.
- **Presentation Engine:** consumes immutable revisioned scene snapshots and produces bounded render/pick work for replaceable renderer adapters.

A USD prim is a presentational projection. It cannot create, retain, destroy or authorise a native Wayland surface. A USD path is a mutable composition address, never a durable ORRERY identity.

## Public contract

The first transport-neutral contract lives in `packages/contracts/src/scene.ts` and is exported from `@orrery/contracts`.

It defines:

- stable scene, presentation, Workspace and window identifiers;
- monotonically revisioned scene snapshots;
- four distinct layer kinds: Workspace, runtime projection, user override and session;
- explicit coordinate convention, parent-local 4×4 transforms and per-owner `frameMappings` with source-units-per-metre calibration;
- Workspace work-area frames and durable default camera views; the SceneSnapshot v2 contract carries the Workspace-local camera transform and projection optics, while transient navigation state remains in the session layer;
- opaque runtime-issued surface binding IDs;
- expected-revision scene mutations and typed mutation outcomes, including Workspace-move projections that Node has already authorised.

The current SceneSnapshot v2 contract includes a Workspace-local `defaultView` camera transform, projection, focal length, aperture and near/far clipping range. The camera pose must be rigid: finite affine transform, orthonormal basis and positive determinant; scale and shear are rejected. Workspace upsert projections carry an explicit default camera; the OpenUSD evaluation adapter authors it as a durable `UsdGeomCamera` under the Workspace's `Views` scope and returns the composed values in snapshots. This is the initial single-view contract; transient camera interpolation and active-view session state remain a separate Presentation Engine concern.

The TypeScript validators are intentionally structural. They now enforce unique layer, presentation, Workspace, window and opaque surface-binding identities; require each projected window to reference a Workspace in the same snapshot; enforce the persistence constraints of generated/session versus durable layers; and validate mutation-result revision transitions (one-step advance on success, unchanged revision on rejection). The service must additionally enforce caller identity, canonical Workspace authority, layer ownership, USD composition validity, path/asset policy, native binding liveness and transactional publication. Structural validation is not authorisation.

## Initial layer policy

| Layer | Owner | Writable | Persistent | Purpose |
|---|---|---:|---:|---|
| Workspace | Workspace | Yes | Yes | Durable spatial arrangement and anchors |
| Runtime projection | Scene service | No | No | Generated projection of live runtime facts |
| User override | User/profile | Yes | Yes | Durable presentation preferences |
| Session | Session | Yes | No | Navigation, selection and previews |

The native implementation must define exact layer-stack strength and edit-target rules. Runtime projections must not be directly edited; user opinions may override presentation defaults but never lifecycle, identity or security facts.

## Coordinate convention

The initial contract fixes linear units to metres, right-handed coordinates and **Y-up** for `orrery-world-v1`. Transforms use OpenUSD Gf's row-major matrix layout and row-vector convention; translation occupies the final row, and local transforms are composed before parent/world transforms. This is encoded as `openusd-gf-row-major-row-vector` in the contract rather than left to each renderer adapter to guess. Wayland surface-local, Wayland output-logical and presentation-viewport frames remain explicitly distinct. See the [OpenUSD Gf matrix convention](https://openusd.org/release/api/class_gf_matrix4d.html) and [UsdGeom linear algebra conventions](https://openusd.org/release/api/usd_geom_page_front.html).

The adapter must document matrix storage/order, transform composition order, pixel/logical scaling, output transform handling and conversion boundaries. Each output/surface/viewport mapping declares its owner ID and source frame, target world frame, source-units-per-metre calibration and affine transform. The contract validates the affine matrix and requires the X/Y basis lengths to agree with the reciprocal calibration. Calibrations are per frame owner: different outputs may have different logical scales. An empty mapping list means no authoritative calibration has been supplied; consumers must not infer one or invent a global DPI. Stage metadata must record the chosen up-axis and unit metadata consistently with the public convention.

## Mutation protocol

1. Authenticate the caller and resolve its canonical domain permissions in the Node/runtime authority.
2. Check `expectedRevision` against the currently published scene revision.
3. Verify the requested edit layer, ownership and allowed operation.
4. Apply the mutation to an isolated edit target/transaction.
5. Compose and validate the resulting stage, stable-ID correspondence and invariants.
6. Publish the new revision atomically, or discard the edit without exposing partial state.

A stale revision returns a conflict with the current revision; it is not silently rebased. Retries require a fresh snapshot and explicit caller decision. Mutations must be bounded and cancellable.

## Identity and native bindings

Every ORRERY presentation prim carries an explicit stable presentation ID in namespaced custom data or a future registered schema. A separate validated correspondence index maps that ID to the current composed prim path and stage revision.

Window IDs and Workspace IDs remain runtime-issued identifiers. Context references on Window projections are optional until process attribution is reliable; the absence of attribution must not be replaced with a fabricated Context. A surface binding ID is opaque and generation-bound; it is not a Wayland pointer, file descriptor, object ID or serialisation of a Smithay resource. Unmap/destroy invalidates the binding. Stale USD data cannot resurrect it.

Every managed window has exactly one canonical Workspace assignment in Node. A scene snapshot may project that assignment, but cannot authoritatively alter it. Moving a window changes canonical assignment through a Node runtime command; only after Node accepts that command does the runtime projection mapper produce the typed `move-window-workspace` mutation, using the scene-service revision separately from the Node domain revision. The projection updates the explicit Workspace reference and presentation hierarchy in one revisioned runtime-layer transaction, preserving the window's world-space transform and stable identities. Switching Workspace is navigation and has no process or Context execution side effect.

## Security and resource policy

Before external or user-authored USD is loaded, the implementation must establish:

- resolver contexts restricted to approved roots and schemes;
- path traversal and symlink policy;
- no implicit network asset resolution;
- layer provenance and ownership;
- maximum composition depth, prim count, payload bytes and traversal work;
- cancellation and timeout semantics;
- explicit handling of unsupported schemas and asset versions.

Do not flatten the composed stage as a routine persistence mechanism. Preserve authored layer provenance and composition recipe.

## Binding and deployment gate

The Rust-native `openusd` crate (currently evaluated at **0.9.0**) is the preferred production adapter candidate. The official OpenUSD v26.11.1 Python spike remains the reference behaviour and fixture producer. The Rust crate is not yet promoted: its declared MSRV (Rust 1.96) is newer than the compositor's current Rust 1.86 toolchain, so the evaluation crate is isolated under `spikes/openusd-rust/`. Its first smoke tests cover in-memory stage authoring, composed traversal and USDA stable-ID round-trip only. Evaluate the Rust adapter against a reproducible deployment and conformance gate covering:

- supported OpenUSD version and ABI/package distribution;
- startup, stage-open, composition, edit, traversal and save latency;
- memory use and thread-safety constraints;
- cancellation and crash isolation;
- IPC overhead and immutable snapshot throughput;
- Linux packaging and clean-checkout CI.

A standalone C++ service remains a fallback comparator if the Rust implementation fails correctness, deployment or performance gates; Python remains evaluation/reference only. Whether the Rust adapter runs in-process in a dedicated scene-service process or behind a separate process boundary must be decided using crash isolation, allocator/runtime, IPC overhead, startup cost, memory and snapshot-throughput evidence. Regardless of deployment, the service must never become a synchronous dependency of Wayland input or frame scheduling.

No OpenUSD C++/Python object, pointer, Sdf path or binding-specific type may cross TypeScript IPC or Hyrx contracts. Do not add a production OpenUSD dependency to the compositor crate.

## Current implementation status

The TypeScript contract baseline and structural tests are committed. An evaluation-only Python adapter now creates and composes real `UsdStage` instances, exercises durable Workspace-layer persistence and emits the shared snapshot contract. This remains a spike rather than a production stage service: no production resolver, native C++/Rust adapter, supervised service process, or live Wayland-surface projection exists yet.


## Evaluation spike — Python binding and stage semantics

An evaluation-only adapter now exists under `spikes/openusd-python/`, using the `usd-core==26.11` wheel (the OpenUSD v26.11.1 release line). This is a test harness, not a production Python runtime decision.

The spike has verified:

- Stage creation, `/ORRERY` default prim, Y-up metadata and metre units.
- Workspace and window Xform prims with explicit ORRERY custom-data identities.
- Stable presentation-ID lookup after a prim is reparented to a different USD path; the stored Workspace assignment remains unchanged, proving that USD hierarchy is not domain identity. A separate revisioned move-projection test then changes the explicit Workspace reference while preserving stable IDs and runtime-only surface binding.
- Layer strength: user overrides supersede runtime projection; the session layer supersedes user overrides.
- Runtime window projections and opaque Wayland surface-binding IDs are not written to durable files.
- Durable Workspace layer round-trip.
- Revision-checked edits: stale revisions are rejected without invoking the edit; accepted edits advance exactly one revision; invalid composed state rolls back the target layer and leaves the revision unchanged.

The adapter is single-owner and serializes edits. Its `apply_scene_mutation` dispatcher supports Workspace upsert on the durable Workspace layer, Window upsert and Workspace-move projection on the transient runtime layer, and presentation removal on the layer that owns the prim. It rejects wrong-layer requests, Workspace removal while assigned Windows remain, and deletion when stronger user/session layers still contain opinions. It publishes no snapshots until an edit has passed composition/identity validation. Its latest increment projects an already-authorised Node Workspace move into the runtime layer: it reparents the presentation prim, updates the explicit Workspace reference, preserves the window's composed world-space transform even when the destination Workspace has a different transform, preserves Window/Context/presentation/surface-binding identities, and advances the scene revision exactly once. A stale revision or unknown target cannot publish a partial move. The durable Workspace layer is unchanged. This is a scene projection operation, not a command authority; Node must authorise the domain move first. Its `snapshot()` output is compared byte-structure-for-structure with the shared fixture at `packages/contracts/test/fixtures/openusd-scene-v2.json`; the TypeScript contract tests validate that same fixture. This closes the first Python/OpenUSD-to-TypeScript contract seam. It is still a prototype transaction boundary, not the final service protocol or a substitute for concurrency and crash-recovery testing.

CI workflow [OpenUSD stage evaluation](https://github.com/zharia/orrery-window-manager/actions/workflows/openusd-stage-spike.yml) run [47825458308](https://github.com/zharia/orrery-window-manager/actions/runs/47825458308) passed all 13 tests and a 64-window benchmark smoke run. Core CI [47825466840](https://github.com/zharia/orrery-window-manager/actions/runs/47825466840) passed TypeScript build/typecheck/tests, Rust format/Clippy/workspace tests, compositor build and live Wayland client smoke. The 64-window hosted-runner harness has reported approximately 23.4 ms for stage startup/initial composition and 124,592 KiB peak process RSS in its latest recorded run. These are environment-specific Python-spike observations, not production performance claims or a fair comparison with C++/Rust alternatives. Retain the harness as a repeatable baseline for the binding/process bake-off.

Follow-up OpenUSD CI [47826817842](https://github.com/zharia/orrery-window-manager/actions/runs/47826817842) passed all 15 tests, including revisioned Workspace move projection, plus the 64-window benchmark harness. Core CI [47826817981](https://github.com/zharia/orrery-window-manager/actions/runs/47826817981) passed TypeScript build/typecheck/tests, Rust format/Clippy/workspace tests, compositor build and live Wayland client smoke.

Still unselected: Python service process, native C++ service process, or Rust FFI. The Python spike has not been promoted into the ORRERY runtime. No Hydra/imaging dependency, compositor integration, live Wayland surface binding, or production asset resolver has been added.


The normative prim, custom-data, transform, layer, persistence and revision mapping is specified in [OPENUSD_PRIM_SCHEMA.md](OPENUSD_PRIM_SCHEMA.md).


The explicit per-frame calibration contract is verified by core CI [47828070750](https://github.com/zharia/orrery-window-manager/actions/runs/47828070750) and OpenUSD stage CI [47828430440](https://github.com/zharia/orrery-window-manager/actions/runs/47828430440), which passed all 15 Python stage tests and the benchmark harness. The evaluation spike emits no mappings until authoritative output topology is available.


The evaluation adapter now implements the initial mutation set: Workspace upsert on the durable Workspace layer; Window upsert and move projection on the transient runtime layer; and presentation removal on the layer that owns the prim. Workspace removal is rejected while any Window remains assigned to it. Unsupported operations and wrong-layer requests reject explicitly. Identity validation also rejects duplicate Window IDs and duplicate opaque surface-binding IDs, with rollback and unchanged revision. This remains an evaluation adapter; it is not yet wired to Node's live event stream.


The complete initial mutation set, including atomic multi-layer Workspace removal and rollback, passed OpenUSD CI [47831496795](https://github.com/zharia/orrery-window-manager/actions/runs/47831496795) with 24 tests. Core CI [47831496885](https://github.com/zharia/orrery-window-manager/actions/runs/47831496885) passed Rust and TypeScript jobs.


## Node projection delivery and recovery

The Node runtime maintains the authoritative Workspace domain revision. The scene service maintains its own independent USD scene revision. `createSceneProjectionBatch` converts a contiguous retained domain-event batch into ordered scene mutations whose `expectedRevision` values advance from the caller-supplied USD revision; the two clocks must never be equated. `SceneProjectionCoordinator` delivers those mutations sequentially through a `SceneMutationPort` and advances the domain cursor only after validating an accepted acknowledgement with the expected scene ID and previous scene revision.

A journal-retention gap, missing event, explicit scene rejection, malformed acknowledgement or ambiguous transport outcome stops incremental delivery. An ambiguous outcome is not automatically replayed: the mutation may already have committed. The caller must obtain/rebuild an authoritative Workspace snapshot, use `createWorkspaceDomainProjection` to produce the transport-neutral domain projection, and ask the scene service to reconcile identities and assignments while preserving its own transforms, visibility, frame mappings and layer opinions. `reconcileFromAuthoritativeSnapshot` performs this port-mediated merge and validates the canonical four-layer policy and that the returned scene snapshot contains exactly the managed Workspace/Window identity set. It records the domain revision captured before the asynchronous merge, ensuring events committed during reconciliation remain in the journal for the next incremental drain. Manual integrations may call `reconcileAfterSnapshot` only after equivalent validation. Node must never manufacture replacement spatial state as a side effect of domain recovery. This coordinator is currently transport-neutral and fake-port tested; it is not yet registered in the Runtime composition root and does not establish a production IPC protocol, durable outbox or crash recovery.


The evaluation adapter's `reconcile_domain_projection` operation is the recovery counterpart to incremental mutations. It accepts only Node-owned Workspace/Window identity and assignment facts, creates missing prims, removes stale managed projections, and updates assignments without supplying transforms or visibility. Existing USD presentation opinions therefore survive Node snapshot recovery; a Workspace move recalculates the parent-local matrix to preserve world placement. Durable Workspace and runtime projection edits share one rollback boundary. The service returns its composed scene snapshot for the coordinator to validate. This implementation is currently confined to the Python evaluation spike.


## Evaluation process transport

The evaluation harness now includes a real Python/OpenUSD process and a Node `UnixSceneMutationPort`. It uses the existing 4-byte big-endian framed IPC protocol and protocol-v1 handshake, with 1 MiB frame bounds, strict JSON duplicate-key/depth checks, Linux `SO_PEERCRED` verification against the launching Node process, a mode-0700 socket directory and mode-0600 socket. The process supports mutation, domain-projection reconciliation and snapshot query messages. The OpenUSD workflow builds the Node workspace and runs a real end-to-end test. This proves the separation boundary and revision/reconciliation semantics, but remains evaluation-only: Python versus native C++/Rust binding selection, production process supervision, durable event outbox, crash recovery, asset sandboxing and production resource limits are unresolved.


## Rust implementation evaluation update

The preferred candidate is the pure-Rust `openusd 0.9.0` crate. Upstream declares Rust 1.96 as its MSRV, so ORRERY evaluates it in an isolated Cargo package rather than raising the Smithay compositor toolchain. The first spike is in `spikes/openusd-rust/`; it authors a minimal ORRERY stage, traverses composed prims and verifies stable custom identity attributes across USDA save/reopen. These tests are deliberately narrow and do not establish parity with the official OpenUSD implementation.

The Rust adapter must next be tested against the Python-generated `SceneSnapshot v2` fixture, then against composition/layer/edit-target/reparenting cases and representative USDA/USDC/USDZ assets. Only a demonstrated supported subset may be exposed through the existing versioned scene-service contract. The evaluation workflow is [openusd-rust-spike.yml](../../.github/workflows/openusd-rust-spike.yml).


The first Rust-native API slice is now verified: OpenUSD CI [47845022990](https://github.com/zharia/orrery-window-manager/actions/runs/47845022990) passed formatting, Clippy and two tests covering in-memory stage authoring/traversal and stable-ID persistence through USDA save/reopen. Core CI [47845023104](https://github.com/zharia/orrery-window-manager/actions/runs/47845023104) passed the existing TypeScript and compositor Rust gates. This is deliberately a narrow smoke test; it does not yet validate composition, layer strength, edit targets, schema fallbacks, asset resolution, snapshot parity or production service integration.


## Procedural scene contributions

OpenUSD is the canonical composed scene description, but generated environments should not be represented by eagerly authoring one unique mesh prim per repeated object. The procedural source definition is a separate, versioned record containing generator identity/version, seed, parameters, coordinate convention, source revisions and explicit user overrides. It is the reproducibility contract for generated contributions; it does not replace the composed USD stage as the scene-description authority.

A generator contributes reusable prototypes, instance transforms and bounded spatial regions. The scene service composes these contributions through owned layers and standard USD mechanisms (including references, variants, payloads and UsdGeomPointInstancer where appropriate). User-authored opinions remain separate and must survive regeneration. Generated layers are replaceable projections; generator provenance and parameters must remain inspectable.

Generation and composition are asynchronous, cancellable and subject to explicit budgets for time, memory, prim count, payload bytes and dependency depth. They must not execute synchronously on compositor input or frame-critical paths. The Presentation Engine consumes immutable revisioned snapshots/chunks and derives GPU-oriented geometry batches, shared prototypes, instance buffers and material tables. GPU resources and scene pages are derived caches, not durable scene authority. See [Procedural Scene Generation](PROCEDURAL_SCENE_GENERATION.md) and [Scene Paging and Resource Management](SCENE_PAGING_AND_RESOURCES.md).
