# Context Integration and Host Capability Model

**Status:** Normative architectural baseline  
**Scope:** Declarative Context integration, host capability forwarding, mediation, policy, lifecycle and verification  
**Related:** [Context and Execution Model](CONTEXT_EXECUTION_MODEL.md), [Design Principles](DESIGN_PRINCIPLES.md), [Architecture](ARCHITECTURE.md), [System Specification](SYSTEM_SPECIFICATION.md)

Normative terms MUST, MUST NOT, SHOULD and MAY are requirements.

## 1. Purpose and precedent

ORRERY adopts useful architectural lessons from Development Containers: declarative environment configuration; reproducible setup; explicit resource mounts; lifecycle hooks; reusable Features; port forwarding; and a deliberate distinction between an execution environment and the host facilities made available to it.

ORRERY does not require Docker, OCI containers, VS Code, or the Dev Container specification as its runtime. A Context is a native ORRERY concept whose execution policy is enforced using Linux facilities. Dev Container conventions are a design reference, not a dependency or compatibility promise.

> A Context receives only the host capabilities explicitly granted to it. Integration is mediated, inspectable, revocable where technically possible, and independent of broad host-session exposure.

An isolated Context that cannot use the desktop is not a useful desktop environment. Conversely, making every host socket and directory visible defeats isolation. ORRERY must solve both sides deliberately.

## 2. Responsibility boundaries

These are logical responsibilities, not a mandate for separate daemons.

### 2.1 Context Execution Manager

A module within the Node runtime. It resolves Context configuration, compiles execution policy, prepares filesystem and namespace state, establishes process supervision/resource controls, and launches applications with immutable Context affinity. It does not implement Wayland, PipeWire, portals, D-Bus, or kernel security mechanisms itself.

### 2.2 Host Capability Broker

A logical capability-control and policy-coordination responsibility, initially implemented within existing runtime/compositor components and protocol adapters rather than as a new standalone service.

It resolves capability requests against Context policy, tracks grants and their scope, coordinates the appropriate native broker/backend, records decisions, and handles revocation and failure reporting. It is not a universal proxy through which all data must flow, nor may it grant access that the underlying enforcement layer cannot actually constrain.

### 2.3 Native enforcement authorities

- **Wayland compositor:** owns client identity, surfaces, focus, input, clipboard protocol handling, output access and native presentation policy.
- **XDG Desktop Portal and portal backend:** mediates supported desktop operations such as file selection, URI opening, screenshots, screencasts and notifications where the backend provides them.
- **PipeWire and its session manager:** mediates audio/video graph access and permissions.
- **Linux kernel:** enforces namespaces, filesystem restrictions, device access, seccomp, capabilities and cgroup resource controls.
- **Network/service adapters:** enforce port exposure and forwarding policy.

The runtime coordinates these authorities; it must not duplicate their native security decisions or report a grant as enforced until the relevant authority confirms it.

## 3. Declarative Context configuration

Context configuration is versioned, validated and persisted as canonical domain configuration. It describes desired policy, not transient kernel handles or host paths as identity.

Configuration should distinguish Context identity and metadata; filesystem/resource mappings and access modes; execution isolation requirements; host capability requests and default policies; network and port-forwarding rules; environment variables and lifecycle hooks; resource budgets; optional reusable Features or setup packages; and compatibility requirements and degraded-mode policy.

Configuration MUST be schema-validated before activation. Unknown mandatory fields or unsupported required capabilities MUST produce an explicit error. Optional unsupported capabilities may be marked unavailable only where the declared fallback permits it. Invalid edits MUST NOT replace the last known-good configuration.

A configuration revision is immutable once used to launch an ApplicationInstance. Updates affect subsequent launches or an explicitly requested Context rebuild; they do not mutate the security environment of running processes. The running instance records the policy/configuration revision under which it was created.

Illustrative configuration (not a final schema):

~~~yaml
context:
  name: Hyrx Development
  filesystem:
    workspace:
      source: resource://projects/hyrx
      target: /workspace
      access: read-write
    shared:
      - source: resource://development/shared-sdk
        target: /opt/shared-sdk
        access: read-only
  capabilities:
    display:
      mode: native
    clipboard:
      intra_context: allow
      host: allow
      cross_context: prompt
    files:
      chooser: allow
      arbitrary_host_paths: deny
    audio:
      playback: allow
      capture: deny
    screencast:
      request: prompt
    notifications:
      publish: allow
    network:
      outbound: allow
      forwarded_ports:
        - port: 3000
          bind: loopback
        - port: 5173
          bind: loopback
    credentials:
      ssh_agent: allow
      host_keychain: deny
  resources:
    memory_max: 8GiB
    cpu_quota: 400%
~~~

The schema must not confuse a capability request with a successful grant. Each capability has a requested policy, effective policy, enforcement status and, where relevant, grant lifetime.

## 4. Capability taxonomy and mediation

### 4.1 Display and Wayland

Applications in a Context should create native surfaces on the ORRERY compositor. This is local compositor integration, not remote display forwarding.

