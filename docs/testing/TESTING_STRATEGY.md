# Testing Strategy

## Principles

Test domain invariants, actual kernel/runtime enforcement, failure semantics and complete user journeys. A successful container API call or a configuration flag is not proof that isolation is enforced. Process grouping is not a substitute for container isolation.

## Ontology and lifecycle

- Every Context owns a containerised execution environment.
- Applications launched into one Context execute inside its container.
- Different Contexts have distinct container execution domains by default.
- Active Context changes the default target for future launches only.
- Workspace switching/placement never migrates processes or changes Context/container lifecycle.
- Every managed top-level window has exactly one Workspace assignment.
- Explicit window movement changes Workspace assignment without changing Context membership.
- Environment profile changes create new immutable specifications for create/rebuild.
- Container recreation preserves Context identity and explicitly persistent data.
- Disposable container state and persistent Context data have distinct lifecycle semantics.

## Container isolation and enforcement

On each supported host/runtime combination, test actual—not merely configured—properties:

- User namespace and UID/GID mapping.
- Mount namespace and root filesystem visibility.
- PID namespace and process visibility.
- IPC and UTS namespace separation.
- Network namespace/policy and port-forwarding behaviour.
- cgroup membership and CPU/memory/PID limits.
- Reduced Linux capabilities.
- seccomp policy and available LSM enforcement.
- Explicit mounts, read-only/writable behaviour and persistent volume lifecycle.
- Container shutdown, restart, rebuild and process attribution.

Run at least two simultaneous Contexts and attempt cross-Context access to files, processes, IPC and network resources according to the declared threat model. Verify that host paths, session sockets and devices are absent unless explicitly granted.

A supervisor, systemd scope or cgroup alone does not prove isolation. Do not write tests that label cgroup separation as a security boundary.

## Fail-closed behaviour

- Missing container runtime prevents Context launch.
- Missing required namespaces/filesystem isolation/security controls prevents launch.
- Invalid or unsupported required Environment fields are rejected/reported.
- Container preparation failure never launches the application directly on the host.
- Portal/proxy/device failure never silently widens host access.
- Required integration failure fails the operation; optional integration follows an explicit degraded policy.
- Tests inspect actual process namespaces/root filesystem after launch and confirm no host fallback.

## Dev Container-informed configuration

Test Environment schema validation, version migration, deterministic resolution, build inputs, workspace folder, mounts, user mapping, environment variables, secret references, features/provisioning, lifecycle hooks, ports and unsupported-field handling. Verify provenance and reproducibility inputs.

Test lifecycle operation timeout, cancellation, idempotence/retry and required/optional failure policy. Feature sources and versions require supply-chain validation. Secrets must not appear in logs, diagnostics or ordinary configuration snapshots.

## Persistent data and rebuild

Test that explicitly persistent workspace/home/configuration data survives container rebuild/recreate. Test that disposable container-layer data is reset as declared. Context deletion must enforce the selected data-retention/destruction policy. Backup/restore and interrupted rebuild recovery require deterministic outcomes.

## Launch attribution

Test every LaunchAttempt outcome: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out and unknown. Only verified process membership inside the selected Context container creates an ApplicationInstance. Test single-instance forwarding and D-Bus activation as unattributed when process membership cannot be proven. Surface-to-instance association requires reliable native client/process evidence; otherwise it remains unknown.

## Host integration

Test Wayland connection mediation, XWayland where supported, clipboard, portals/document access, D-Bus, PipeWire playback/capture, notifications, URI handling, GPU/device access and network/port forwarding. Verify granted authority, direct versus mediated access, cross-Context transfer semantics and safe degraded behaviour.

## Workspace and presentation

Test single Workspace assignment per native top-level window, explicit move semantics, hide/show on Workspace switching, multi-window ApplicationInstances, mixed-Context Workspaces and absence of duplicate surfaces. Verify Workspace operations do not mutate Context membership or process/container lifecycle.

## Recovery

Test runtime restart, container runtime outage, Context supervisor/container loss, database outage, UI reconnect, IPC disconnect, snapshot-plus-event reconciliation and compositor fallback. Durable Context definitions and persistent data must be reconciled separately from transient container/PID/surface handles.

## Messaging

Test Hyrx schemas, correlation, acknowledgement, idempotency where required, bounded queues, backpressure and reconnect. Messaging is transport, not authority. Do not assert global ordering or cross-system atomicity unless guaranteed.

## Workloads and performance

Use deterministic fixtures and declared hardware. Exercise multiple Contexts, overlapping Workspaces, many windows, large semantic graphs, multiple outputs, high-frequency focus/geometry and slow storage/IPC. Report p50/p95/p99, hardware, driver, dataset, warm/cold state and method. Targets are hypotheses until validated on a declared reference system.

## CI

Formatting, lint/static analysis, typecheck, unit tests, contract tests, relevant integration tests, dependency/licence review, secret scanning, reproducible build and documentation consistency checks. Add a repository check that rejects known contradictory phrases or ensures all normative Context docs preserve container ownership and fail-closed requirements.

## Defect severity

Critical: privilege/isolation failure, host fallback, corruption, identity collision, ordinary compositor crash.  
High: lost changes, unrecoverable session, broken core navigation or Context/container lifecycle.  
Medium: incorrect secondary view or recoverable integration issue.  
Low: cosmetic/non-blocking.
