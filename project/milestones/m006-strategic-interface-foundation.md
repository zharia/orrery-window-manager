# M006 — Strategic Interface Foundation

- Status: Planned
- Objective: First navigable strategic portal, Presentation Engine vertical slice and validated Linux UI host/rendering architecture.
- Dependencies: M002, M003, M004.

## Scope
React UI; runtime client; host/WebGPU spike; entity selection; spatial overview; renderer-neutral scene snapshots; LOD/visibility; scene revisioning and stale-result rejection; resource/paging prototype; reconnection.

## Sprint breakdown
S006-01 host spike; S006-02 strategic overview.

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
