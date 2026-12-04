# Context Execution Model

**Status:** Normative architectural baseline  
**Scope:** Context identity, container ownership, shared application execution, Dev Container configuration, isolation, launch attribution and Workspace independence.

Normative terms MUST, MUST NOT, SHOULD and MAY are requirements.

## 1. Governing definition

A **Context is a persistent, named owner of a containerised execution environment**. It is the ORRERY domain object through which a user creates, configures, starts, stops and reuses an isolated working environment.

A Context is not merely a process group, systemd scope, cgroup, environment-variable collection or visual grouping. Its container boundary is a foundational part of its meaning and behaviour.

A Context owns:
- A container execution instance and its lifecycle.
- A reference to a standard Dev Container configuration source (Environment profile), plus additive ORRERY Context metadata/policy.
- Its isolated filesystem view and persistent Context data.
- Its process population, application instances and Context-local services.
- Its resource policy and security configuration.
- Explicitly configured interfaces to host services and devices.

Applications launched into the same Context execute inside that Context's container and share its execution environment. Applications launched into different Contexts execute in distinct container instances by default.

A Context is persistent as a definition and storage domain; its running container/process state is runtime state. Reboot does not imply automatic process restoration.

## 2. Relationship to Dev Containers

The Dev Container specification and `devcontainer.json` are the definitive base configuration for a Context. An Environment profile is a reusable reference to that standard configuration source, not a parallel schema; multiple Contexts may reference the same source. An ORRERY Context is a superset of the configured Dev Container, adding persistent identity, lifecycle state, data policy, isolation enforcement and desktop integration.

ORRERY MUST NOT translate standard Dev Container fields into a competing native Environment schema. It SHOULD use the upstream Dev Container CLI and ecosystem for standard configuration, image/build, Features and lifecycle behaviour. Implementation may be staged against an explicit compatibility matrix, but the base specification itself is not optional or merely inspirational.

ORRERY-specific configuration is additive, namespaced and versioned, using the specification's `customizations` mechanism where appropriate. Runtime and host policy may reject unsupported or unsafe requests, but must report them clearly and must not silently change standard semantics or weaken isolation.

See [Dev Container Architecture](DEV_CONTAINER_ARCHITECTURE.md) for the normative extension and runtime boundary.

## 3. Core ontology

### Context

A persistent execution-environment identity and lifecycle owner. A Context has one active container execution domain at a time. Rebuild/recreate operations may replace the container instance while preserving Context identity and explicitly designated persistent data.

### Context configuration

A Context selects an Environment profile/source, normally a directory containing standard `devcontainer.json` and its referenced files. The profile/source may be reused by multiple Contexts. Its standard fields and semantics are defined by the Dev Container specification; Context-specific ORRERY metadata/policy supplements it without redefining standard fields.

A Context records its selected Environment profile/source and the revision or resolved source snapshot it has adopted. The resolved execution plan is immutable for a particular create/rebuild operation and combines the standard Dev Container configuration with validated Context-specific ORRERY policy and runtime facts. Publishing a new profile revision does not silently update existing Contexts; adoption is explicit.

Initially support one selected Environment profile/source per Context. Do not create a parallel ORRERY schema for standard image/build, workspace, mounts, users, variables, Features or lifecycle concepts.

### Workspace

A spatial presentation and navigation domain. It owns window placement, layout and presentation state, not execution or container lifecycle.

Each managed native top-level window belongs to exactly one Workspace at a time. Moving a window changes only its Workspace assignment. Workspace switching never stops, suspends, migrates or reconfigures the application or its Context.

### LaunchAttempt and ApplicationInstance

A LaunchAttempt records a request to invoke an application in a selected Context. It exists whether or not a process is successfully created or attributed.

A confirmed ApplicationInstance represents an invocation whose process membership in the selected Context container has been established. It has exactly one immutable Context association for its lifetime. Do not create one merely because a launcher command or activation request returned success.

## 4. Invariants

1. Every Context owns a containerised execution environment; host-process-only Contexts are not a supported alternative.
2. Every confirmed ApplicationInstance belongs to exactly one Context for its lifetime.
3. Applications launched into one Context execute inside its container and share its Context execution domain.
4. Separate Contexts have distinct container execution domains by default.
5. Active Context selection changes the default target for future launches only.
6. Recreating a container does not silently change Context identity or destroy explicitly persistent Context data.
7. Each managed top-level window has exactly one Workspace assignment.
8. Workspace movement/switching never changes Context membership or container lifecycle.
9. Standard Dev Container configuration plus ORRERY extensions is resolved to an explicit immutable revision for each container creation/rebuild.
10. A launch request alone does not prove process creation or Context membership.
11. Required isolation cannot silently degrade to host execution.
12. The compositor remains capable of basic desktop operation without the Node runtime.

