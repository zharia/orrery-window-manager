# Procedural Scene Generation

**Status:** Planned architecture; implementation deferred behind the M001 Working Core MVP and downstream milestone gates.

## Purpose

ORRERY must be able to create substantial 3D environments without requiring users to store or distribute enormous files containing fully expanded geometry. Procedural generation is a first-class content-production path, not a replacement for importing authored assets or for OpenUSD composition.

The design separates three things:

1. **Procedural definition:** the compact, versioned recipe that makes generated content reproducible.
2. **Canonical composed scene:** the OpenUSD stage that composes generated contributions with authored spatial content and user opinions.
3. **Derived runtime representation:** bounded scene chunks and GPU resources prepared for the current view and hardware budget.

OpenUSD remains the canonical scene-description and composition technology under [ADR-0017](../decisions/ADR-0017-openusd-canonical-scene-graph.md). The renderer remains the Rust/wgpu direction under [ADR-0018](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md), subject to its hardware interoperability gate.

## Procedural definition

A persisted procedural definition should contain, at minimum:

- stable definition ID;
- generator ID and semantic version;
- deterministic seed;
- validated, typed parameter set and parameter-schema version;
- coordinate convention, units and spatial domain;
- declared external inputs and their content/revision identities;
- generation policy and requested detail/budget envelope;
- provenance and explicit user-authored overrides or exclusions.

A generator version is part of the identity of the algorithm, not incidental build metadata. The same generator version, seed, parameters and declared inputs must reproduce equivalent output within documented numerical tolerances. A new generator version may produce different output; migration must be explicit rather than silently mutating existing scenes.

Randomness must be derived from stable, spatially partitionable keys where chunk independence is required. Generating chunk B before chunk A must not change either chunk's result. Avoid a single mutable global random stream whose output depends on traversal order or parallel scheduling.

## Representation and composition

The generator should emit reusable prototypes, transforms, attributes and spatial chunks—not an unbounded list of independently duplicated meshes.

Use standard USD mechanisms according to the content:

- shared prototype geometry and references for repeated assets;
- UsdGeomPointInstancer for large populations of repeated, transformable prototypes;
- variants for meaningful authored alternatives;
- payloads and composition arcs for optional or independently loadable regions;
- compact custom metadata for generator provenance and parameter references, not for duplicating the entire generator runtime inside USD.

Generated contributions belong in explicitly owned, replaceable layers or layer subtrees. User-authored overrides remain in stronger, separately owned layers. Regeneration may replace only the generated contribution it owns. It must not flatten the composed stage or erase hand-authored edits.

The procedural definition is the durable recipe; USD is the canonical composed spatial description. A generated USD snapshot may be exported or baked for interchange, archival or consumers that cannot execute the generator, but baking is an explicit operation and is not the default persistence strategy.

## Runtime materialisation

The runtime pipeline is:

1. Resolve the current immutable scene revision and procedural definition.
2. Determine demanded spatial chunks and detail levels from camera, visibility, importance and resource budgets.
3. Schedule deterministic generation asynchronously with cancellation and bounded concurrency.
4. Validate output bounds, coordinate frames, provenance and resource estimates.
5. Compose/publish a revisioned generated contribution without exposing partial state.
6. Derive renderer-neutral batches, then allocate shared GPU geometry, instance buffers and material tables.
7. Retire obsolete CPU/GPU resources only after snapshots and in-flight submissions release them.

No generation, USD composition, asset resolution or GPU allocation may block Wayland input, focus, protocol dispatch or compositor frame scheduling. The Presentation Engine owns demand and revision coordination; the renderer owns backend-specific GPU resources.

## Chunking, LOD and budgets

Chunks are independently addressable, reproducible and cancellable. A chunk cache key includes generator ID/version, seed, relevant parameters, declared source revisions, spatial cell and requested LOD. A mismatch invalidates the derived result.

Support progressive materialisation: a coarse representation may become resident before a finer one, provided its detail level is explicit and transitions do not introduce unstable identity or selection behaviour. LOD is a presentation decision; it must not change canonical entity identity.

Budgets must cover at least generation time, concurrent jobs, CPU memory, decoded asset bytes, USD prim/instance counts, GPU memory, staging memory, upload bandwidth and frame-time impact. On pressure, reduce detail or concurrency, evict unpinned derived pages, and expose a degraded state. Never silently discard durable definitions or user intent.

## Renderer representation

The renderer must not receive a fully expanded object graph merely because the source format is hierarchical. The Presentation Engine should batch compatible content by prototype, material and relevant render state. Repeated instances should share geometry and use compact per-instance transforms/attributes. GPU resource lifetime remains independent of USD prim lifetime and is guarded by scene revision/resource-generation references.

This does not prescribe one universal GPU data structure. Meshes, points, curves, volumes and future specialised representations may require distinct batch formats. The invariant is that derived render data is bounded, revisioned and rebuildable.

## Security and failure handling

Procedural definitions and external dependencies are untrusted inputs. Validate parameter schemas and numeric ranges; bound recursion, output counts, memory and execution time; prohibit implicit network resolution; sandbox filesystem access; and make cancellation cooperative and enforceable. A failed generator must not publish partial scene state or impair the compositor. Unsupported generator versions must fail visibly and preserve the last valid composed scene.

## Planned acceptance

The planned implementation is tracked under **M007 / S007-06**. Acceptance requires:

- deterministic reconstruction across execution order and chunk scheduling;
- compact representation of a large repeated-object environment;
- generated and user-authored layer composition with override preservation;
- bounded asynchronous chunk generation, cancellation, eviction and LOD;
- GPU instance rendering without per-instance mesh duplication;
- cache invalidation on all result-affecting inputs;
- recorded generation, file-size, prim-count, memory, upload and frame-time measurements;
- visible hardware-rendered output on the supported target GPU.

This is future roadmap scope. It does not claim that ORRERY currently imports arbitrary glTF/USD assets, generates production scenes or renders a complete 3D environment. It does not alter the M001 scope or its acceptance gate.

## Related architecture

- [OpenUSD Scene Service](OPENUSD_SCENE_SERVICE.md)
- [Scene Paging and Resource Management](SCENE_PAGING_AND_RESOURCES.md)
- [Spatial Index and Volumetric Fields](SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md)
- [M007 Geometric Engine](../../project/milestones/m007-geometric-engine.md)
- [Canonical Delivery Plan](../../project/DELIVERY_PLAN.md)
