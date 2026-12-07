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
- Environment profile/source or Context-policy changes create a new immutable execution plan for create/rebuild.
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
- Invalid or unsupported required Dev Container settings or ORRERY Context policy are rejected/reported.
- Container preparation failure never launches the application directly on the host.
- Portal/proxy/device failure never silently widens host access.
- Required integration failure fails the operation; optional integration follows an explicit degraded policy.
- Tests inspect actual process namespaces/root filesystem after launch and confirm no host fallback.

## Dev Container configuration and conformance

Test Environment profile reference validation, source/revision pinning and reuse across multiple Contexts while verifying Context identity, lifecycle and persistent-data policy remain separate. Publishing a new profile revision must not mutate existing Context selections; explicit adoption creates a new immutable execution-plan revision.

Test standard `devcontainer.json` parsing and semantics using the upstream Dev Container CLI/ecosystem wherever possible. Cover schema/version handling, image/build, workspace folder, mounts, user mapping, container/remote environment, Features, lifecycle hooks, ports, metadata and rebuild behaviour. Test ORRERY extensions separately for namespace/version validation and ensure they do not shadow standard fields.

Verify provenance and reproducibility inputs. Unsupported or policy-denied required fields must be surfaced and rejected; test that they are not silently dropped or reinterpreted. Maintain an explicit supported-feature/conformance matrix for staged implementation.

Test lifecycle operation timeout, cancellation, idempotence/retry and required/optional failure policy. Feature sources and versions require supply-chain validation. Secrets must not appear in logs, diagnostics or ordinary configuration snapshots.

## Persistent data and rebuild

Test that explicitly persistent workspace/home/configuration data survives container rebuild/recreate. Test that disposable container-layer data is reset as declared. Context deletion must enforce the selected data-retention/destruction policy. Backup/restore and interrupted rebuild recovery require deterministic outcomes.

## Launch attribution

Test every LaunchAttempt outcome: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out and unknown. Only verified process membership inside the selected Context container creates an ApplicationInstance. Test single-instance forwarding and D-Bus activation as unattributed when process membership cannot be proven. Surface-to-instance association requires reliable native client/process evidence; otherwise it remains unknown.

## Host integration

Test Wayland connection mediation, XWayland where supported, clipboard, portals/document access, D-Bus, PipeWire playback/capture, notifications, URI handling, GPU/device access and network/port forwarding. Verify granted authority, direct versus mediated access, cross-Context transfer semantics and safe degraded behaviour.

## Workspace and presentation

Test single Workspace assignment per native top-level window, explicit move semantics, Workspace-local frames and default camera views, multi-window ApplicationInstances, mixed-Context Workspaces and absence of duplicate surfaces. Verify Workspace switching produces a continuous camera transition to the destination view without hiding/showing Workspace members, teleporting, mutating Window assignment, or changing Context membership/process/container lifecycle. Verify out-of-frustum Windows remain in the composed scene and can be reached by navigating back. Test transition interruption/supersession from the current interpolated pose, camera orientation interpolation, scene-revision consistency and persistence separation: active navigation and in-flight camera state are transient, while Workspace default views and spatial arrangements remain durable.

## Recovery

Test runtime restart, container runtime outage, Context supervisor/container loss, database outage, UI reconnect, IPC disconnect, snapshot-plus-event reconciliation and compositor fallback. Durable Context definitions and persistent data must be reconciled separately from transient container/PID/surface handles.

## Messaging

Test Hyrx schemas, correlation, acknowledgement, idempotency where required, bounded queues, backpressure and reconnect. Messaging is transport, not authority. Do not assert global ordering or cross-system atomicity unless guaranteed.

## Workloads and performance

Use deterministic fixtures and declared hardware. Exercise multiple Contexts, overlapping Workspaces, many windows, large semantic graphs, multiple outputs, high-frequency focus/geometry and slow storage/IPC. Report p50/p95/p99, hardware, driver, dataset, warm/cold state and method. Targets are hypotheses until validated on a declared reference system.

## CI

Formatting, lint/static analysis, typecheck, unit tests, contract tests, relevant integration tests, dependency/licence review, secret scanning, reproducible build and documentation consistency checks. Add a repository check that rejects known contradictory phrases or ensures all normative Context docs preserve container ownership and fail-closed requirements.

## Presentation geometry and renderer tests

- Given identical immutable scene inputs and policy versions, scene building and resolved geometry are deterministic.
- Layout, clipping, culling, paint order, pointer hit-testing and accessibility bounds agree on the same resolved geometry.
- Hit tests respect clipping, visibility, paint order and interaction policy; stale scene-generation picks are rejected.
- Coordinate conversion tests cover logical/physical output scale, viewport transforms, camera projection and origin rebasing.
- A renderer-independent fake/headless adapter supports deterministic scene inspection and interaction tests without requiring a GPU or live compositor.
- Snapshot/golden tests cover representative scene structures and visual outputs. Prefer structural assertions and bounded image-diff tolerances over brittle exact GPU pixel equality across drivers.
- Node detach/reparent does not invoke final destruction; destroy is idempotent; recursive destruction follows explicit ownership; shared resources survive until final release.
- GPU resource retirement waits for completion of submitted work; partial preparation, cancellation, device loss and renderer teardown do not leak or prematurely free resources.
- Demand-driven scheduling coalesces invalidations, becomes idle after work completes, and continues only while an owned animation/live-update reason remains active.

## Command routing and interaction tests

- The same stable command ID is reachable from keyboard, pointer/gesture, palette and accessible command surfaces where applicable.
- Focus-scoped/global layer activation and priority/tie-breaking are deterministic and tested, including focus ancestry and mode changes.
- Conflicting bindings, disabled commands, fallthrough/consumption and configurable bindings have explicit outcomes.
- Multi-stroke sequences expose pending state and continuations, obey bounds/timeouts, and clear on focus/target/mode changes or layer disposal.
- Target destruction disposes scoped registrations without removing unrelated layers.
- Strategic UI focus, native keyboard focus, selected target, active Workspace and default launch Context remain distinct.
- Preview does not mutate; commit revalidates target/context; cancellation and superseding invocation clean up capture/focus state; success waits for authoritative acknowledgement.
- A deterministic fake input host exercises routing and interaction state machines without a running Wayland compositor. Host integration tests then verify the adapters against real compositor focus/input behaviour.

## Defect severity

Critical: privilege/isolation failure, host fallback, corruption, identity collision, ordinary compositor crash.  
High: lost changes, unrecoverable session, broken core navigation or Context/container lifecycle.  
Medium: incorrect secondary view or recoverable integration issue.  
Low: cosmetic/non-blocking.
