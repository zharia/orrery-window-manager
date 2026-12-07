# M004 — Workspace, Spatial Model and Navigation

- Status: In progress — S004-01 OpenUSD foundation
- Dependencies: M001, M002, M003
- Objective: Implement canonical Workspace/window assignment and deterministic spatial navigation independently of Context execution.
- Sprint count: 3

Detailed sprint goals, work items and exit criteria: [Canonical M004 plan](../DELIVERY_PLAN.md#m004--workspace-spatial-model-and-navigation).

Scope: Workspace/window state; canonical OpenUSD stage and layer composition; stable ID correspondence; explicit coordinate frames; regions/anchors; deterministic layout; navigation/focus/history/bookmarks; revisioned scene projections.

Non-goals: hyperbolic/conformal prerequisite; scene hierarchy as semantic containment; multi-Workspace window cloning.


## Current implementation

S004-01 now has a Node-owned in-memory Workspace registry, a transport-neutral TypeScript scene contract and an evaluation-only OpenUSD Python stage adapter. The spike verifies stage metadata, layer strength, stable identity across prim reparenting, durable Workspace persistence, transient runtime/session exclusion, revisioned edits and a shared Python/TypeScript snapshot fixture. A revisioned mutation dispatcher now reflects an already-authorised Node Workspace move into the runtime layer while preserving stable Window, Context and surface-binding identities and world-space placement. Duplicate Window and surface-binding identities reject transactionally. Window Context attribution is optional until process membership is reliably known; projections omit the reference rather than fabricating a Context. The typed mutation dispatcher supports Workspace/Window upsert, Workspace-move projection and presentation removal with per-layer ownership checks; Workspace deletion is rejected while windows remain assigned or stronger layers still own opinions; when removing the final Workspace, empty runtime parent opinions and the durable Workspace prim are changed under one multi-layer rollback boundary. The snapshot contract now requires explicit per-owner frame calibration mappings and validates affine scale and invertibility. The evaluation suite now passes 24 tests.

This does not complete S004-01. Node remains the authority for the actual Workspace move; the production scene-service process/binding, Node event integration, live per-output calibration generation from Smithay output topology and end-to-end tests remain outstanding. The transport contract for explicit frame calibration is defined and software-validated. The Node registry separates domain revision from navigation revision: moving a Window changes only its Workspace assignment, while switching Workspace changes only the active navigation target. It has stable presentation-ID correspondence, a bounded 4,096-event revision journal with gap detection, and a pure mapper from all accepted Workspace/Window lifecycle events to typed scene mutations using a separate scene revision. It remains in-memory and is not yet wired into the Runtime composition root or OpenUSD transport. The pure projection mapper now covers Workspace create/remove, Window register/unregister and accepted Window moves. Window registration requires a stable Context ID and opaque surface-binding ID. It supplies a separate scene revision rather than conflating the Node domain clock with the USD stage clock. Delivery and acknowledgement are not wired. See [OpenUSD service architecture](../../docs/architecture/OPENUSD_SCENE_SERVICE.md), [prim schema](../../docs/architecture/OPENUSD_PRIM_SCHEMA.md) and [sprint evidence](../tracking/SPRINT_STATUS.md).


The OpenUSD mutation set and multi-layer rollback are verified by stage CI [47831496795](https://github.com/zharia/orrery-window-manager/actions/runs/47831496795) (24 tests); core CI [47831496885](https://github.com/zharia/orrery-window-manager/actions/runs/47831496885) passed both Rust and TypeScript jobs. The Node registry and journal are separate domain work; journal verification is pending CI [47833189982](https://github.com/zharia/orrery-window-manager/actions/runs/47833189982).


The Node Workspace registry, event journal and projection mapper passed CI [47833189982](https://github.com/zharia/orrery-window-manager/actions/runs/47833189982), including 27 runtime tests. The OpenUSD evaluation adapter's initial mutation set and multi-layer rollback passed [47831496795](https://github.com/zharia/orrery-window-manager/actions/runs/47831496795) with 24 tests; core Rust/TypeScript CI passed [47831496885](https://github.com/zharia/orrery-window-manager/actions/runs/47831496885).


The event journal and projection batch planner passed core CI [47834154049](https://github.com/zharia/orrery-window-manager/actions/runs/47834154049): 30 runtime tests, 30 contract tests, 22 ontology tests, and Rust format/Clippy/tests. The Python OpenUSD stage adapter passed 25 tests in [47833884217](https://github.com/zharia/orrery-window-manager/actions/runs/47833884217).
