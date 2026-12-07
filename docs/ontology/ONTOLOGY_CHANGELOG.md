# Ontology Changelog

## 2026-12-06 — Ontology 1.0.0

- **Added:** `orrery:entity/context`, defining Context as a persistent containerised execution-environment owner; corrected the obsolete logical-grouping definition.
- **Added:** `orrery:entity/environment-profile`, `orrery:entity/workspace`, `orrery:entity/launch-attempt`, `orrery:entity/application-instance`, `orrery:entity/window` and `orrery:entity/display-output`.
- **Added:** `orrery:role/desktop-component` as a presentation role rather than a universal domain entity.
- **Added:** `orrery:protocol/wayland-surface`, `orrery:infrastructure/hyrx-broker` and `orrery:infrastructure/context-gateway`.
- **Added:** typed relationship definitions for profile adoption, verified Context membership, Workspace presentation, Window attribution, surface realisation and geometric adjacency.
- **Added:** global invariants separating execution, spatial presentation, native protocol objects, semantic identity and derived representations.
- **Changed:** governance now distinguishes entities, protocol objects, presentation roles and infrastructure; removes the obsolete Resource/Capability-centric Context definition.
- **Rationale:** align the ontology with accepted Context/Workspace semantics, the compositor-owned desktop component model and hierarchical Hyrx topology.
- **Compatibility:** documentation and vocabulary correction only. No persisted schema or runtime implementation is claimed; no data migration is required at this stage.
- **Approving architecture:** Context Execution Model; ADR-0009; ADR-0011; ADR-0014; ADR-0015.

## 2026-12-07 — Workspace spatial semantics (1.0.1)

- **Changed:** `orrery:entity/workspace` now denotes a spatial work area in the shared 3D world with a spatial frame and a defined default view.
- **Added invariants:** Workspace navigation is continuous camera movement between default views; it does not replace the scene, hide/show Workspace members, change Window assignment or alter execution state.
- **Clarified:** Window movement is a separate explicit assignment operation; camera/view state is presentation state, not domain membership or authorization.
- **Compatibility:** Semantic refinement of the accepted Workspace term. Existing Workspace and Window identifiers/relationships remain unchanged. Runtime scene/view contracts and migration are still pending.
- **Approving architecture:** ADR-0019.

## Earlier history

- Initial governance policy and candidate vocabulary were established before a canonical machine-readable registry existed.

## 2026-12-06 — Validation tooling

- **Added:** JSON Schema 2020-12 structural contract at `packages/ontology/ontology.schema.json`.
- **Added:** dependency-free Node.js registry validator and positive/negative conformance tests in `packages/ontology`.
- **Added:** workspace integration so root recursive build, typecheck and test commands include ontology validation.
- **Scope:** tooling addition only; no ontology term semantics or persisted domain schema changed.
- **Evidence:** GitHub Actions CI run [47705511236](https://github.com/zharia/orrery-window-manager/actions/runs/47705511236) was pending when this entry was written.

Each entry records date, term IDs, change type, rationale, compatibility impact, migration and approving architectural decisions.
