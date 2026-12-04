# Context Integration Model

**Status:** Normative direction; runtime and host-specific implementation details require validation.

## Governing model

A Context is a persistent owner of a containerised execution environment. It selects a reusable Environment profile/source containing standard `devcontainer.json`; that specification defines the definitive base configuration. An ORRERY Context is a superset, not a competing environment model.

- **Context:** persistent identity, container lifecycle, isolated execution domain and persistent data owner.
- **Environment profile:** reusable reference to a standard Dev Container configuration source; no parallel ORRERY schema and no shared Context identity/lifecycle.
- **Context configuration:** selected Environment profile/source plus Context-specific ORRERY metadata and policy.
- **Workspace:** independent spatial presentation/navigation domain.
- **LaunchAttempt:** invocation request and evidence-backed outcome.
- **ApplicationInstance:** confirmed application process membership in exactly one Context.

The container runtime is behind an ORRERY-owned adapter. Docker Engine is the initial compatibility-oriented candidate, not a domain dependency; OCI compatibility is not assumed merely by adopting a Dev Container specification. The adapter must expose capabilities and limitations explicitly.

## Container boundary

Each Context MUST execute applications inside a distinct container execution domain by default. Minimum requirements include a separate root filesystem view; user, mount, PID, IPC and UTS namespace separation; network namespace separation or an explicitly declared network policy; cgroups v2 resource governance where supported; reduced capabilities; seccomp; and available LSM enforcement.

Prefer rootless execution. Exact runtime, rootfs/image handling and narrow privileged helper design are open implementation choices. Do not claim a VM-equivalent boundary or protection against kernel compromise.

**Fail closed:** missing required runtime features or isolation enforcement prevents Context launch. Never fall back to direct host execution while retaining the Context label.

## Context Supervisor

A runtime-owned Context Execution Manager coordinates container creation, start/stop/rebuild, process tracking and reconciliation. A supervisor/init process runs inside or is explicitly associated with the container. systemd user services/scopes may manage the outer lifecycle; cgroups v2 provide resource accounting and limits. Neither systemd nor cgroups alone constitutes the container boundary.

Applications launched into a Context execute inside its container. Their process membership must be independently observable before creating ApplicationInstance. Contexts have distinct container identities and process populations. Active Context selection changes future launch defaults only.

## Dev Container architecture

The Dev Container specification and `devcontainer.json` are authoritative for standard configuration and retain native semantics. ORRERY adds namespaced, versioned Context extensions for persistent identity/lifecycle, data policy, isolation and desktop integration. Use the upstream CLI/ecosystem wherever possible; do not maintain a parallel schema. Staged implementation must publish a conformance matrix, and unsupported or policy-denied required settings must be reported and rejected.

## Native desktop integration

Container isolation and desktop usability must coexist through explicit mediation:
- Wayland access through a Context-aware compositor endpoint/proxy; no unrestricted host socket by default.
- File/document access through explicit mounts or XDG Desktop Portal mediation.
- PipeWire access scoped to required playback/capture functions.
- Clipboard, drag/drop and notifications with defined cross-boundary transfer semantics.
- D-Bus through portals or narrow proxies, not unrestricted session/system bus exposure.
- GPU/device exposure only when required, with documented security implications.
- Network access and port forwarding governed by explicit policy.

For each integration document granted authority, mediation point, direct device/socket exposure, failure behaviour and enforcement tests. Direct access that weakens isolation must be explicit and visible in effective-policy diagnostics.

## Failure behaviour

Container preparation or enforcement failure prevents launch. Missing required host/runtime support yields an explicit unsupported-host or policy-enforcement error. Optional integrations may degrade according to explicit policy; required integrations fail closed. Supervisor/runtime failure must not crash the compositor. Never silently widen host access or launch outside the container.

## Deferred implementation choices

Runtime adapter conformance, OCI image compatibility, rootfs construction, per-distro support matrix, exact portal/proxy implementation, GPU mediation strategy, Feature supply-chain policy and the staged Dev Container conformance matrix require technical spikes and ADRs. Docker Engine remains the initial runtime candidate; any alternative must pass the same conformance and isolation requirements. These choices do not reopen the foundational Context model.
