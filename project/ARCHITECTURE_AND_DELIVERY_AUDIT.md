# ORRERY Architecture and Delivery Plan Audit

- Audit date: 2026-12-07
- Scope: repository structure, normative architecture, ontology/contracts, executable scaffolding, milestones, sprints, tracking and CI.
- Outcome: delivery sequence and sprint inventory restructured. The plan is not evidence of implementation.

## Executive assessment

ORRERY has a substantial architectural specification but remains predominantly a scaffold, not an operational desktop. The most substantive implemented domain foundations are the ontology registry/tooling and semantic-record envelope.

## Repository evidence

| Area | Observed state | Consequence |
|---|---|---|
| Rust compositor | Smithay dependency and opt-in DRM/GBM/libseat preflight; normal execution explicitly says interactive Wayland operation is not wired | M001 must deliver the compositor, not count preflight as delivery |
| Node runtime | Start/stop scaffold; no full domain services, container orchestration or IPC server | M002 must deliver executable runtime and transport |
| Contracts | Command/event envelope, ontology-derived IDs/cardinalities and structural record envelope exist | Extend current contracts; do not recreate them |
| Ontology | Canonical JSON, schema, validator, generated declarations, governance and tests exist | S003-01 is complete; graph validation remains |
| Context execution | Architecture specified; no runtime adapter, supervisor or process attribution implementation evidenced | Container execution/fail-closed isolation is early critical-path work |
| Hyrx | Hierarchical topology and gateway policy specified; no ORRERY runtime integration evidenced | Separate capability proof, global plane, gateway and lifecycle integration |
| Workspace/spatial | Architecture and package placeholders; no durable Workspace/window state or navigation implementation | Implement canonical state before renderer |
| Strategic UI | React package scaffold/docs; no complete strategic interface/renderer slice evidenced | Build after runtime, Context and Workspace vertical slices |
| Terminal | Hosting architecture and emulator-adoption decision; no host adapter/native terminal surface evidenced | Make emulator feasibility and PTY/surface integration explicit |
| Persistence | Package boundary documented; no selected backend/repository/recovery implementation evidenced | Minimum durable Context registry precedes container lifecycle; general recovery follows |
| Testing | CI and package tests for current scaffold/ontology/contracts | Add subsystem, isolation, failure and end-to-end evidence |

## Planning defects corrected

1. M001 sprint breakdown conflicted with its sprint file; M006/M008 counts disagreed with tracking.
2. Ontology implementation was reported wholly Planned despite registry/tooling and record-envelope delivery.
3. Strategic UI was sequenced before Context container execution, despite isolation being foundational.
4. Hyrx capability verification, gateway forwarding and failure isolation were not decomposed sufficiently.
5. Terminal hosting lacked a delivery sprint.
6. The first two-Context user journey was not consistently the central integration gate.
7. Some plans retained obsolete ontology terms and ambiguous React/compositor ownership.
8. M011 was the only persistence workstream, without an explicit minimum durable Context registry before M008.

## Planning decisions

- Preserve M001–M012 identifiers.
- Keep Context / Environment profile / Workspace semantics and all settled ownership boundaries.
- Deliver a usable vertical slice before advanced geometry, interpolation and temporal projections.
- Pull Context execution, Dev Container resolution, process attribution and two-Context isolation ahead of the strategic interface.
- M002 proves Hyrx capabilities/topology; M008 binds Context brokers/gateways to lifecycle and policy.
- M008 introduces only minimum durable Context registry through a repository port; M011 generalises durability, journal/outbox, recovery and backup.
- M006 explicitly delivers terminal-host feasibility and PTY/native-surface integration; ORRERY does not implement terminal emulation.
- The scene graph remains a derived presentation projection; Smithay owns native surfaces and compositor presentation; React is optional client UI.
- Every sprint has observable exit criteria; architecture prose or a green unrelated CI run is not completion.

## Critical path

M001 → M002 → M003 → M008 → M004 → M006. M004 can proceed in parallel with M008 after M003 contracts stabilise. M005/M007/M009/M010 cannot block the first usable desktop.

## Non-goals retained

No bespoke terminal emulator; no replacement of conventional desktop utilities where integration suffices; no generic application capability registry or Host Capability Broker; no per-app containers; no automatic process migration; no multi-Workspace window cloning; no VM-equivalence/kernel-compromise claim; no Hyrx as canonical state; no scene graph as ontology.
