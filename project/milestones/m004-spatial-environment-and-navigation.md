# M004 — Spatial Environment and Navigation

- Status: Planned
- Objective: Persistent spatial placement, hierarchical regions, deterministic navigation and stable presentation layout contracts.
- Dependencies: M001, M002, M003.

## Scope
Coordinate frames; region hierarchy; spatial index abstraction; Euclidean layout; directional navigation; history; anchors/bookmarks; scene bounds and stable node correspondence; deterministic layout inputs.

## Sprint breakdown
S004-01 spatial model; S004-02 navigation/memory.

## Acceptance criteria
- [ ] Frames distinct
- [ ] display changes do not rewrite world positions
- [ ] navigation separate from movement
- [ ] deterministic focus
- [ ] scene coordinates explicitly identify coordinate frames
- [ ] identical canonical revisions, layout policy and constraints produce stable layout within declared tolerance
- [ ] pinned anchors survive context changes and output topology changes
- [ ] scene hierarchy does not create canonical containment relationships
