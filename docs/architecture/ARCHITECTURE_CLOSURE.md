# Architecture Closure and Decision Register

**Status:** Normative decisions; no unresolved foundational ontology questions remain.

## Settled domain model

- **Context** is a persistent, named execution/lifecycle domain shared by the applications launched into it.
- Applications launched into one Context inherit that Context's Environment snapshot and are supervised as one process population.
- Each confirmed **ApplicationInstance** belongs to exactly one Context for its lifetime.
- Active Context changes the default target for future launches only; it never migrates running processes.
- **Environment** is a reusable configuration profile: variables and optional shared configuration directories. It is not an execution domain.
- Environment changes create new revisions and launch snapshots; running processes retain their launch-time configuration.
- **Workspace** is spatial presentation/navigation, independent of execution policy.
- Each native top-level window belongs to exactly one Workspace at a time. Moving it is an explicit presentation operation; switching Workspaces never clones or migrates it.
- Application-specific launch contracts are not generalised by ORRERY.
- General Resources ontology, application capabilities and Host Capability Broker are dropped.
- Dev Container is a reference, not a compatibility promise or implementation dependency.

## Accepted configuration defaults

- Context definitions persist across reboot; process populations do not.
- One Environment reference per Context in the initial implementation.
- Environment inheritance and composition are deferred.
- Shared configuration directories are read-only by default.
- Secrets are separate from ordinary Environment configuration and must be redacted.
- Lifecycle hooks and reusable provisioning packages are deferred.
- A configuration edit affects future launches; applying it to running applications requires explicit restart/recreation.

## Context execution boundary: operational, not security isolation

The simplest viable implementation is a **Context Supervisor** managed as a systemd user service/scope, with one long-lived supervisor and one process population per Context.

- The supervisor launches applications as descendants, supplying the resolved Environment snapshot.
- The Context process population is grouped under its Context-owned cgroup/supervision unit.
- Processes launched into the same Context share the supervisor's execution lineage, inherited configuration and lifecycle boundary.
- Different Contexts have separate supervisors, process populations and cgroups.
- Use cgroups v2 for lifecycle/resource accounting and optional CPU/memory/PID limits, not as an access-control boundary.

**Initial namespace policy:** do not create per-Context user, mount, PID, network, IPC or UTS namespaces. Contexts share the logged-in user's identity and host namespaces. They also share the host filesystem view, network, D-Bus/session bus, Wayland compositor, PipeWire, clipboard, GPU and ordinary desktop services. Environment-declared configuration directories are read-only inputs by default.

Therefore, a Context is an operational execution/lifecycle boundary, **not a security sandbox or hostile-code isolation boundary**. Applications in different Contexts run with the user's authority and can generally access the same host resources. Do not advertise stronger isolation. If security isolation becomes a requirement, it is a separate future architecture decision requiring a threat model and native-boundary tests; do not smuggle it into the initial Context implementation.

If systemd user services/scopes or cgroups v2 are unavailable, ORRERY may use a documented direct-supervisor fallback only if it can still guarantee process ownership and shutdown semantics. Otherwise Context-managed launch fails clearly. Never silently claim resource limits or supervision that the host cannot enforce.

## Workspace cardinality

- Every managed native top-level window has exactly one Workspace assignment at a time.
- A window is not duplicated or simultaneously visible as independent copies in several Workspaces.
- Moving a window changes only its Workspace presentation assignment, not its ApplicationInstance or Context.
- One ApplicationInstance may own multiple native windows; each window has its own single Workspace assignment.
- A Context may therefore be represented in several Workspaces through different windows or ApplicationInstances.
- Workspace switching changes visibility/active presentation only. It does not stop, suspend, migrate or reconfigure processes.

## Launch attribution contract

Separate a **LaunchAttempt** from a confirmed **ApplicationInstance**.

A LaunchAttempt records request identity, selected application, target Context, Environment revision, timestamps and outcome. Use these outcomes:

- `requested`: request accepted for processing.
- `handed_off`: invocation was handed to the selected application/desktop integration, but process membership is not yet confirmed.
- `confirmed`: a process is observed under the target Context supervisor/cgroup; create/associate an ApplicationInstance.
- `delegated_unattributed`: activation was forwarded to an existing or externally managed process and Context membership cannot be established.
- `failed`: invocation or Context preparation failed.
- `timed_out`: confirmation did not arrive within the bounded launch window.
- `unknown`: available evidence cannot establish the result.

Only `confirmed` creates a Context-bound ApplicationInstance. A delegated, timed-out or unknown attempt remains a LaunchAttempt and MUST NOT be represented as a confirmed Context-bound instance. A later observation may reconcile an attempt only when evidence proves process membership. Window-to-instance association likewise requires reliable native client/process attribution; otherwise leave it unknown.

ORRERY does not solve app-specific single-instance, D-Bus activation or forwarding semantics. It reports what it can prove, without compatibility shims.

## First end-to-end journey

1. Create/select a persistent Context.
2. Associate its single Environment profile and resolve a snapshot.
3. Activate the Context as the default launch target.
4. Launch an application through its Context Supervisor.
5. Confirm the process belongs to the Context process population before creating an ApplicationInstance.
6. Present its window in exactly one Workspace.
7. Switch Workspaces; the process remains running and the window retains its Workspace assignment.
8. Select a second Context and launch another application.
9. Verify distinct supervisors/cgroups and unchanged first-application Context affinity.
10. Verify that no security-sandbox claim is made.

## Deferred, not ambiguous

Security isolation, per-Context namespaces, multi-Environment composition, inheritance, secrets-provider integration, lifecycle hooks, session restoration, window cloning and universal application launch compatibility are explicitly deferred. Reopen only in response to a concrete user journey and a written threat/complexity assessment.

## Change control

A change to a settled invariant requires an ADR, affected-document update, migration impact and tests. Implementation convenience alone is not grounds to alter the ontology.
