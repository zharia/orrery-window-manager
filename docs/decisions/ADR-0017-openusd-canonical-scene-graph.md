# ADR-0017: OpenUSD as the Canonical Scene Graph

- **Status:** Accepted
- **Date:** 2026-12-07
- **Related:** ADR-0004, ADR-0005, ADR-0008, ADR-0011, ADR-0018

## Context

ORRERY needs a durable, composable spatial scene model shared by its strategic interface, presentation engine and future spatial tools. A bespoke renderer-neutral scene graph would duplicate substantial scene-description machinery and create another representation to translate. OpenUSD already provides a composed scene graph, typed schemas, transforms, layer composition, references, variants, payload-based working sets and extensible metadata.

OpenUSD is not ORRERY's domain ontology, runtime database, Wayland protocol implementation or renderer. Its scene hierarchy describes spatial/presentational composition; it must not silently become semantic containment or execution authority.

## Decision

Adopt **OpenUSD as ORRERY's standard and canonical scene-description/scene-graph technology**.

1. A composed OpenUSD `UsdStage` is the authoritative scene graph for ORRERY spatial presentation. USD prim paths are scene addresses, not durable ORRERY entity IDs.
2. OpenUSD layers are the standard mechanism for composing scene contributions and separating ownership. The stage's root layer and composition recipe identify the composed scene; layer ownership, edit permissions and persistence policy are explicit.
3. Use standard schemas first: `UsdGeom` for transforms, spatial hierarchy, bounds and geometry; `UsdShade` only where material/shading descriptions are needed; other standard schemas when their domain genuinely applies. Add ORRERY custom schemas only for stable, reusable concepts not adequately expressed by standard schemas or namespaced custom properties.
4. The Node runtime remains canonical for Workspace identity, window-to-Workspace assignment, Context/ApplicationInstance identity, lifecycle, authorisation and durable domain facts. It publishes validated domain projections and mediates authorised scene mutations. OpenUSD owns composed spatial scene description, including authored spatial arrangements and view-specific presentation state. The mapping is explicit and revisioned in both directions.
5. The scene graph is never the canonical ontology or semantic relationship graph. Scene parenting, references, visibility, purpose, variants, payload loading and spatial proximity do not imply domain membership, truth, relevance or authorisation.
6. Smithay remains authoritative for native Wayland surface lifecycle, output/input, focus, keyboard/pointer routing, buffer ownership, frame scheduling and actual compositor presentation. A Wayland surface is represented in USD only by a stable ORRERY presentation prim carrying a runtime-issued opaque identity; the USD prim does not own or prolong the native resource.
7. The Presentation Engine consumes composed USD state and produces bounded, revisioned render/presentation work. The preferred rendering direction is the Rust OpenUSD + wgpu architecture in ADR-0018. wgpu remains behind the Presentation Engine contract; Smithay owns native presentation. Bevy is not an architectural dependency. Hydra and other renderer paths remain possible only if evidence justifies revisiting the decision.
8. USD stage access is isolated behind a versioned scene service/adapter. No OpenUSD C++/Python object, pointer, Sdf path or USD-specific type crosses public TypeScript IPC/Hyrx contracts. The adapter exposes stable IDs, revisions, typed scene operations and immutable snapshots. Do not add a Python runtime dependency or select a language binding until the integration spike demonstrates deployment, threading, memory and latency characteristics.
9. Scene mutations are transactional at the ORRERY service boundary: validate authorisation and expected revision, apply to an owned edit layer, compose/validate, then publish a new revision. Failed or stale edits do not publish partial state. Frame and input paths never synchronously query or mutate USD.
10. Use payloads and bounded working sets for large or optional subtrees; avoid flattening composed scenes as a normal persistence or runtime operation. Define asset resolver policy, path sandboxing, resource budgets and layer provenance before loading untrusted or external USD assets.

## Ownership and layer policy

The initial implementation shall distinguish at least:

- **Workspace scene layer:** durable, Workspace-owned spatial arrangement and anchors.
- **Runtime projection layer:** generated, replaceable representation of current windows, applications and other runtime facts. It is not hand-edited or treated as authoritative for those facts.
- **User override layer:** durable user-authored presentation overrides with explicit precedence over generated defaults, but never over native security or lifecycle facts.
- **Session layer:** transient active-Workspace navigation target, in-flight camera pose, selection and previews; never implicitly persisted as durable Workspace state.

A Workspace is a spatial work area in the shared world. Its durable Workspace-layer prim carries the work-area frame and a child `UsdGeomCamera` that defines its default view. The session layer carries the active navigation target and the camera pose while moving between Workspace views. Switching Workspaces is continuous camera navigation, not scene replacement or a Workspace-membership visibility toggle.

The exact file layout, layer stack order, edit-target policy, asset resolver and persistence backend are implementation details to be fixed by the S004/S006 OpenUSD integration spike. Layer strength must be documented and tested; stronger opinions must not be used to bypass runtime authority.

## Required invariants

