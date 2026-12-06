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

## Earlier history

- Initial governance policy and candidate vocabulary were established before a canonical machine-readable registry existed.

Each entry records date, term IDs, change type, rationale, compatibility impact, migration and approving architectural decisions.
