# Testing Strategy

## Principles

Test domain invariants, actual process ownership, failure semantics and complete user journeys. Do not confuse process grouping with security isolation.

## Ontology and lifecycle

- Every confirmed ApplicationInstance has exactly one immutable Context association.
- Applications launched into one Context descend from its Context Supervisor and share its process population/cgroup.
- Different Contexts have distinct supervisors and cgroups.
- Active Context changes the default target for future launches only.
- Workspace switching/placement never migrates processes or changes Context policy.
- Every managed top-level window has exactly one Workspace assignment.
- Explicit window movement changes Workspace assignment without changing Context membership.
- Environment profile changes create new revisions/snapshots and do not mutate running processes.
- Context definitions persist independently of supervisor/process lifetime.

## Context supervision

Test supervisor startup/restart/shutdown, descendant tracking, process-tree termination, child spawning, daemonisation behaviour, cgroup membership, optional resource limits, systemd user-service availability and explicit unsupported-host failure. Verify a child launched from a Context inherits the expected Environment snapshot.

The initial architecture shares host UID and all host namespaces. Tests must verify this declared behaviour and ensure documentation/UI does not describe Contexts as sandboxes. Do not write tests purporting to prove security isolation from cgroups.

## Environment configuration

Test schema validation, version migration, one-profile-per-Context, deterministic resolution, snapshot provenance, invalid configuration rejection, last-known-good activation and secret redaction. Shared configuration directories are read-only by default; writable semantics require explicit tests.

## Launch attribution

Test every LaunchAttempt outcome: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out and unknown. Only verified process membership under the selected Context Supervisor/cgroup creates an ApplicationInstance. Test single-instance forwarding and D-Bus activation as unattributed when process membership cannot be proven. Surface-to-instance association requires reliable native client/process evidence; otherwise it remains unknown.

## Workspace and presentation

Test single Workspace assignment per native top-level window, explicit move semantics, hide/show on Workspace switching, multi-window ApplicationInstances, mixed-Context Workspaces and absence of duplicate surfaces. Verify Workspace operations do not mutate Context membership or process lifecycle.

## Integration and recovery

Test Wayland, XWayland where supported, clipboard, portals, D-Bus, PipeWire, notifications, URI handling and GPU integration as ordinary desktop integration. Verify degraded behaviour without introducing a capability registry.

Test runtime restart, supervisor loss, database outage, UI reconnect, IPC disconnect, snapshot-plus-event reconciliation and compositor fallback.

## Messaging

Test Hyrx schemas, correlation, acknowledgement, idempotency where required, bounded queues, backpressure and reconnect. Messaging is transport, not authority. Do not assert global ordering or cross-system atomicity unless guaranteed.

## Workloads and performance

Use deterministic fixtures and declared hardware. Exercise multiple Contexts, overlapping Workspaces, many windows, large semantic graphs, multiple outputs, high-frequency focus/geometry and slow storage/IPC. Report p50/p95/p99, hardware, driver, dataset, warm/cold state and method. Targets are hypotheses until validated on a declared reference system.

## CI

Formatting, lint/static analysis, typecheck, unit tests, contract tests, relevant integration tests, dependency/licence review, secret scanning, reproducible build and documentation checks.

## Defect severity

Critical: corruption, identity collision, privilege failure, ordinary compositor crash.  
High: lost changes, unrecoverable session, broken core navigation or Context supervision.  
Medium: incorrect secondary view or recoverable integration issue.  
Low: cosmetic/non-blocking.
