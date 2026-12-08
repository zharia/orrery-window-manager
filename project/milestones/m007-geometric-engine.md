# M007 — Geometric Engine

- Status: In progress (S007-04 foundations; remaining S007-02, S007-03, S007-04 gates and S007-05)
- Dependencies: M004, M005, M006
- Objective: Provide efficient spatial queries and optional advanced geometric/volumetric capabilities without making them prerequisites for the first usable desktop.
- Sprint count: 5

Detailed sprint goals, work items and exit criteria: [Canonical M007 plan](../DELIVERY_PLAN.md#m007--geometric-engine).

Scope: metric interfaces; Euclidean baseline; Poincaré/hyperbolic prototype; conformal scale fields; spatial acceleration structures; OpenUSD-derived stable-ID indexes; point/landmark queries; sparse volumetric fields; precomputed clouds, smoke and fog; wgpu volume presentation; numerical stability and landmarks.

Architecture: [Spatial Index and Volumetric Fields](../../docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md), decision [ADR-0020](../../docs/decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md).

Non-goals: advanced geometry or volumetrics as desktop prerequisites; projection mislabelled as intrinsic geometry; visual transforms as canonical entity movement; OpenVDB as the universal object index; real-time fluid/weather simulation as a first-release requirement.