## 5. Container execution contract

The runtime-owned Context Execution Manager coordinates a container runtime through a narrow adapter. It MUST NOT equate a supervisor or cgroup with the container boundary.

The supported container implementation MUST provide, subject to host capability validation:
- A distinct filesystem/root filesystem view, with explicit mounts and persistent storage.
- User identity mapping appropriate to rootless operation.
- PID, mount, IPC and UTS namespace separation.
- Network namespace separation or an explicitly declared alternative policy.
- cgroups v2 resource accounting and configured limits where supported.
- Reduced Linux capabilities, seccomp and available LSM enforcement.
- A defined process-init/supervisor and deterministic Context shutdown.
- Explicit device and host-service exposure rather than unrestricted host inheritance.

Docker Engine is the initial compatibility-oriented runtime candidate behind the adapter. The exact runtime choice, image format, rootfs construction and privileged-helper strategy remain subject to conformance and technical validation. Prefer rootless operation and least privilege. A container is a meaningful OS isolation boundary, not a virtual machine and not a guarantee against kernel vulnerabilities or every side channel. Threat modelling and native enforcement tests are mandatory before making security claims.

**No host-process fallback:** if the required container runtime or minimum isolation properties are unavailable, Context creation/start or application launch MUST fail with an explicit unsupported-host or policy-enforcement error. It MUST NOT silently launch applications directly on the host.

## 6. Host integration

Desktop usability requires carefully mediated access to host facilities. Host integration is not a reason to share the host session wholesale.

- Wayland: use a Context-aware compositor connection/proxy or equivalent mediation. Do not expose an unrestricted host Wayland socket by default.
- Files and documents: use explicit mounts or portal-mediated document access; do not mount the entire host home directory by default.
- Audio/video: use narrowly scoped PipeWire integration and explicit capture/playback policy.
- Clipboard, drag/drop and notifications: define host↔Context and Context↔Context transfer semantics.
- D-Bus: do not expose unrestricted session/system buses. Use portals or narrow proxies.
- GPU and devices: expose only required devices; document that direct device access may weaken isolation and validate driver/runtime implications.
- Network and ports: define default-deny/egress policy where supported and explicit port-forwarding scope, bind address and lifetime.

Each integration must state what authority it grants, whether it is mediated or direct, its failure behaviour and its test evidence. Optional integration may degrade explicitly; required integration failure must not trigger a broader unsafe fallback.

## 7. Context lifecycle

Distinguish:
- Create/edit persistent Context definition.
- Select or edit the Context's Environment profile/source and its ORRERY-specific metadata/policy.
- Resolve and validate the declarative configuration.
- Prepare/build or retrieve the container image/rootfs.
- Create/start the isolated container and Context-local services.
- Launch an application inside the Context and record LaunchAttempt.
- Confirm process membership and create ApplicationInstance.
- Stop an ApplicationInstance or its process tree.
- Stop/rebuild/recreate the container while preserving designated persistent data.
- Delete a Context, with explicit handling of its persistent data.
- Reconstruct Context definitions and restart policy after login/reboot.

Changing the active Context does not migrate running applications. Workspace switching is presentation-only.

## 8. Launch attribution

LaunchAttempt outcomes are `requested`, `handed_off`, `confirmed`, `delegated_unattributed`, `failed`, `timed_out` and `unknown`. Only `confirmed` creates a Context-bound ApplicationInstance. Confirmation requires evidence that the process belongs to the selected container execution domain.

A single-instance application or D-Bus service that forwards to a pre-existing process is `delegated_unattributed` unless that process is independently proven to belong to the selected Context. Never reassign an existing process to another Context.

Associate a Wayland surface with an ApplicationInstance only when native client/process identity can be reliably matched to the container process population. Otherwise keep the association unknown.

## 9. Failure and recovery

- Container preparation or policy enforcement failure prevents launch.
- Missing required namespaces, cgroups, security controls or runtime features produces an explicit failure.
- No fallback to host execution is permitted.
- Runtime loss does not imply the container has stopped; reconcile durable Context definitions and transient runtime/container/process handles.
- Container runtime failure is recorded and surfaced without crashing the compositor.
- Persistent Context data and disposable container state have distinct lifecycle and deletion semantics.
- Recovery is idempotent where possible.

## 10. Explicit non-goals

A full virtual machine or hostile-kernel-compromise guarantee; mandatory Docker Engine/OCI runtime as a domain dependency; per-application containers within one Context; automatic process migration between Contexts; universal application launch compatibility; simultaneous multi-Workspace window cloning; unrestricted host-session sharing.
