# M006 — Strategic Interface Foundation

- Status: Planned
- Objective: First navigable strategic portal, Presentation Engine vertical slice and validated Linux UI host/rendering architecture.
- Dependencies: M002, M003, M004.

## Scope

React UI; runtime client; host/WebGPU spike; entity selection; spatial overview; renderer-neutral scene snapshots; LOD/visibility; scene revisioning and stale-result rejection; resource/paging prototype; reconnection; Three.js spatial-renderer evaluation; contextual command interaction prototype; gesture-driven semantic launcher prototype.

## Renderer evaluation

Three.js is the preferred candidate for the first spatial-rendering prototype, not a pre-approved production dependency. Compare direct Three.js integration with React Three Fiber behind the same renderer-neutral presentation contract. Validate WebGPU and WebGL paths on the actual Linux host/driver/browser or embedded host combination. Include fallback/reduced mode and retain 2D views as first-class.

Benchmark representative spatial, hierarchical and graph workloads at increasing density. Evaluate instancing/batching, draw calls, scene traversal, culling, LOD, paging, multi-view, selection/picking, CPU/GPU memory, resource disposal and device/context loss. Record frame-time p50/p95/p99, scene-preparation duration, selection latency, transition duration and resource residency with hardware, driver, backend and workload specified.

## Sprint breakdown

S006-01 host spike; S006-02 strategic overview; S006-03 contextual interaction and command-surface prototype.

## Acceptance criteria

- [ ] UI consumes snapshots/events
- [ ] not domain owner
- [ ] host ADR
- [ ] region navigation
- [ ] fallback/reduced mode
- [ ] canonical model, presentation scene graph and render graph remain distinct
- [ ] immutable scene snapshots identify all relevant source/policy revisions
- [ ] stale async scene/layout/resource preparation cannot replace a newer view
- [ ] semantic, structural, data, visual and interaction LOD have explicit policies
- [ ] visibility states distinguish filtered, offscreen, occluded, paged-out and absent
- [ ] paging/resource budgets and safe GPU resource retirement are prototyped
- [ ] at least two independent views can resolve selection to the same canonical identity
- [ ] Three.js prototype demonstrates selection mapping to canonical identity without using Object3D identity as domain identity
- [ ] direct Three.js and React Three Fiber integration comparison recorded
- [ ] WebGPU/WebGL capability matrix and fallback behaviour verified on target Linux host
- [ ] 2D and 3D views compared for task suitability
- [ ] performance and memory results recorded against declared workload and reference hardware
- [ ] CIE interaction state machine and typed command contract are specified and prototyped
- [ ] at least one keyboard-accessible command surface and one optional radial/marking-menu experiment share stable command IDs
- [ ] preview/cancel produce no domain mutation; commit revalidates context and target
- [ ] execution feedback waits for runtime/compositor acknowledgement
- [ ] focus capture/restoration, superseding invocation and capability-loss behaviour are tested
- [ ] launcher invocation contract is independent of gesture and presentation surface
- [ ] keyboard/search launcher is the accessible baseline; radial/marking surface is an optional adapter
- [ ] gesture recogniser, profile mapper and executor are separate testable modules
- [ ] visible and learned marking modes preserve stable gesture mappings
- [ ] profiles detect collisions and context changes do not silently remap learned directions
- [ ] at least one composite application/context/placement intent is prototyped with explicit partial-failure semantics