The Context receives access to a deliberately scoped Wayland connection. ORRERY MUST associate each client connection and descendant process launch with the originating ApplicationInstance and Context. The compositor MUST enforce client-specific access to protocol globals and privileged requests; hiding a protocol global alone is not a complete security boundary.

Do not bind-mount an unrestricted host Wayland socket into every Context by default. Prefer a per-Context socket, authenticated proxy, or equivalent compositor-managed endpoint. Any proxy must preserve protocol correctness and must not become an unreviewed bypass.

Ordinary surface creation/presentation is distinct from privileged operations such as screencopy, screencast, virtual input, remote desktop, output management and data-control protocols. Those require explicit policy and appropriate consent/portal mediation. XWayland access is a separate compatibility boundary and must not silently receive broader authority than the Context's declared policy.

### 4.2 Clipboard and data transfer

Clipboard access is a compositor-mediated capability. The compositor must preserve Wayland data-device semantics, MIME negotiation, ownership, asynchronous/lazy transfer and lifetime behaviour; it must not reduce clipboard state to a global string.

Policy must distinguish application-to-application transfers within one Context; host/external clipboard access; transfers between different Contexts; and sensitive or explicitly protected data where provenance is available.

The default cross-Context policy SHOULD be deny or prompt, not ambient allow. User-approved transfer should be an explicit operation with source and destination Context visible. A grant to read the host clipboard does not imply permission to read another Context's private clipboard selection.

Clipboard mediation cannot guarantee prevention of all information exfiltration: an application can encode copied information into other permitted channels. Treat clipboard policy as a meaningful data-flow control, not a complete information-flow security system. Do not claim reliable secret classification unless a concrete trusted mechanism exists.

### 4.3 File and document access

Use XDG Desktop Portal document/file chooser interfaces where supported, and retain document-portal grants or equivalent scoped handles rather than exposing the user's entire home directory. The user selects the resource; the Context receives only the granted object and declared rights.

Arbitrary host-path access must be a separate, explicit capability. File chooser access does not imply general filesystem access. Resource mappings should use stable ORRERY resource identity and resolve to host paths only during execution preparation.

### 4.4 Audio and video

Use PipeWire and the host session manager for audio playback, microphone capture and media graph access. Playback, capture and camera/video access are distinct capabilities. Do not expose the complete host PipeWire socket/session indiscriminately if the session manager can apply per-client policy.

### 4.5 Screen capture and input injection

Screen/window capture, remote desktop and virtual input are privileged capabilities. They require explicit user-mediated requests and must use portal/compositor mechanisms with a visible scope where supported. Ordinary display access does not imply permission to observe other windows or inject input.

### 4.6 Notifications and URI handling

Notifications and URI opening should be delegated through portal or desktop integration APIs where practical. Define whether notifications are attributed to the Context/application and whether actions can reactivate an application in its original Context. URI handlers must resolve to a deliberate Context target; they must not forward requests to an arbitrary single-instance process in another Context.

### 4.7 Network and port forwarding

Outbound network access, listening sockets, host port forwarding and exposure to the LAN are distinct policy dimensions.

Port forwarding must specify the Context service port, host bind address/interface, transport, lifetime and collision behaviour. Default host binding SHOULD be loopback. LAN/public exposure requires a separate explicit grant. Forwarding is an adapter-managed mapping, not an implicit consequence of sharing a network namespace.

### 4.8 Credentials and agents

Prefer narrowly scoped agent forwarding over copying host credentials into Context filesystems. SSH-agent forwarding, GPG-agent access, keychain access and browser credential access are distinct capabilities. Never expose the full host session bus or credential directory merely to make one integration work. The broker must report which agent operations are actually possible; forwarding an agent socket does not make its operations harmless.

### 4.9 Devices and GPU

GPU/render access may be required for usable native applications. Device-node visibility and ioctl authority are security-relevant; do not assume that exposing a render node is equivalent to granting harmless display access. Prefer the narrowest supported render/device interface, document driver-specific limitations, and test isolation on target hardware.

USB, serial, camera, audio and other device access are individually declared capabilities. Broad /dev exposure is prohibited as a default.

## 5. Capability grant model

A capability grant should have a capability identifier and version; requesting Context and ApplicationInstance; requested operation and resource scope; decision (granted, denied, prompt-required, unavailable or unsupported); enforcement authority/backend; grant lifetime and revocation behaviour; policy/configuration revision; and audit correlation identifier.

Policy decisions must distinguish **requested**, **approved**, **effective** and **enforced**. A UI toggle is not enforcement. A broker response is not proof that the kernel or native subsystem applied the restriction.

Revocation is capability-specific. Some grants can be revoked immediately; others require terminating a client, reconnecting a socket, rebuilding an execution domain or restarting an application. The UI must state the actual effect and must not imply instantaneous revocation where the mechanism cannot provide it.

Default-deny is appropriate for privileged host capabilities. Usability defaults may permit ordinary native display and intra-Context clipboard use, but those defaults must remain explicit, inspectable and testable.

