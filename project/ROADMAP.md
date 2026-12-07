# ORRERY Delivery Roadmap

The roadmap is sequenced around a first usable and secure desktop. See the [canonical Implementation Plan](DELIVERY_PLAN.md) for all 47 sprint goals, work items and exit criteria.

## Delivery phases

| Phase | Milestones | Exit |
|---|---|---|
| P0 — Engineering foundation | M001, M002 | Native compositor foundation, runtime, versioned IPC and Hyrx topology proven |
| P1 — Canonical model | M003 | Registry-aware semantic and graph validation |
| P2 — Spatial and execution core | M004, M008 | Persistent Contexts, Dev Container execution, fail-closed isolation, process attribution and Workspace model |
| P3 — First usable desktop | M006 | Strategic interface, safe commands/launcher and adopted terminal integration |
| P4 — Advanced information experience | M005, M007, M009, M010 | Transformations, advanced geometry, representation transitions and temporal views |
| P5 — Durability and release | M011, M012 | Deterministic recovery, security/performance validation, packaging and release readiness |

## Milestone register

| ID | Milestone | Sprints | Dependencies | Status |
|---|---|---:|---|---|
| M001 | Native Compositor Foundation | 5 | Repository bootstrap | In progress — S001-02/03 (Wayland client rendering and spatial-input foundation) |
| M002 | Runtime and Messaging Foundation | 4 | M001 assumptions; contracts in parallel | In progress — S002-01 scaffold |
| M003 | Ontology and Semantic Record Foundation | 3 | M002 contract conventions | Partially complete — S003-01/02 |
| M004 | Workspace, Spatial Model and Navigation | 3 | M001, M002, M003 | In progress — S004-01 OpenUSD foundation; S004-02 Workspace view contract/evaluation; S004-03 camera navigation primitive |
| M005 | Transformation Engine | 3 | M003 | Planned |
| M006 | Strategic Interface and Desktop Integration | 5 | M001, M002, M003, M004, M008 | Planned |
| M007 | Geometric Engine | 5 | M004, M005, M006 | Planned — expanded to include spatial indexing and volumetric presentation |
| M008 | Context Execution and Dev Container Integration | 6 | M002, M003; minimum durable registry port | Planned |
| M009 | Multidimensional Representation and Interpolation | 2 | M005, M006, M007 | Planned |
| M010 | Temporal and Dynamic Information | 3 | M003, M005, M008, M011 | Planned |
| M011 | Persistence and Recovery | 4 | M002, M003, M008 | Planned |
| M012 | Production Hardening and Release | 4 | M001–M011 | Planned |

Workspaces are spatial work areas in one persistent shared 3D world, each with a Workspace-local frame and default camera view. Switching Workspaces is continuous camera navigation to the destination view, not a virtual-desktop hide/show or scene swap. See [ADR-0019](../docs/decisions/ADR-0019-spatial-workspaces-and-continuous-navigation.md).

Spatial interaction is a first-order compositor capability, not a later immersive mode. The first code increment now defines world-space rays, finite transformed Wayland surface planes and conversion from geometric hits to surface-local logical coordinates. Generation-scoped native surface bindings are now assigned to live XDG toplevels and carried in mapped-surface snapshots. Joining these native tokens to Node runtime identities over Hyrx, consuming composed OpenUSD source-to-world transforms as validated SceneFrameMapping data is now supported by the geometry API; production USD snapshot ingestion and transform composition, Workspace-switch/session/renderer integration of the pure camera transition primitive, feeding composed visibility/occlusion/stacking data into the resolver, semantic dispatch and live Wayland input delivery remain open.

**Critical path to first usable ORRERY:** M001 → M002 → M003 → M008 → M004 → M006. M004 can proceed in parallel with M008 after M003 contracts stabilise. Advanced milestones must not block this path. M007 now includes optional spatial acceleration and volumetric content (clouds, smoke and fog); these capabilities are not prerequisites for the first usable desktop. See [ADR-0020](../docs/decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md).

## Governance

A sprint closes only with recorded evidence. A milestone closes only when its integrated acceptance journey passes. Architectural documentation, a compiled scaffold or an unrelated green CI run is not proof of completion. Preserve milestone IDs; change dependencies only through an explicit reviewed plan update.
