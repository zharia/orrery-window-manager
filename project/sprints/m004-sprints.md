# M004 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S004-01 Spatial Coordinates and Regions

**Goal:** Define coordinate frames and persistent regions.

### Work
- [ ] World/region/output/viewport/surface frames
- [ ] transforms
- [ ] hierarchy
- [ ] anchors
- [ ] planar index evaluation
- [ ] scene-node bounds and renderer-neutral layout inputs
- [ ] stable layout constraints and deterministic snapshot inputs.

### Acceptance
- [ ] Frame types prevent mixing
- [ ] display changes do not rewrite world coordinates
- [ ] index replaceable
- [ ] layout outputs identify coordinate frame and source revision
- [ ] repeated layout for identical inputs is stable within declared tolerance.

## S004-02 Navigation and Spatial Memory

**Goal:** Implement deterministic navigation and spatial memory.

### Work
- [ ] Directional resolution
- [ ] navigate separate from move
- [ ] history/bookmarks
- [ ] pinned anchors
- [ ] bounded layout
- [ ] keys
- [ ] scene transitions preserve anchor/entity correspondence across context changes.

### Acceptance
- [ ] Deterministic focus
- [ ] navigation does not move
- [ ] anchors persist
- [ ] history restores context
- [ ] stale layout results cannot overwrite current navigation
- [ ] scene hierarchy is not persisted as canonical containment.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
