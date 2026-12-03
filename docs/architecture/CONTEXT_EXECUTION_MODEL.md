# Context Execution Model

**Status:** Normative architectural baseline  
**Scope:** Context identity, shared execution, ApplicationInstance affinity, Environment application and Workspace independence.

Normative terms MUST, MUST NOT, SHOULD and MAY are requirements.

## 1. Core ontology

### Context

A **Context** is a persistent, named and identifiable execution domain. It defines the shared execution environment and execution policy for the applications launched into it.

The selected baseline is **Model A — shared Context execution domain**:

- Applications launched into the same Context join that Context's shared execution domain.
- Applications launched into different Contexts belong to different execution domains.
- An ApplicationInstance belongs to exactly one Context for its lifetime.
- Context membership is not inferred from the focused window or current Workspace.
- Switching the active Context changes the default target for subsequent launches. It does not migrate, re-parent or silently reconfigure running applications.

A Context is a durable definition, not a claim that its processes survive reboot. The Context definition persists; its running process population is transient. Session restoration may later offer an explicit policy for reconstructing an application set.

### Environment

An **Environment** is a reusable configuration profile. It is not an execution domain, application grouping, service composition or resource ontology.

An Environment may contain:
- Environment-variable assignments.
- References to secret material held by a separate secret mechanism.
- Optional shared configuration directories containing files.

An Environment may be referenced by more than one Context. Applying it to a Context resolves a configuration snapshot. A change to an Environment creates a new revision/snapshot; it MUST NOT silently mutate the environment of already-running processes.

### Workspace

A **Workspace** is a spatial presentation and navigation domain. It owns or derives window placement, layout and presentation state. Workspace membership does not determine execution policy, process identity or Environment configuration.

A Workspace may present ApplicationInstances from multiple Contexts. A Context may be represented in multiple Workspaces. Workspace changes do not move processes between Contexts.

### ApplicationInstance

An **ApplicationInstance** is one invocation of an application. It has:
- A stable ORRERY instance identity.
- Exactly one Context association for its lifetime.
- A launch record sufficient to report the selected Context and outcome.
- Runtime process/surface associations where these can be established reliably.

Window identity and presentation placement are distinct from the ApplicationInstance's execution identity.

## 2. Invariants

1. Every managed ApplicationInstance is associated with exactly one Context.
2. That association is immutable for the instance lifetime.
3. Applications launched into one Context share that Context's execution domain.
4. Separate Contexts have separate execution domains.
5. Active Context selection affects future launch defaults only.
6. Workspace membership and placement never change Context membership.
7. Environment configuration is resolved to an explicit revision/snapshot.
8. A running process retains the environment supplied at its launch; configuration changes affect later launches unless an explicit restart/recreation occurs.
9. ORRERY does not claim a process belongs to a Context merely because a launch request was issued. Attribution and outcome must be reported honestly.
10. The compositor remains capable of basic desktop operation without the Node runtime.

## 3. Context execution policy

The Context Execution Manager is a logical module inside the Node runtime. It owns Context lifecycle orchestration and translates a Context's declared execution policy into Linux-native mechanisms.

It is not a separate ontology object or necessarily a separate daemon.

The chosen Context model does not imply that every Linux namespace must be shared or that all host integration is solved. The precise namespace topology is a host-security and implementation decision that must be explicitly specified and tested.

Potential Linux mechanisms include:
- Mount namespaces and controlled mounts for filesystem views.
- User namespaces for unprivileged identity mapping where supported.
- PID namespaces where process-tree isolation is required.
- Network namespaces where network separation is required.
- Landlock and other Linux access-control mechanisms for filesystem restrictions.
- Seccomp and Linux capabilities for syscall/privilege reduction.
- cgroups v2 for resource accounting and limits.
- systemd user scopes/services where useful for supervision and lifecycle.

No mechanism is interchangeable with another. cgroups are not access control; chroot alone is not a security boundary. Required restrictions MUST fail closed when unsupported; optional restrictions may degrade only under an explicit policy.

The implementation must define which namespaces are Context-scoped, which host-session interfaces are deliberately shared, and which interfaces are mediated. Do not infer this topology from the term "Context".

## 4. Launch responsibility boundary

The ORRERY launcher is Context-aware. It resolves:
1. The selected application.
2. The explicitly selected Context or active Context default.
3. The applicable Environment snapshot for that Context.
4. The invocation hand-off and its observable outcome.

Application-specific launch contracts remain the responsibility of the application and the selected Context integration. ORRERY MUST NOT become a universal application compatibility framework, enumerate every application's launch semantics, or maintain a general application capability registry.

Some applications may use single-instance forwarding, D-Bus activation, helper processes or an existing daemon. These behaviours can affect whether a new process is created and whether the resulting UI can honestly be attributed to the requested Context. ORRERY should expose a truthful launch result and association state where possible; it must not claim that a process was isolated or assigned when that cannot be established. The detailed invocation contract is application/Context-specific and is not generalised into ORRERY policy.

## 5. Context lifecycle

Context definitions persist independently of their process population. At minimum, distinguish:
- Create/edit a Context definition.
- Prepare its execution domain.
- Launch an application into it.
- Deactivate or switch the active launch target.
- Stop an ApplicationInstance.
- Stop the Context execution domain.
- Reconstruct a Context after login/reboot.

These are distinct operations. Workspace switching is not Context shutdown. Context deactivation does not imply application termination.

Lifecycle hooks and reusable provisioning packages are deferred pending a concrete first end-to-end use case. If later introduced, they must be versioned, deterministic, bounded and observable.

## 6. Failure and recovery

- A failed Context preparation MUST NOT be reported as a successful launch.
- A failed application invocation MUST preserve the failure outcome and useful diagnostics.
- Loss of runtime connectivity MUST NOT crash the compositor.
- Context execution state reconstructed after restart must distinguish durable definitions from stale process/surface handles.
- A Context whose required isolation cannot be established must not silently launch with weaker isolation.
- Recovery and reconciliation must be idempotent where possible.

## 7. Explicit non-goals

The current model does not include:
- Per-application execution domains inside a Context.
- A general Resource identity/provider/reconciliation ontology.
- Application capability declarations, registries, grants or negotiation.
- A general Host Capability Broker.
- Universal application launch compatibility.
- Docker/OCI or Dev Container specification compatibility as a prerequisite.
- Automatic migration of running applications between Contexts.
- Workspace-owned execution policy.

## 8. Open implementation decisions

See [Architecture Closure and Open Decisions](ARCHITECTURE_CLOSURE.md). In particular, namespace topology, Context persistence/reconstruction details, Environment composition cardinality and secret integration must be closed before the corresponding implementation is treated as production-ready.
