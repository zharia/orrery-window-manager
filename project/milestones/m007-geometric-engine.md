# M007 — Geometric Engine

- Status: In progress (S007-04 foundations; remaining S007-02, S007-03, S007-04 gates and S007-05)
- Dependencies: M004, M005, M006
- Objective: Provide efficient spatial queries and optional advanced geometric/volumetric capabilities without making them prerequisites for the first usable desktop.
- Sprint count: 6

Detailed sprint goals, work items and exit criteria: [Canonical M007 plan](../DELIVERY_PLAN.md#m007--geometric-engine).

Scope: deterministic procedural scene generation; compact generator definitions and reproducible seeds; shared geometry/prototypes and GPU instancing; spatial chunking and progressive materialisation; metric interfaces; Euclidean baseline; Poincaré/hyperbolic prototype; conformal scale fields; spatial acceleration structures; OpenUSD-derived stable-ID indexes; point/landmark queries; sparse volumetric fields; precomputed clouds, smoke and fog; wgpu volume presentation; numerical stability and landmarks.

Architecture: [Spatial Index and Volumetric Fields](../../docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md), decision [ADR-0020](../../docs/decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md).

Non-goals: advanced geometry or volumetrics as desktop prerequisites; projection mislabelled as intrinsic geometry; visual transforms as canonical entity movement; OpenVDB as the universal object index; real-time fluid/weather simulation as a first-release requirement.


## Procedural scene generation — planned capability

Large ORRERY environments are to be generated from compact, versioned procedural definitions rather than authored as enormous collections of unique USD geometry. The procedural definition (generator identity/version, seed, parameters and explicit user overrides) is the reproducible source for generated content. OpenUSD remains the canonical composed scene description and interoperability layer; it is not required to duplicate every repeated instance as an independent mesh.

The planned pipeline is:

1. Deterministic generator produces reusable prototypes, transforms, distributions and bounded spatial chunks.
2. OpenUSD composes generated contributions with Workspace and user-authored layers, using references, variants, payloads and point instancing where suitable.
3. A derived scene runtime materialises only demanded chunks and levels of detail.
4. The Presentation Engine converts those chunks into shared GPU geometry, instance buffers and material tables for the wgpu renderer.
5. Cache and persistence retain the generator definition, version, seed, parameters, provenance and explicit edits; derived GPU resources and transient page caches are rebuildable.

Generation, USD composition and asset resolution must be asynchronous, cancellable and budgeted. They must never block Wayland input, focus or frame scheduling. Determinism is version-scoped: changing a generator version may change output, but must not silently rewrite previously persisted user-authored content. The detailed contract and unresolved design choices are recorded in [Procedural Scene Generation](../../docs/architecture/PROCEDURAL_SCENE_GENERATION.md). The dedicated implementation and hardware-acceptance work is S007-06 in the [canonical delivery plan](../DELIVERY_PLAN.md#m007--geometric-engine).

This is roadmap scope only. No production procedural generator or 3D environment renderer is claimed to exist.
