# M006 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S006-01 UI Host Feasibility and Design System

**Goal:** Select Linux React host and validate rendering architecture, including a representative Presentation Engine prototype.

### Work
- [ ] Prototype two host strategies
- [ ] Driver tests
- [ ] Focus/input/accessibility/multimonitor
- [ ] Runtime protocol
- [ ] Define semantic visual-token roles and theme separation
- [ ] Reduced-motion behaviour and accessibility review
- [ ] UI frame lifecycle instrumentation
- [ ] Prototype renderer-neutral scene snapshot and renderer adapter boundary
- [ ] Prototype scene build off render/frame callbacks with immutable revision inputs
- [ ] Benchmark representative scene density, LOD and paging/resource pressure
- [ ] Compare WebGPU host options; record whether native renderer is justified
- [ ] Prototype Three.js scene using realistic entity/relationship data
- [ ] Compare direct Three.js integration and React Three Fiber without changing presentation contracts
- [ ] Exercise WebGPU and WebGL paths/fallbacks on target Linux host and document capability gaps
- [ ] Measure instancing/batching, draw calls, picking, GPU/CPU memory, resource disposal and frame-time percentiles
- [ ] Compare 2D and 3D alternatives for a spatial/graph task and a dense-data task
- [ ] Review ADR-0003/ADR-0004.

### Acceptance
- [ ] Host comparison and ADR
- [ ] Fallback demonstrated
- [ ] Semantic tokens distinguish entity, relationship, epistemic and operational meaning
- [ ] Reduced-motion mode preserves destination/focus/context cues
- [ ] Rendering path avoids blocking IPC, storage and expensive domain work
- [ ] Presentation scene graph is renderer-neutral and distinct from canonical ontology/render graph
- [ ] Stale scene preparation is discarded by revision/generation checks
- [ ] LOD/paging prototype has measured CPU/GPU memory and latency
- [ ] Three.js picking resolves through stable presentation IDs and explicit canonical correspondence
- [ ] WebGPU/WebGL differences and unsupported features are documented
- [ ] Direct Three.js vs React Three Fiber comparison includes lifecycle, scheduling, performance and maintenance
- [ ] GPU resource disposal and context/device-loss behaviour are tested

## S006-02 Strategic Spatial Overview

**Goal:** Deliver first strategic view of entities and regions.

### Work
- [ ] Snapshot/event client
- [ ] Spatial overview
- [ ] Selection
- [ ] LOD/viewport
- [ ] Context detail
- [ ] Reconnect
- [ ] Immutable revisioned view models
- [ ] Deterministic layout and anchor/lock behaviour
- [ ] Spatial continuity journey tests
- [ ] Asynchronous layout cancellation/stale-result handling
- [ ] Staged visibility/culling and discoverable exclusion states
- [ ] Scene page lifecycle and bounded resource manager
- [ ] Multi-view selection correspondence
- [ ] Demonstrate a view where 2D is chosen over 3D based on task requirements

### Acceptance
- [ ] UI state derived from runtime
- [ ] User navigates regions
- [ ] Reconnect consistent
- [ ] Unchanged input yields stable layout within declared tolerance
- [ ] Newer navigation cannot be overwritten by stale work
- [ ] Identity/context/provenance preserved through demonstrator journey
- [ ] Overview LOD preserves selection/drill-down and discloses aggregation
- [ ] Hidden/offscreen/occluded/paged-out/absent states are distinct
- [ ] Two views resolve selected scene nodes to the same canonical entity
- [ ] Memory pressure degrades detail without destabilising compositor/UI

## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