## 6. Lifecycle and reproducibility

Borrow the useful lifecycle pattern from Dev Containers, but keep hooks bounded and auditable:

1. **Resolve:** validate Context configuration and resource identities.
2. **Prepare:** construct filesystem view, namespaces, cgroups and required broker endpoints.
3. **Provision:** run declared setup/Features in a controlled preparation stage, not implicitly on every application launch.
4. **Start:** launch applications and Context-scoped services with immutable policy revision.
5. **Attach:** associate process tree, Wayland clients/surfaces and capability grants with Context/ApplicationInstance.
6. **Reconcile:** detect process exit, stale grants, broker restarts and resource changes.
7. **Stop:** apply explicit graceful/forced shutdown policy and release resources/endpoints.
8. **Rebuild:** prepare a new execution revision for future launches; never silently migrate existing processes.

Lifecycle hooks MUST be explicit, ordered, idempotent where practical, timeout-bounded, logged and run with the minimum required authority. Hooks must not receive secrets by default. A failed required hook aborts activation; optional hook failure is surfaced and follows declared fallback policy.

Features should be reusable, versioned bundles of setup/configuration contributions with declared inputs, outputs, privileges and compatibility. They must not be arbitrary unreviewed scripts that silently expand host authority. Dependency order and conflicts must be deterministic. Do not add a public third-party Feature marketplace until the trust, signing, update and rollback model exists.

## 7. Failure and degraded behaviour

- If a required capability cannot be enforced, fail closed for that capability and explain why.
- If an optional capability is unavailable, continue only according to declared fallback policy and visibly mark the Context degraded.
- If the capability broker/runtime restarts, native enforcement must not silently widen access. Reconcile grants and client identity before restoring operations.
- If a portal/backend is unavailable, report the unsupported operation; do not fall back to unrestricted host path or socket access.
- If a forwarded port collides or its binding fails, report failure and never claim the service is exposed.
- If clipboard mediation is unavailable, apply the declared deny/fallback behaviour rather than bypassing policy.
- If Context configuration changes, running ApplicationInstances retain their original policy revision until termination.

## 8. Security and privacy invariants

- No unrestricted host home, session D-Bus, Wayland, PipeWire, credential or device exposure by default.
- Every privileged host capability has an explicit policy and an identifiable enforcement authority.
- ApplicationInstance and Wayland client identity remain associated with the originating Context.
- A Workspace containing windows from multiple Contexts does not merge their host capabilities.
- Context sharing across Workspaces does not broaden capability grants.
- Cross-Context clipboard/file/URI operations are explicit data transfers, not implicit shared state.
- Capability checks are enforced at the native boundary, not solely in UI or runtime code.
- Secrets are redacted from logs, diagnostics, lifecycle output and configuration inspection.
- Capability broker compromise must not automatically imply unrestricted kernel or compositor authority; keep interfaces narrow.
- No capability is advertised as supported until tested against the actual host backend and version.

## 9. Verification requirements

Tests must include schema validation, migration, unknown fields, last-known-good rollback and immutable policy revisions; reproducible Context preparation and deterministic lifecycle ordering; timeout, cancellation, idempotency and privilege reduction for setup hooks; per-Context Wayland client attribution and protocol-global/request enforcement; ordinary surface creation separated from screencopy, input injection and output-control permissions; intra-Context, host and cross-Context clipboard flows including MIME negotiation, lazy transfer, large payloads, owner exit and policy denial; file chooser/document portal grants with path escape and stale-grant tests; separate PipeWire playback/capture/camera policy tests; notification and URI activation routing without cross-Context single-instance leakage; port binding, collision, loopback default, LAN exposure denial and cleanup; credential agent forwarding without credential-file exposure; device/GPU policy on target hardware; broker/backend restart, grant revocation, degraded mode and no silent fallback; and confirmation that visual co-location in a Workspace never changes capability access.

Unit tests of policy evaluation are insufficient. Verify enforcement at compositor, portal, PipeWire, network and kernel boundaries where applicable. Maintain a host compatibility matrix for kernel, compositor protocols, portal backend, PipeWire/session manager, GPU driver and systemd capabilities.

## 10. Reference material

These references inform the architecture; they do not imply mandatory runtime dependencies:

- [Development Containers specification](https://containers.dev/implementors/spec/) — declarative environment configuration, lifecycle and tool interoperability.
- [Development Containers JSON reference](https://containers.dev/implementors/json_reference/) — configuration conventions and Feature/lifecycle vocabulary.
- [XDG Desktop Portal documentation](https://flatpak.github.io/xdg-desktop-portal/docs/) — mediated desktop resource interfaces.
- [Wayland protocols](https://wayland.app/protocols/) — core and extension protocol surface; evaluate each extension's authority.
- [PipeWire documentation](https://docs.pipewire.org/) — media graph and client integration.
- [systemd.exec](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html) — execution environment and sandboxing controls.
- [Linux Landlock documentation](https://docs.kernel.org/userspace-api/landlock.html) — unprivileged application sandboxing.
