# ADR-0005: Three.js Spatial Renderer Evaluation

- Status: Proposed; evaluation required in M006
- Date: 2026-12-02
- Related: ADR-0003, ADR-0004

## Context

ORRERY's strategic interface needs spatial layouts, hierarchical clusters, graph overlays, camera navigation, selection/picking, transitions and large populations of repeated visual entities. Three.js offers scene/camera/geometry/material abstractions with WebGL and an evolving WebGPU renderer path. This makes it a credible prototype choice, but does not establish suitability for the target Linux host or ORRERY workloads.

## Proposed direction

Use Three.js as the preferred candidate for the first M006 spatial-renderer prototype. Do not yet make it a mandatory production dependency. Keep it behind the Presentation Engine adapter contract defined in ADR-0004.

React remains responsible for application composition, panels, controls, accessibility and orchestration. The Three.js adapter owns its canvas/render lifecycle, camera, backend scene objects, geometry, materials and GPU resources. Direct Three.js integration and React Three Fiber are both eligible adapter implementations; select by prototype evidence.

## Architectural constraints

1. Canonical information model remains runtime-owned.
2. Presentation Engine emits immutable, revisioned, renderer-neutral scene descriptions.
3. Three.js Scene/Object3D hierarchy is a backend scene, not canonical presentation graph or semantic ontology.
4. Object3D, geometry, material, texture, camera, renderer and GPU handles are transient; never persist them or use object identity as ORRERY identity.
5. Picking resolves through a versioned mapping from backend object/pick ID to stable presentation-node ID and then canonical entity/representation references.
6. Backend scene construction and resource preparation are asynchronous; stale revisions/generations are rejected.
7. GPU resource ownership/disposal is explicit. Shared resources require an auditable lifetime policy; in-flight GPU work completes before destruction.
8. 2D representations remain first-class. Choose 3D only where spatial depth, grouping or camera navigation materially improves the task.
9. WebGPU and WebGL feature differences are surfaced as adapter capabilities. Do not assume WebGPU is a drop-in replacement for every WebGL extension, material, post-processing or shader technique.
10. Renderer-specific details MUST NOT leak into IPC, ontology, persistence or renderer-neutral presentation contracts.

## M006 evaluation plan

Build a demonstrator with:
- 500–2,000 entities, hierarchical clusters and typed relationship overlays;
- stable anchors and explicit entity-to-scene correspondence;
- selection/picking at overview and detailed LOD;
- transformation between spatial and dependency-graph views without identity loss;
- a temporal view or another workload where 2D may be more appropriate;
- scene paging, multi-view and memory-pressure behaviour;
- WebGPU/WebGL paths and visible fallback/reduced mode where supported.

Compare direct Three.js integration with React Three Fiber. Compare at least one spatial/graph task in 2D and 3D. Test on the actual target Linux host and GPU/driver combination.

Record host, kernel, GPU, driver, runtime/browser/WebView versions and backend; frame-time p50/p95/p99 and sustained frame rate; CPU/GPU memory, draw calls, geometry/material/texture counts and resource residency; scene build/layout time, stale-build discard rate and page-in/out latency; picking correctness/latency and transition duration; resource disposal, renderer teardown, device/context loss and fallback; unsupported features, accessibility and debugging implications.

## Acceptance / decision gate

M006 may recommend production adoption only if:
- selected host reliably exposes the required backend on supported hardware;
- fallback/reduced mode is demonstrated and preserves core navigation;
- performance and memory meet declared budgets on reproducible workloads;
- resource ownership/disposal and device/context-loss paths are tested;
- selection and identity invariants hold across views and transformations;
- 2D remains available for tasks where it is superior;
- direct-vs-R3F comparison is documented;
- a superseding ADR records measured evidence.

If evidence is insufficient, retain Three.js as optional prototype or defer it. Do not escalate to native Vulkan/VSG without a measured requirement that cannot be met by the current architecture.

## Risks

- 3D occlusion, perspective and depth ambiguity may reduce legibility.
- Scene hierarchy may tempt domain logic into renderer objects.
- Draw calls, overdraw, transparency, labels and per-object updates can dominate performance.
- WebGPU maturity and feature parity vary by host/backend.
- GPU resources require explicit disposal; removing scene nodes alone is insufficient.
- R3F may simplify declarative composition but adds a reconciliation/scheduling layer; benchmark rather than presume it faster or simpler.
