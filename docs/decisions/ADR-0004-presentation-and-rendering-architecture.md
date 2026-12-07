# ADR-0004: Presentation and Rendering Architecture

- Status: Accepted; scene-graph technology superseded by ADR-0017
- Date: 2026-12-02

## Context

ORRERY requires large multidimensional information spaces and multiple contextual views. VulkanSceneGraph (VSG) demonstrates useful approaches to traversal, paging, LOD, resource management and instrumentation, but it is a C++/Vulkan scene-graph library, not a Wayland compositor or ontology.

Three.js is a credible candidate for spatial and graph-oriented visualisations. It provides scene/camera/geometry/material abstractions, interaction primitives and WebGL/WebGPU rendering paths. It is not a domain model or guarantee of acceptable performance on the target Linux host.

## Decision

Adopt the architectural principles, not VSG as a mandatory dependency or any renderer as the canonical presentation model:

1. Separate canonical information model, OpenUSD composed presentation scene and backend render graph. OpenUSD is the standard scene-description layer under ADR-0017.
2. Introduce a logical Presentation Engine for scene building, LOD, visibility, layout, paging, resource demand, transitions and derived caches.
3. Use immutable revisioned snapshots and reject stale asynchronous results.
4. Support semantic, structural, data, visual and interaction LOD.
5. Treat visibility as distinct from semantic existence/relevance.
6. Make paging, budgets and safe resource retirement explicit.
7. Support independent multi-view snapshots over shared canonical identity.
8. Keep rendering backends replaceable behind adapters.

Three.js is the preferred candidate for the first spatial-renderer prototype in M006, subject to Linux host, driver, WebGPU/WebGL, accessibility, memory and workload validation. It is not yet a mandatory production dependency. React remains the composition layer for ORRERY-authored Strategic Interface UI; this decision does not make React the universal desktop component framework or require adopted Wayland clients to use it. Direct Three.js integration and React Three Fiber are both candidates; defer the choice to a measured prototype. Two-dimensional representations remain first-class and may use React, SVG, canvas or another appropriate backend.

Initial implementation SHOULD remain within the TypeScript runtime/UI boundary unless profiling establishes a compelling reason for a separate native process. Native Rust/wgpu, Vulkan, or VSG-based C++ remain future options, not current dependencies.

## Required boundaries

- Canonical entities, relationships, provenance, contexts and transformations remain runtime-owned.
- Presentation scene nodes are derived and rebuildable; IDs and canonical correspondence are explicit.
- Three.js Object3D instances, geometries, materials, textures, cameras and renderer handles are transient backend objects, never persistent ORRERY entities.
- The renderer compiles presentation descriptions into backend render work. It does not decide semantic truth or durable layout state.
- Scene construction, graph traversal, layout and asset preparation occur asynchronously outside React render and compositor frame/input paths.
- Revision/generation checks prevent old preparation work replacing newer navigation state.
- 3D is used where depth, spatial arrangement or camera navigation adds information value. Timelines, tables, dense comparisons and some graphs may be clearer in 2D.

## Consequences

Benefits include a clear source-of-truth boundary, scalable detail management, testable resource lifecycle and renderer flexibility. Three.js may accelerate spatial visual-language development.

Costs include snapshot/version management, cache invalidation, WebGPU/WebGL divergence, scene traversal, draw-call, transparency, shader, memory and GPU-disposal complexity. These costs must be justified by workload.

## Alternatives

- React components directly query domain state and build scenes ad hoc: rejected due to coupling and weak stale-result/multi-view guarantees.
- Canonical ontology represented as a scene graph: rejected because hierarchy and visibility are presentation constructs.
- Adopt VSG wholesale: deferred due to C++/Vulkan build, memory, interoperability and deployment costs.
- Build a dedicated Rust/Vulkan renderer immediately: deferred pending measured bottlenecks.
- Use Three.js as canonical ontology: rejected; its scene graph has different semantics.
- Require every view to be 3D: rejected; dimensionality follows the information task.

## Revisit when

M006 host/rendering experiments, density benchmarks, Linux driver validation, memory profiles or required features show the current UI renderer is insufficient. Any change preserves canonical/presentation/render separation.
