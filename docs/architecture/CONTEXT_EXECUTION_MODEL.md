# Context and Execution Model

**Status:** Normative architectural baseline  
**Scope:** Context identity, application-instance affinity, Linux execution isolation, and Workspace presentation  
**Related:** [Design Principles](DESIGN_PRINCIPLES.md), [System Specification](SYSTEM_SPECIFICATION.md), [Architecture](ARCHITECTURE.md)

Normative terms MUST, MUST NOT, SHOULD and MAY are requirements.

## 1. Core model

A **Context** is a persistent, user-defined logical grouping of application instances and the resources, services and capabilities made available to them. It is also the policy boundary from which their Linux execution environments are constructed.

Examples include *Hyrx Development*, *BluePages Development*, *Personal*, and *Administration*. A Context has stable identity independent of its name, filesystem path, process IDs, windows, or Workspaces.

A Context is not a spatial container. It has no intrinsic position, display, viewport, or window arrangement. Its filesystem view is a principal implementation of its resource boundary, not its complete semantic definition.

A **Workspace** is a spatial arrangement and interaction surface. It may present application instances from multiple Contexts. A Context may have application instances represented in multiple Workspaces. Neither relationship changes application-instance ownership or execution isolation.

An **Application** is an autonomous functionality provider. An **ApplicationInstance** is a particular running invocation of that provider. Each ApplicationInstance belongs to exactly one Context for its entire lifetime.

An **Environment** is a functional composition for an activity: the applications, resources, services and capabilities that cooperate to accomplish it. An Environment may draw on one or more Contexts and may be presented in one or more Workspaces. It does not own application-instance execution identity or override Context policy.

## 2. Relationship cardinalities and invariants

- A Workspace MAY present zero or more ApplicationInstances.
- A Workspace MAY present instances belonging to multiple Contexts.
- A Context MAY have zero or more ApplicationInstances.
- A Context MAY be represented in zero or more Workspaces through its application instances and other resource representations.
- An ApplicationInstance MUST belong to exactly one Context from process creation until termination.
- One Application definition MAY have multiple simultaneous instances, including instances in different Contexts.
- An Environment MAY compose resources and application instances from multiple Contexts, subject to each Context's access policy.
- Context membership MUST NOT be inferred from window proximity, scene hierarchy, Workspace membership, executable path, or current focus.
- Sharing a Context across Workspaces MUST NOT duplicate it, clone its processes, or change its execution policy.
- A Workspace MUST NOT merge Contexts merely because it presents their applications together.

The fundamental relationships are many-to-many between Workspace and Context at the presentation level, one-to-many from Context to ApplicationInstance, and many-to-many between Environment and the resources/application instances it functionally composes. These are typed associations, not a forced parent-child object tree.

A Workspace-to-Context association means that the Workspace can present or access that Context's resources and application instances. It does not mean that the Context is copied into the Workspace or that every instance must be visible there. A Context may be associated with several Workspaces, each presenting the whole Context or a selected subset. Whether one native surface is simultaneously represented in more than one Workspace is a separate presentation policy; it MUST NOT create a second ApplicationInstance or process.

## 3. Application-instance Context affinity

**Context Affinity:** An ApplicationInstance and its descendant processes are permanently associated with the Context under which they were launched. The association cannot be changed during that process instance's lifetime.

Launching an application while a Context is active MUST:

1. Resolve the selected Context and its current execution-policy revision.
2. Resolve the application invocation and any requested resources.
3. Prepare or select an execution domain satisfying that policy.
4. Launch the application inside that domain.
5. Record the ApplicationInstance, Context identity, policy revision, process/supervisor handles and native surface associations.
6. Present its windows according to explicit Workspace placement intent.

The process and its descendants remain in that execution domain. Changing the active Context affects subsequent launches only. It MUST NOT migrate existing processes, rewrite their mount namespace, or silently change their permissions.

Closing and reopening an application creates a new ApplicationInstance and may bind it to a different Context. This is a new launch, not a Context switch.

