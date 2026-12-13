# M007 — Geometric Engine

- Status: Parked — existing S007-04 groundwork retained; core-first gate applies
- Dependencies: M004, M005, M006
- Objective: Provide efficient spatial queries and optional advanced geometric/volumetric capabilities without making them prerequisites for the first usable desktop.
- Sprint count: 5

Detailed sprint goals, work items and exit criteria: [Canonical M007 plan](../DELIVERY_PLAN.md#m007--geometric-engine).

Scope: metric interfaces; Euclidean baseline; Poincaré/hyperbolic prototype; conformal scale fields; spatial acceleration structures; OpenUSD-derived stable-ID indexes; point/landmark queries; deterministic procedural organic geometry; multi-scale/adaptive detail; sparse volumetric fields; bounded precomputed clouds, smoke and fog; wgpu volume presentation; numerical stability and landmarks.

Architecture: [Spatial Index and Volumetric Fields](../../docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md), decision [ADR-0020](../../docs/decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md).

Non-goals: advanced geometry or volumetrics as desktop prerequisites; projection mislabelled as intrinsic geometry; visual transforms as canonical entity movement; OpenVDB as the universal object index; real-time fluid/weather simulation as a first-release requirement.


## Visual responsibility — optional organic geometry

M007 supplies advanced geometric capabilities that may enrich the Living Computational Ecosystem after the first usable desktop. It does not own the design system, palette, launcher, terminal appearance or Workspace semantics. The approved visual direction may inform evaluation of bounded recursive branching/L-systems, phyllotaxis, fractal motifs, reaction-diffusion, mycelial fields, conformal scale fields and adaptive detail. These are candidate techniques, not a mandatory feature checklist.

S007-03 is the natural home for multi-scale and conformal adaptive detail; S007-04 provides spatial queries, culling and landmark lookup; S007-05 may support bounded precomputed atmospheric volumes. Geometry must be deterministic where it affects layout/navigation, cancellable, LOD-aware and budgeted. Transient decorative detail is renderer state, not a proliferation of canonical entities. OpenVDB remains specialised for sparse fields/volumes, not a universal scene or object store. Real-time fluid, weather or particle simulation is out of scope for the first usable desktop.

M007 remains optional and parked. Its advanced effects must never become prerequisites for M006 acceptance; see [Art Direction](../../docs/design/ART_DIRECTION.md) and [Spatial Index and Volumetric Fields](../../docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md).
