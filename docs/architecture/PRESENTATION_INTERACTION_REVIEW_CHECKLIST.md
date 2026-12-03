# Presentation and Interaction Review Checklist

**Audience:** maintainers, development agents and reviewers  
**Status:** Normative review checklist

Use this checklist for changes to presentation snapshots, scene graph construction, renderer adapters, hit-testing, input routing, contextual commands, frame scheduling or renderer resource lifecycle.

## Canonical and presentation boundaries

- [ ] Canonical information state, renderer-neutral presentation snapshots and backend render graphs remain distinct.
- [ ] Scene hierarchy, visibility, adjacency and renderer object identity are not treated as canonical semantics.
- [ ] Scene snapshots are immutable, revisioned and built from immutable inputs.
- [ ] Stale asynchronous preparation and stale pick results cannot overwrite or act upon newer scene generations.

## Geometry and interaction consistency

- [ ] Each published scene generation has one resolved geometry result per relevant presentation node.
- [ ] Layout, clipping, culling/visibility, paint order, hit-testing and accessibility bounds use that result or deterministic projections.
- [ ] Hit-testing respects effective clips, visibility, paint order and interaction policy.
- [ ] A hit resolves through presentation-node identity and versioned canonical correspondence.
- [ ] Coordinate frames and conversions are explicit; backend transforms do not mutate canonical geometry.

## Scene and resource lifecycle

- [ ] Detachment/reparenting is distinct from final destruction.
- [ ] Destroy is idempotent; recursive destruction follows explicit ownership.
- [ ] Every resource has one owner or a declared shared-ownership policy.
- [ ] GPU resources referenced by submitted work are retained until safe completion.
- [ ] Partial construction, cancellation, renderer teardown and device/context loss are tested.

## Input and command routing

- [ ] All input surfaces resolve to stable typed command IDs.
- [ ] The CIE remains the single owner of command routing; no parallel command registry is introduced.
- [ ] Global and focus-scoped layers have deterministic precedence and disposal.
- [ ] Pending sequences are bounded, queryable and invalidated on relevant focus/target/mode changes.
- [ ] Native keyboard focus, strategic UI focus, selected target, Workspace and default launch Context are not conflated.
- [ ] Preview is non-mutating; commit revalidates target/context; success requires authoritative acknowledgement.
- [ ] Essential operations have keyboard and accessible alternatives.

## Scheduling and verification

- [ ] Strategic Interface invalidations are coalesced and rendering returns to idle when clean.
- [ ] Continuous rendering has an explicit owner and termination condition.
- [ ] Native compositor frame scheduling remains independent.
- [ ] Headless/fake-adapter tests cover geometry, snapshots, hit-testing, lifecycle, scheduling and command routing.
- [ ] Host/GPU integration tests cover only the adapter-specific behaviours that cannot be proven headlessly.
- [ ] Performance claims identify hardware, driver, backend, workload and percentile measurements.

## Dependency discipline

- [ ] No terminal-specific renderer/layout dependency is introduced merely because it appears in OpenTUI.
- [ ] A new dependency or subsystem has a demonstrated requirement and a documented lifecycle/maintenance cost.
