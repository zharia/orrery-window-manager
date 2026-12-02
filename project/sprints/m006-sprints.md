# M006 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S006-01 UI Host Feasibility and Design System

**Goal:** Select Linux React host and validate rendering architecture, including a representative Presentation Engine prototype.

### Work
- [ ] Prototype two host strategies
- [ ] driver tests
- [ ] focus/input/accessibility/multimonitor
- [ ] runtime protocol
- [ ] define semantic visual-token roles and theme separation
- [ ] reduced-motion behaviour and accessibility review
- [ ] UI frame lifecycle instrumentation
- [ ] prototype renderer-neutral scene snapshot and renderer adapter boundary
- [ ] prototype scene build off render/frame callbacks with immutable revision inputs
- [ ] benchmark representative scene density, LOD and paging/resource pressure
- [ ] compare WebGPU host options; record whether native renderer is justified
- [ ] ADR-0003/ADR-0004 review.

### Acceptance
- [ ] Host comparison and ADR
- [ ] fallback demonstrated
- [ ] semantic tokens distinguish entity, relationship, epistemic and operational meaning
- [ ] reduced-motion mode preserves destination/focus/context cues
- [ ] rendering path avoids blocking IPC, storage and expensive domain work
- [ ] presentation scene graph is renderer-neutral and distinct from canonical ontology/render graph
- [ ] stale scene preparation is discarded by revision/generation checks
- [ ] LOD/paging prototype has measured CPU/GPU memory and latency.

## S006-02 Strategic Spatial Overview

**Goal:** Deliver first strategic view of entities and regions.

### Work
- [ ] Snapshot/event client
- [ ] spatial overview
- [ ] selection
- [ ] LOD/viewport
- [ ] context detail
- [ ] reconnect
- [ ] immutable revisioned view models
- [ ] deterministic layout and anchor/lock behaviour
- [ ] spatial continuity journey tests
- [ ] asynchronous layout cancellation/stale-result handling
- [ ] staged visibility/culling and discoverable exclusion states
- [ ] scene page lifecycle and bounded resource manager
- [ ] multi-view selection correspondence.

### Acceptance
- [ ] UI state derived from runtime
- [ ] user navigates regions
- [ ] reconnect consistent
- [ ] unchanged input yields stable layout within declared tolerance
- [ ] newer navigation cannot be overwritten by stale work
- [ ] identity/context/provenance preserved through demonstrator journey
- [ ] overview LOD preserves selection/drill-down and discloses aggregation
- [ ] hidden/offscreen/occluded/paged-out/absent states are distinct
- [ ] two views resolve selected scene nodes to the same canonical entity
- [ ] memory pressure degrades detail without destabilising compositor/UI.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
