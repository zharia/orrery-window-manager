# Testing and Verification Strategy

Compilation alone never completes a milestone. Test observable contracts and invariants at the lowest owning layer, then exercise boundaries with integration and end-to-end tests.

## Rust compositor

Unit tests for pure policy/state; protocol encoding/decoding; nested/headless Wayland integration; manual DRM/KMS, GPU, multi-output and input matrix; runtime-disconnect and malformed-IPC tests. Instrument frame scheduling, preparation, render and presentation where observable. Verify no blocking IPC/database/domain dependency in input or frame paths.

## TypeScript domain

Unit tests for identity, ontology, relationships, contexts, transformations, metrics and navigation; property-based invariants; package API/IPC contract tests; worker cancellation and stale-result tests.

## Presentation model and renderer adapters

- Deterministic scene snapshots for fixed canonical revisions, policies and seeds.
- Explicit scene-node → presentation ID → canonical entity/representation correspondence; aggregates declare complete membership/coverage.
- Same canonical entity remains selectable across independent views and renderer backends.
- Scene hierarchy/adjacency never mutates or implies canonical semantic relationships.
- Stale asynchronous scene builds, layout results and resource preparation are discarded.
- LOD hysteresis, drill-down completeness, aggregation/omission disclosure and pinned-item retention.
- Visibility distinctions: filtered, outside-region, offscreen, occluded, collapsed, paged-out, loading, unavailable and absent.
- Paging retries/cancellation, bounded concurrency, memory-pressure degradation and no loss of durable user intent.
- GPU resource ownership/disposal, shared-resource lifetime, in-flight submission retirement, renderer teardown and WebGPU device/WebGL context loss.
- Picking/selection latency and correctness at multiple LOD levels; picking resolves via explicit mappings, never renderer object identity.
- 2D/3D equivalence tests for canonical selection and transformation semantics.

## Persistence

Repository contract suite independent of vendor; transaction/revision tests; crash/restart and journal replay; queue ordering/coalescing/backpressure/retry; migration/rollback.

## UI

Component/interaction tests; accessibility; visual regression; rendering/performance at increasing entity counts; browser/WebGPU host matrix. Verify rendering uses prepared state and expensive projection/layout work is outside render callbacks. Test reduced-motion mode for equivalent navigational information.

## Domain, Context execution and spatial coherence

Verify the core ontology distinctions: Context is a persistent logical execution/resource grouping; Environment is functional composition; Workspace is spatial arrangement and interaction. Test that these concepts vary independently without forced lifecycle transitions. A Workspace may present application instances from multiple Contexts; a Context may be represented across multiple Workspaces; an Environment may compose resources from multiple Contexts without merging their execution domains. Applications remain autonomous providers. Analytical information models and visual representations do not become new canonical containers.

Context execution tests MUST cover the normative requirements in [Context and Execution Model](../architecture/CONTEXT_EXECUTION_MODEL.md), including:
- ApplicationInstance receives exactly one Context at launch and retains immutable affinity until termination.
- Switching active Context changes the target for new launches only; existing processes, descendants and permissions do not migrate.
- The same application provider can have separate instances in distinct Contexts, with distinct filesystem views and credentials.
- Workspace presentation across Contexts and across multiple Workspaces does not duplicate processes or mutate Context affinity.
- Explicit resource sharing grants only declared rights and does not expose unrelated Context resources.
- Kernel-boundary tests verify mount namespace construction, Landlock restrictions, namespace/capability/seccomp policy and cgroups v2 resource limits independently.
- cgroups are never accepted as evidence of access control; chroot alone is never accepted as evidence of isolation.
- Unsupported host features, policy compilation errors and denied operations produce explicit outcomes and do not silently weaken required restrictions.
- Child processes, D-Bus activation, single-instance forwarding, browser profiles and helper daemons cannot silently cross Context boundaries.
- Context deactivation, Context shutdown, Workspace switching and application termination are distinct lifecycle operations.
- GUI integration tests exercise Wayland, D-Bus, portals, PipeWire, GPU/render access, notifications and file selection under least-privilege policy where supported.

Navigation changes viewpoint; explicit movement changes persistent Workspace placement. Unrelated window changes do not gratuitously displace focused content. Overview remains navigable at reduced detail. Animation never delays semantic state changes or command acknowledgement; newer intent supersedes older transitions.

Run Spatial Continuity Test Strategy. Required invariants include stable identity across representations and output changes, explicit entity correspondence, context/provenance continuity, deterministic placement for unchanged inputs, pinned-anchor preservation, bounded displacement, lossy-projection disclosure and stale-result rejection.

## Configuration and extension boundaries

Configuration tests cover precedence, defaults, schema validation, atomic activation, invalid reload rollback, migration, unsupported versions and secret redaction. Extension contract tests cover manifest validation, API compatibility, capability denial, timeouts, resource limits, provider provenance and failure isolation. These tests do not imply that a plugin runtime has been selected or implemented.

