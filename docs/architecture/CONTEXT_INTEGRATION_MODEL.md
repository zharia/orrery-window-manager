# Context Integration Model

**Status:** Normative direction; implementation details subject to host validation.

ORRERY combines spatial window management with development-environment management. Dev Containers are a reference for declarative setup and reproducibility, not a compatibility mandate. Docker/OCI are not required.

- **Context:** persistent shared execution and lifecycle domain.
- **Environment:** reusable configuration profile applied to a Context.
- **Workspace:** independent spatial presentation/navigation domain.
- **LaunchAttempt:** invocation request and evidence-backed outcome.
- **ApplicationInstance:** confirmed invocation bound to exactly one Context.

## Environment configuration

Environment profiles may define environment variables and optional shared configuration directories. They are configuration inputs, not general-purpose resources. Resolve configuration to a versioned immutable snapshot before launch. Editing a profile creates a new revision and does not mutate running processes.

Initial implementation supports one Environment reference per Context; no inheritance or composition. Shared configuration directories are read-only by default. Secrets are separate from ordinary Environment values and require a distinct secret mechanism. Never expose secret material in logs or inspection output.

## Context Supervisor and process population

Use one long-lived Context Supervisor per active Context, managed as a systemd user service/scope. It launches applications as descendants, passing the resolved Environment snapshot. A Context-owned cgroup v2 groups its process population and supports lifecycle/resource accounting and optional resource limits.

The initial implementation deliberately does not create per-Context user, mount, PID, network, IPC or UTS namespaces. Contexts share the logged-in UID, host filesystem view, host namespaces and ordinary desktop session interfaces: D-Bus, Wayland, PipeWire, clipboard, GPU and notifications.

This is an operational execution/lifecycle boundary, not a security sandbox. Applications in different Contexts retain the user's authority and can generally access the same host resources. Do not advertise hostile-code isolation or treat cgroups as access control. Per-Context security isolation requires a separate threat model, ADR and native enforcement tests.

If required systemd/cgroup process ownership cannot be established, fail Context-managed launch explicitly. A direct-supervisor fallback is allowed only if it proves deterministic process ownership and shutdown.

## Native desktop integration

Wayland display/surface association, keyboard/pointer input, clipboard/primary selection, file selection/document access, D-Bus/session activation, PipeWire audio/video, notifications/URI handlers, GPU/render access and host filesystem/user-session services are ordinary desktop integration concerns.

Use established Linux mechanisms and protocols. These integrations do not justify an application capability ontology, registry, grant model or generic Host Capability Broker.

## Dev Container lessons

Useful references: declarative configuration, reproducible setup, explicit lifecycle/rebuild semantics, environment variables and working-directory conventions. Lifecycle hooks/features may be reconsidered later.

Not adopted: Docker/OCI, Dev Container compatibility, feature marketplace, default port/credential/device forwarding, generic resource model derived from bind mounts, or generic capability broker.

## Failure behaviour

A Context Supervisor failure is explicit and reconciled; it must not crash the compositor. A host lacking required supervision/cgroup support must not silently launch with weaker guarantees. Optional desktop integration may be unavailable with a clear degraded outcome. Do not claim security mediation or restriction without native-boundary evidence.

## Deferred work

Per-Context security namespaces/sandboxing, lifecycle hooks, reusable setup packages, multiple Environment composition, secret-provider integration, networking/port forwarding, cross-Context transfer policy and fine-grained device/GPU mediation require concrete use cases and explicit decisions. None belongs in the initial Context model.
