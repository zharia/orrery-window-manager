# Testing Strategy

## Principles

Test domain invariants, native enforcement boundaries, failure semantics and complete user journeys. Do not confuse policy declarations with effective kernel behaviour.

## Ontology and lifecycle

- Every ApplicationInstance has exactly one Context association.
- Association remains immutable for the instance lifetime.
- Applications launched into one Context share its execution domain.
- Different Contexts remain distinct under the documented namespace topology.
- Active Context changes the default target for future launches only.
- Workspace switching/placement never migrates processes or changes Context policy.
- Workspace may present instances from multiple Contexts.
- Environment profile changes create new revisions/snapshots and do not mutate running processes.
- Context definitions persist independently of process lifetime.

## Environment configuration

Test schema validation, version migration, one-profile-per-Context baseline, deterministic resolution, snapshot provenance, invalid configuration rejection, last-known-good activation and secret redaction. Shared configuration directories are read-only by default; writable semantics require explicit tests.

If multi-profile composition is introduced, test ordered precedence, collisions, directory merge semantics and deterministic output. Do not test inheritance until explicitly adopted.

## Context execution and security

Test actual Linux enforcement boundaries on supported hosts: namespace topology and Context separation; filesystem visibility/write boundaries; process-tree/supervision behaviour; network separation if implemented; Landlock/seccomp/capability policy where used; cgroups accounting separately from access control; fail-closed behaviour for required unsupported mechanisms. Do not treat cgroups as access control or chroot as sufficient isolation evidence.

Maintain a compatibility matrix for kernel, Landlock ABI, compositor, portals, session manager and drivers.

## Launch attribution

Test successful hand-off, failure, timeout, unknown/unverified attribution and app-specific single-instance behaviour. ORRERY must not claim a new process or Context association when it cannot establish one. Do not create a universal compatibility matrix for all applications.

## Workspace and presentation

Test window placement ownership, stable placement under unrelated changes, navigation vs movement, output hotplug/scaling/rotation, revision consistency and stale-result rejection. Verify Workspace operations do not mutate Context membership.

## Integration and recovery

Test Wayland, XWayland where supported, clipboard, portals, D-Bus, PipeWire, notifications, URI handling and GPU integration as ordinary desktop integration. Verify degraded behaviour without introducing a capability registry.

Test runtime restart, database outage, UI reconnect, IPC disconnect, snapshot-plus-event reconciliation and compositor fallback.

## Messaging

Test Hyrx schemas, correlation, acknowledgement, idempotency where required, bounded queues, backpressure and reconnect. Messaging is transport, not authority. Do not assert global ordering or cross-system atomicity unless guaranteed.

## Workloads and performance

Use deterministic fixtures and declared hardware. Exercise multiple Contexts, overlapping Workspaces, many windows, large semantic graphs, multiple outputs, high-frequency focus/geometry and slow storage/IPC. Report p50/p95/p99, hardware, driver, dataset, warm/cold state and method.

Targets are hypotheses until validated on a declared reference system.

## CI

Formatting, lint/static analysis, typecheck, unit tests, contract tests, relevant integration tests, dependency/licence review, secret scanning, reproducible build and documentation checks.

## Defect severity

Critical: corruption, identity collision, privilege failure, ordinary compositor crash.  
High: lost changes, unrecoverable session, broken core navigation or Context boundary.  
Medium: incorrect secondary view or recoverable integration issue.  
Low: cosmetic/non-blocking.
