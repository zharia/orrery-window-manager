# Context Execution Model

**Status:** Normative architectural baseline  
**Scope:** Context identity, shared execution, ApplicationInstance affinity, Environment application and Workspace independence.

Normative terms MUST, MUST NOT, SHOULD and MAY are requirements.

## 1. Core ontology

### Context

A **Context** is a persistent, named execution and lifecycle domain. It groups applications under one supervisor, process population, launch configuration and lifecycle boundary.

The selected baseline is **Model A — shared Context execution domain**:

- Applications launched into the same Context are launched as descendants of that Context's supervisor.
- They inherit the same resolved Environment snapshot unless the application itself changes its child environment.
- They belong to the Context's supervised process population and cgroup.
- Applications launched into different Contexts have different supervisors and process populations.
- An ApplicationInstance belongs to exactly one Context for its lifetime.
- Switching the active Context changes the default target for subsequent launches only. It does not migrate, re-parent or silently reconfigure running applications.

A Context definition persists across reboot. Its supervisor and processes are session/runtime state and must be reconstructed explicitly after login. Process restoration is not implied.

### Environment

An **Environment** is a reusable configuration profile, not an execution domain, application grouping, service composition or resource ontology.

An Environment may contain environment-variable assignments, references to separately managed secret material, and optional shared configuration directories. One Environment may be referenced by multiple Contexts. The initial implementation permits exactly one Environment reference per Context. Inheritance and composition are deferred.

The runtime resolves the profile to an immutable, versioned snapshot before launch. A profile edit creates a new revision; existing processes retain their launch-time environment. Applying changes to a running application requires explicit restart/recreation or an application-specific reconfiguration mechanism.

Shared configuration directories are read-only by default. Secrets are not ordinary plaintext Environment values and must never appear in logs or diagnostics.

### Workspace

A **Workspace** is a spatial presentation and navigation domain. It owns window placement, layout and presentation state. Workspace membership does not determine execution policy, process identity or Environment configuration.

Each managed native top-level window belongs to exactly one Workspace at a time. A window may be moved explicitly between Workspaces, but is never cloned into several Workspaces. One ApplicationInstance may own multiple windows; each window has its own single Workspace assignment. Workspace switching changes which Workspace is presented, not process execution or lifecycle.

### LaunchAttempt and ApplicationInstance

A **LaunchAttempt** records a request to invoke an application in a selected Context. It exists whether or not a process is successfully created or attributed.

A confirmed **ApplicationInstance** represents an invocation whose process membership in a Context has been established. It has stable ORRERY identity, exactly one immutable Context association, process/supervisor association and zero or more native windows whose association can be proven.

Do not create a confirmed ApplicationInstance merely because a launcher command returned success or a D-Bus activation request was accepted.

## 2. Invariants

1. Every confirmed ApplicationInstance belongs to exactly one Context.
2. Its Context association is immutable for its lifetime.
3. Applications launched into one Context share its supervisor, launch snapshot and supervised process population.
4. Separate Contexts have separate supervisors and process populations.
5. Active Context selection affects future launch defaults only.
6. Each managed top-level window has exactly one Workspace assignment.
7. Workspace movement/switching never changes Context membership or process lifecycle.
8. Environment configuration is resolved to an explicit immutable revision/snapshot.
9. Running processes retain their launch-time environment.
10. A launch request alone does not prove process creation or Context membership.
11. The compositor remains capable of basic desktop operation without the Node runtime.

## 3. Initial execution topology

Choose the simplest host-native implementation:

- One long-lived Context Supervisor per active Context, managed by a systemd user service/scope.
- The supervisor launches application processes as descendants, passing the resolved Environment snapshot and selected working directory.
- Descendant processes remain in the Context-owned cgroup/process population under normal Linux process inheritance.
- Use cgroups v2 for process grouping, lifecycle supervision and optional resource accounting/limits.
- Stop the Context by asking its supervisor to terminate its process population, then stop the supervisor.
- Context switching changes only the default Context ID used by future launch requests.

**No per-Context namespaces in the initial implementation.** Contexts share the logged-in UID and host mount, PID, network, IPC and UTS namespaces. They share the host filesystem view and desktop session interfaces (D-Bus, Wayland, PipeWire, clipboard, GPU and notifications). The Context boundary is therefore operational and organisational, not a security boundary. Processes in separate Contexts run with the user's authority and may interact with the same host resources.

Do not claim that cgroups provide access control or that separate process populations constitute sandboxing. Do not silently add a mount namespace, user namespace, seccomp or Landlock policy under the guise of implementation detail. Security isolation requires a separate threat model, ADR and native enforcement tests.

If systemd/cgroups v2 are unavailable, a direct supervisor fallback is permissible only when process ownership and deterministic shutdown can be demonstrated. If not, fail Context-managed launch with an explicit unsupported-host result rather than pretending the guarantee exists.

## 4. Context lifecycle

Distinguish:
- Create/edit persistent Context definition.
- Resolve its Environment snapshot.
- Start/prepare Context Supervisor.
- Launch an application and record LaunchAttempt.
- Confirm process membership and create ApplicationInstance.
- Deactivate/switch active launch target.
- Stop an ApplicationInstance or its process tree.
- Stop the Context process population and supervisor.
- Reconstruct the Context definition after login/reboot.

Workspace switching is not Context shutdown. Context deactivation does not terminate applications.

## 5. Launch responsibility and outcomes

The launcher resolves application, explicit/active Context, Environment revision and invocation hand-off. Application-specific invocation semantics remain the responsibility of the application and selected desktop integration. ORRERY MUST NOT implement a universal compatibility framework or application capability registry.

LaunchAttempt outcomes are `requested`, `handed_off`, `confirmed`, `delegated_unattributed`, `failed`, `timed_out` and `unknown`. Only `confirmed` creates a Context-bound ApplicationInstance. A single-instance application or D-Bus service that forwards to a pre-existing process is `delegated_unattributed` unless the existing process is independently proven to belong to the selected Context. Never reassign an existing process to a different Context.

Associate a Wayland surface with an ApplicationInstance only when native client/process identity can be reliably matched to the supervised process population. Otherwise keep the association unknown. The launcher reports evidence, not assumptions.

## 6. Failure and recovery

- Context preparation failure prevents launch and is recorded as `failed`.
- Missing systemd/cgroup support that is required by the selected host profile produces an explicit unsupported-host failure.
- Handoff without process confirmation remains `handed_off`, then `timed_out` or `unknown`; it is not silently upgraded to `confirmed`.
- Delegated activation without verifiable process membership is `delegated_unattributed`.
- Runtime loss does not crash the compositor or imply that supervised processes have stopped.
- Reconciliation distinguishes durable Context definitions from transient supervisor/process/surface handles.
- Recovery is idempotent where possible.

## 7. Explicit non-goals

Per-application execution domains; per-Context namespace isolation or hostile-code sandboxing; general Resource ontology; application capability declarations/registries/grants; Host Capability Broker; universal launch compatibility; Docker/OCI dependency; automatic process migration; multi-Workspace window cloning.
