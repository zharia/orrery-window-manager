# ADR-0004: Presentation and Rendering Architecture

- Status: Proposed
- Date: 2026-12-02
- Decision scope: derived presentation model and renderer implementation boundary.

## Context

ORRERY requires large, multidimensional information spaces and multiple contextual views. A conventional scene graph can help organise and render these views, but cannot become the canonical semantic model. VulkanSceneGraph (VSG) demonstrates useful approaches to multithreaded traversal, paging, LOD, resource management, instrumentation and large-scale scene handling. It is a C++17/Vulkan scene-graph library, not a Wayland compositor or ontology.

## Decision

Adopt the architectural principles, not VSG as a mandatory dependency:

1. Separate canonical information model, renderer-neutral presentation scene graph and backend render graph.
2. Introduce a logical Presentation Engine with scene building, LOD, visibility, layout coordination, paging, resource demand, transitions and cache responsibilities.
3. Use immutable revisioned snapshots and reject stale asynchronous results.
4. Support semantic, structural, data, visual and interaction LOD.
5. Treat visibility as distinct from semantic existence/relevance.
6. Make paging, budgets and safe resource retirement explicit.
7. Support independent multi-view snapshots over shared canonical identity.
8. Instrument preparation, visibility, residency and rendering.

Initial implementation SHOULD remain within the TypeScript runtime/UI boundary unless profiling establishes a compelling reason for a separate native process. React/WebGPU remains the preferred strategic UI direction pending M006 host validation. Native Rust/wgpu, Vulkan, or a VSG-based C++ subsystem remain future options, not current dependencies.

## Consequences

Positive: clearer source-of-truth boundary, scalable detail management, deterministic async preparation, testable resource lifecycle and future renderer flexibility.

Costs: additional contracts, snapshot/version management, cache invalidation, lifecycle complexity and instrumentation. These must be justified by workload; avoid premature service decomposition.

## Alternatives considered

- React components directly query domain state and build scene ad hoc: rejected because it couples rendering to domain traversal and makes stale-result, multi-view and performance guarantees difficult.
- Canonical ontology represented as a scene graph: rejected because scene hierarchy and visibility are presentation constructs, not semantic truth.
- Adopt VSG wholesale: deferred because it introduces C++/Vulkan build, memory, interoperability and deployment costs before a native renderer is justified.
- Build a dedicated Rust/Vulkan renderer immediately: deferred pending host/rendering prototypes and measured bottlenecks.

## Revisit when

M006 host/rendering experiments, realistic density benchmarks, WebGPU/Linux driver validation, memory profiles or required rendering features show the current UI renderer is insufficient. Any change must preserve canonical/presentation/render separation and the public contracts.