## 4. Active Context, Workspace and focus are distinct

The **active Context** is the default execution target for new application launches and context-scoped commands. It is not synonymous with the focused window's Context.

The **active Workspace** determines the current spatial presentation and navigation surface. It may show applications from several Contexts.

**Keyboard focus** identifies the native surface receiving keyboard input. It does not implicitly select a Context or change execution policy.

Switching Context changes the default destination for new launches. Switching Workspace changes spatial presentation. Focusing a window changes input focus. These operations MUST remain independently addressable.

A user may explicitly launch an application into a Context other than the active one. The invocation must name that Context and pass its policy checks; it must not rely on an implicit context mutation.

## 5. Linux execution implementation

The Context is canonical domain state. A Linux execution domain is a runtime enforcement instance derived from a Context policy revision. Do not make a Context synonymous with a single kernel namespace, container, cgroup, or directory.

The Context Execution Manager is a logical module within the Node runtime initially; it is not a new daemon or independent authority. It compiles Context policy into Linux mechanisms, supervises launch preparation, records execution-domain identity, and reconciles lifecycle state. The implementation MUST use established Linux facilities rather than inventing a sandbox.

Mechanism responsibilities:

| Mechanism | Responsibility | Not a substitute for |
|---|---|---|
| Mount namespaces, bind mounts, overlayfs, pivot_root | Construct a controlled filesystem view | Complete security policy |
| Landlock | Restrict filesystem and supported network/resource access | Process lifecycle or resource budgeting |
| User/PID/IPC/network/UTS namespaces | Isolate selected kernel namespaces | Fine-grained resource authorization |
| Linux capabilities and seccomp | Reduce privileged operations and syscall surface | Filesystem view construction |
| cgroups v2 | Resource accounting and CPU, memory, I/O and process limits | Access control |
| systemd user scopes/services | Process grouping, supervision and lifecycle integration | Canonical Context semantics |

chroot alone MUST NOT be treated as a security boundary. Namespace availability, Landlock ABI, kernel version, unprivileged namespace policy, systemd capabilities and device access vary by host. The manager MUST probe capabilities and expose supported, unavailable, denied and degraded states honestly.

Prefer rootless operation. Any privileged helper MUST have a narrow, documented interface and least authority. Context policy is authoritative; enforcement must fail closed for explicitly required restrictions and must never silently broaden access to make an application launch.

The exact mapping is an implementation decision subject to host validation. Do not require every Context to have a unique instance of every namespace. Multiple processes may share a compatible execution domain when policy and lifecycle semantics permit; incompatible policies MUST NOT be combined.

## 6. Filesystem and resource policy

A Context policy SHOULD describe:
- resource identities and their intended visibility;
- read, write, execute and creation rights;
- private and shared directories;
- explicitly shared resources, including read-only sharing;
- environment variables and application configuration where relevant;
- network access policy;
- device and service access;
- capability grants and restrictions;
- resource budgets and process limits;
- isolation strength and required enforcement features.

Filesystem paths are host implementation details, not canonical resource identity. A single underlying resource may be exposed through multiple Context-specific paths with different rights. Sharing a directory does not merge Contexts.

GUI integration requires explicit mediation for Wayland sockets, D-Bus, portals, PipeWire/audio, GPU/render devices, notifications and file/document selection. Broadly mounting host runtime directories or forwarding unrestricted session sockets can defeat isolation. Prefer narrow portals or brokered interfaces where practical; document unavoidable trust boundaries.

Secrets and credentials MUST NOT become visible to another Context merely because the same application provider is launched there. Single-instance applications, D-Bus activation, browser profiles and helper daemons require explicit Context-aware routing.

## 7. Activation, presentation and lifecycle

A Context may be active or inactive for launching while its application instances continue running. Deactivating a Context MUST NOT imply termination, suspension or migration of its processes.

Workspace membership is a presentation association. Hiding an application, changing Workspace, or moving a window MUST NOT alter its Context affinity.