## Messaging and recovery

Test Hyrx message schemas, correlation, acknowledgement, idempotency, bounded queues, backpressure, reconnect and snapshot-plus-event reconciliation. Verify that messaging is transport rather than authority, and that broker/runtime failure does not disable basic compositor operation. Do not assert global ordering or cross-system atomicity unless the implementation contract guarantees it.

## System

End-to-end UI/runtime/compositor/storage journeys; restart/reconnect; multi-monitor and Wayland/XWayland; session restoration; degraded mode; output hotplug/fractional scaling/rotation/resolution; navigation interrupted by newer navigation; database/runtime/UI failure isolation.

## Mathematical/model invariants

Identity stable across representations; coordinate round trips within tolerance; restriction preserves valid information; compatible sections glue and incompatible ones conflict; composition respects contracts; lossy projection leaves source unchanged; conformal maps preserve local angles within tolerance; quasiconformal distortion bounded; geodesics satisfy declared metric; navigation does not move persistent entities; coalescing preserves intended state and never drops domain events; revisions monotonic and durable revision never exceeds committed revision.

Do not assert formal sheaf, fibre-bundle or metric properties until structures are defined.

## Workloads

100/500/1,000 windows; 10k/100k relationships; multiple overlapping Contexts and Workspaces; application instances shared across Workspace presentations; multiple projections; high-frequency focus/geometry; slow DB/IPC; multiple outputs with mixed scale/refresh. Include multiple instances of the same provider under distinct Context policies and realistic process trees. Renderer tests also use 500/2,000/10,000 presentation nodes, varying edge density, labels, transparency, instancing, multi-view and page churn. Report p50/p95/p99, hardware, driver, dataset, warm/cold state, output configuration, host/backend and method. Record CPU/GPU memory, draw calls, GPU timings where supported, selection latency, page-in/out and resource counts.

Initial hypotheses: directional resolution <10 ms; common spatial lookup <5 ms; semantic lookup <10 ms; local IPC round trip <5 ms nominal; strategic view target 60 FPS on declared reference hardware. These are targets, not guarantees. Renderer targets must be validated against a declared reference machine/workload before becoming release gates.

## Determinism and fixtures

Use deterministic fixed-seed synthetic fixtures; include malformed ontology, contradictory/uncertain evidence, dense/disconnected graphs and overlapping contexts. Never commit personal data. For layout/continuity tests, record algorithm version, seed, constraints and coordinate-frame definitions.

## CI gates

Formatting, lint/static analysis, typecheck, unit, contract, relevant integration, dependency/licence review, secret scanning, reproducible build and docs checks. Visual tests run in a pinned, documented environment; avoid brittle pixel-only assertions where model invariants are the actual requirement.

## Defect severity

Critical: corruption, identity collision, privilege failure and ordinary compositor crash. High: lost changes, unrecoverable session, broken core navigation. Medium: incorrect secondary view/recoverable integration issue. Low: cosmetic/non-blocking. Every defect records reproduction, expected/actual, versions, evidence and regression test.
## Host capability integration verification

Host capability integration tests MUST verify the requirements in [Context Integration and Host Capability Model](../architecture/CONTEXT_INTEGRATION_MODEL.md), including:

- Declarative Context schema validation, migration, unknown-field handling, last-known-good rollback and immutable policy revisions.
- Requested, approved, effective and enforced capability states remain distinct; UI or broker state alone is not proof of native enforcement.
- Per-Context Wayland client attribution; ordinary surface presentation is distinct from screencopy, screencast, virtual input, output management and data-control privileges.
- Clipboard ownership, MIME negotiation, asynchronous/lazy transfer, large payloads, owner exit, intra-Context use, host clipboard policy and explicit cross-Context transfer/denial.
- File chooser/document portal grants are scoped; stale grants and path escape are rejected; portal failure never falls back to unrestricted host paths.
- PipeWire playback, microphone capture and camera/video access are separately governed.
- Notifications and URI activation preserve originating Context and cannot silently route to another Context's single-instance application.
- Port forwarding defaults to loopback, handles collisions and cleanup, and rejects LAN/public exposure without explicit policy.
- SSH/GPG agent forwarding does not expose credential files or unrestricted session D-Bus.
- GPU/device policy is tested on target hardware; broad device-tree exposure is not assumed safe.
- Broker, portal, PipeWire and network-adapter failure/restart do not silently broaden access; revocation behaviour matches the actual mechanism.
- Workspace co-presentation and Context sharing across Workspaces never broaden host capability grants.

Maintain a compatibility matrix for kernel/Landlock ABI, compositor protocols, XDG portal backend, PipeWire/session manager, GPU driver and systemd support. Verify policy at native enforcement boundaries; policy-unit tests alone are insufficient.