- Stable ORRERY IDs are stored as explicit custom data/attributes and mapped through a validated index; USD paths may change during reparenting or composition.
- Every managed window has exactly one canonical Workspace assignment in Node. A USD representation cannot create a second assignment.
- Each Workspace has a durable spatial frame and one default `UsdGeomCamera` view in the initial model. The camera transform is Workspace-local; its scene path is not identity.
- Switching Workspaces changes the transient navigation destination and camera pose only. It does not hide/show Workspace members, mutate assignments, or alter execution state.
- All Workspaces remain in the composed scene; being outside the active camera frustum is not semantic invisibility or non-existence.
- Each scene snapshot and pick result carries stage/scene revision and stable presentation ID. Stale picks and mutations are rejected or re-resolved.
- Coordinate systems, units, up-axis, handedness, time codes and transform conventions are explicitly declared at stage boundaries. Per-output source-to-world affine mappings carry explicit logical-units-per-metre calibration and are validated against their matrix scale. Wayland surface-local, output-logical and USD world coordinates are never implicitly interchangeable.
- Scene hierarchy is presentational. Semantic relationships remain in the ontology/runtime graph.
- Native surface destruction invalidates its presentation binding; a stale USD prim cannot resurrect or retain a Wayland resource.
- Loading, composing, traversing, rendering and editing are budgeted and cancellable. No unbounded composition or asset resolution on compositor-critical paths.
- The scene remains usable in a reduced 2D presentation when a 3D renderer or Hydra is unavailable.

## ORRERY-specific value

The decision is especially valuable for ORRERY because the same spatial environment must serve several distinct consumers and time horizons:

- persistent Workspace arrangements and anchors;
- replaceable live projections of mapped windows and applications;
- user-specific layout opinions and transient navigation/selection state;
- reusable Workspace templates, application constellations and alternate scene variants;
- large or optional spatial regions that can be loaded as bounded payloads;
- multiple renderer adapters and inspection/authoring tools;
- future spatial information, visualisation and simulation-oriented extensions.

OpenUSD's layer composition separates ownership and persistence, while references, variants and payloads avoid inventing a private reuse and working-set system. Standard schemas provide a mature transform/geometry vocabulary. Most importantly, all consumers share one composed scene rather than translating among independently evolving graphs. This reduces bespoke infrastructure and creates interoperability with the wider USD ecosystem.

The benefit is not that OpenUSD supplies ORRERY's desktop semantics. It does not. Its value is that it supplies the scene-description machinery so ORRERY can concentrate on its differentiated work: secure Context execution, semantic navigation, spatial interaction and native desktop integration.

## Consequences

OpenUSD supplies a mature scene-description and composition model and enables interoperability with USD tooling and assets. It also introduces a substantial C++ dependency, schema/version governance, asset-resolution security concerns, composition costs, layer ownership complexity and a language-boundary problem for the TypeScript runtime. These are explicit integration costs, not reasons to create a parallel scene graph.

## Implementation sequence

1. Add OpenUSD architecture contracts and stable ID/revision mapping without introducing it into the compositor's hot path.
2. Prototype a minimal stage service and layer stack with synthetic Workspace/window records; measure startup, composition, edit, traversal, memory and incremental update costs.
3. Validate reparenting, layer strength, session-layer isolation, stale revision rejection, asset sandboxing, payload loading and round-trip persistence.
4. Integrate a Wayland surface projection using opaque runtime identity and generation-bound native handles; verify unmap/destroy invalidation.
5. Connect the strategic renderer through the renderer-neutral Presentation Engine contract. Implement and validate the Rust OpenUSD adapter and wgpu path under ADR-0018, including the GLES-to-Smithay resource hand-off.

## Supersession

This decision supersedes the renderer-neutral *scene graph implementation* assumption in ADR-0004. ADR-0004's separation of domain model, presentation scene and backend render resources remains in force. ADR-0005's Three.js evaluation remains relevant only as a renderer/backend evaluation; Three.js is not the canonical scene graph.

## References

- [OpenUSD Introduction](https://openusd.org/release/intro.html)
- [OpenUSD UsdStage API](https://openusd.org/release/api/class_usd_stage.html)
- [OpenUSD architecture overview](https://openusd.org/release/api/_usd__overview_and_purpose.html)


## Normative implementation mapping

The initial prim, custom-data, transform, coordinate, layer and persistence mapping is specified in [OPENUSD_PRIM_SCHEMA.md](../architecture/OPENUSD_PRIM_SCHEMA.md). The transport-neutral TypeScript contract and evaluation-only Python stage adapter are described in [OPENUSD_SCENE_SERVICE.md](../architecture/OPENUSD_SCENE_SERVICE.md).


## Evaluation evidence update

A separate Python/OpenUSD process is now exercised end-to-end from the Node Workspace coordinator over the existing authenticated Unix IPC framing and handshake. The evaluation service checks peer credentials and private socket permissions, applies scene mutations, merges Node domain projections without replacing USD spatial opinions, and returns composed snapshots. CI run [47840756847](https://github.com/zharia/orrery-window-manager/actions/runs/47840756847) passed 29 Python stage tests and the Node-to-OpenUSD process integration test; core CI [47840756437](https://github.com/zharia/orrery-window-manager/actions/runs/47840756437) passed TypeScript and Rust. This validates the architectural boundary, not the production binding choice: Python, native C++ and Rust/native adapter options remain to be compared under the planned workload and operational constraints.


## Derived spatial indexes and volumetric assets

OpenUSD remains the canonical composed scene description; specialised acceleration structures and sparse volumetric fields are derived, revisioned and rebuildable. OpenVDB is an evaluated candidate for sparse volume data and point indexing, not a replacement scene graph or universal object index. Discrete bounds may use a BVH/R-tree. The Presentation Engine, not OpenVDB, owns volume sampling and rendering. See [ADR-0020](ADR-0020-spatial-indexing-and-volumetric-fields.md) and the [Spatial Index and Volumetric Fields architecture](../architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md).
