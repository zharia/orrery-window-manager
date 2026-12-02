# M006 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S006-01 UI Host Feasibility and Design System

**Goal:** Select Linux React host and validate WebGPU.

### Work
- [ ] Prototype two host strategies
- [ ] driver tests
- [ ] focus/input/accessibility/multimonitor
- [ ] runtime protocol
- [ ] define semantic visual-token roles and theme separation
- [ ] reduced-motion behaviour and accessibility review
- [ ] UI frame lifecycle instrumentation
- [ ] ADR.

### Acceptance
- [ ] Host comparison and ADR
- [ ] fallback demonstrated
- [ ] semantic tokens distinguish entity, relationship, epistemic and operational meaning
- [ ] reduced-motion mode preserves destination/focus/context cues
- [ ] rendering path avoids blocking IPC, storage and expensive domain work.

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
- [ ] asynchronous layout cancellation/stale-result handling.

### Acceptance
- [ ] UI state derived from runtime
- [ ] user navigates regions
- [ ] reconnect consistent
- [ ] unchanged input yields stable layout within declared tolerance
- [ ] newer navigation cannot be overwritten by stale work
- [ ] identity/context/provenance preserved through demonstrator journey.

## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