When a Workspace displays applications from multiple Contexts, the compositor and runtime MUST preserve each instance's Context identity. UI grouping, labels and commands should make the boundary inspectable without making Context a spatial container.

Context shutdown is an explicit lifecycle operation with defined policy: refuse while instances remain, request graceful closure, or terminate according to user-selected and documented behaviour. It MUST NOT be an accidental side effect of switching Context or Workspace.

## 8. Single-instance and delegated activation

An application that forwards a launch request to an already-running process creates a potential Context-boundary violation. ORRERY MUST NOT silently route a request intended for one Context into an instance belonging to another.

The launcher must distinguish:
- focus an existing instance in the requested Context;
- create a new instance in the requested Context;
- reject or explain that the provider cannot support multiple Context-isolated instances;
- explicitly request a controlled cross-Context handoff, if such a capability is later designed.

D-Bus activation, desktop-file single-instance behaviour, browser profile reuse, helper services and URI handlers need adapter-specific verification. Context correctness takes precedence over an application's default single-instance convenience.

## 9. Environment composition and cross-Context work

An Environment may combine application instances and resources from multiple Contexts for one activity. This is functional composition, not execution-domain fusion.

A cross-Context operation MUST use explicit resource sharing, a mediated API, or a declared transfer/export action. It MUST NOT grant one application ambient access to another Context's filesystem or credentials.

For example, a Workspace may show a Hyrx development terminal and a BluePages design application together. Their visual proximity does not grant either process access to the other's private files. An Environment may coordinate both through explicit interfaces and shared resources.

## 10. Verification invariants

Tests MUST verify at least:

- an ApplicationInstance is assigned exactly one Context at creation;
- Context affinity remains unchanged until process termination;
- switching active Context affects new launches but not existing processes;
- a Workspace can present instances from multiple Contexts;
- a Context's instances can be presented in multiple Workspaces without duplication or migration;
- identical application providers can run as distinct instances in different Contexts;
- filesystem and capability restrictions are enforced at the kernel boundary;
- cgroup resource limits are not mistaken for access controls;
- denied or unavailable host features do not silently weaken required policy;
- child processes inherit the intended restrictions;
- single-instance/delegated activation cannot cross Context boundaries silently;
- explicit resource sharing works without exposing unrelated Context resources;
- Context shutdown is distinct from Context deactivation and Workspace switching;
- compositor/runtime restart and reconciliation preserve durable Context identity and report uncertain process state.

Test policy compilation separately from kernel enforcement. Unit tests of policy objects are insufficient evidence of isolation.
## 11. Host integration and capability forwarding

Host integration is governed by the normative [Context Integration and Host Capability Model](CONTEXT_INTEGRATION_MODEL.md). Context isolation must coexist with useful desktop integration, but applications MUST receive only explicitly granted host capabilities.

The logical Host Capability Broker coordinates policy, grants, revocation and audit; it does not replace native enforcement. The compositor owns Wayland surfaces, focus, input and clipboard. XDG Desktop Portal mediates supported desktop operations. PipeWire/session policy mediates media. The kernel enforces isolation and device restrictions. Network adapters enforce port forwarding.

Display access is distinct from screencast, remote desktop and input injection. Clipboard policy distinguishes intra-Context, host and cross-Context transfers. File chooser grants are distinct from arbitrary host filesystem access. Audio playback is distinct from capture. Outbound networking is distinct from host port exposure. Credential-agent forwarding is distinct from exposing credential files or the host session bus.

Do not expose unrestricted host home directories, Wayland/D-Bus/PipeWire session sockets, credentials or device trees by default. Requested, approved, effective and enforced capability states MUST remain distinct. Unsupported required capabilities fail closed; optional capabilities may degrade only under declared fallback policy.

Context configuration revisions are immutable for already-running ApplicationInstances. Configuration changes affect future launches or an explicit rebuild; they do not silently mutate the execution environment of existing processes.
