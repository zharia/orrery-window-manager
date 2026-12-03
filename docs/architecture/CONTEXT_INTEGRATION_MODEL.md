# Context Integration Model

**Status:** Normative direction; implementation details subject to host validation.

## 1. Design premise

ORRERY combines spatial window management with development-environment management. Dev Containers are a reference for declarative setup and reproducibility, not a compatibility mandate. Docker/OCI are not required.

- **Context:** persistent shared Linux execution domain.
- **Environment:** reusable configuration profile applied to a Context.
- **Workspace:** independent spatial presentation/navigation domain.
- **ApplicationInstance:** one invocation bound to exactly one Context for its lifetime.

## 2. Environment configuration

Environment profiles may define environment variables and optional shared configuration directories. They are configuration inputs, not general-purpose resources.

Resolve configuration to a versioned snapshot before launch. Record source revisions and resolved non-secret values; never expose secret material in logs or inspection output. Editing a profile creates a new revision and does not mutate running processes.

Shared configuration directories are read-only by default. Writable access must be explicit and have documented persistence semantics. Secrets are separate from ordinary Environment values and require a distinct secret mechanism.

## 3. Native desktop integration

A Context-based desktop must investigate and validate:
- Wayland display and surface association.
- Keyboard and pointer input.
- Clipboard and primary selection.
- File selection and document access.
- D-Bus/session activation.
- Audio/video through PipeWire.
- Notifications and URI handlers.
- GPU/render access.
- Host filesystem and user-session services.

These are ordinary Linux desktop integration concerns. They do not justify an application capability ontology, application capability registry, capability grant model or generic Host Capability Broker.

Prefer existing Linux and desktop mechanisms: Wayland protocols, XDG Desktop Portal, PipeWire, D-Bus, systemd user scopes/services, kernel namespaces and access-control mechanisms. Validate against supported compositor, portal, session-manager and driver versions.

## 4. Context isolation and host interfaces

Classify each host interface as intentionally shared, exposed through a standard desktop protocol/service, restricted by Linux policy, or unavailable. Document actual enforcement boundaries and test them on supported hosts. A UI setting or declarative request is not proof of enforcement.

Start with the smallest viable Context execution domain and the minimum integrations needed for a usable first journey. Do not build a broker abstraction before a concrete integration requires one.

## 5. Dev Container lessons

Useful references: declarative configuration, reproducible setup, explicit lifecycle/rebuild semantics, environment variables, working-directory conventions, and potentially lifecycle hooks/features in future.

Not adopted as requirements: Docker/OCI, Dev Container compatibility, feature marketplace, default port/credential/device forwarding, generic resource model derived from bind mounts, or generic capability broker.

## 6. Failure behaviour

Required isolation that cannot be established fails closed. Optional integration may be unavailable with a clear degraded outcome. No failure may silently broaden filesystem, session, credential or device access. Runtime/broker failure must not disable basic compositor operation. Never claim mediation or restriction without native-boundary evidence.

## 7. Deferred work

Lifecycle hooks, reusable setup packages, multiple Environment composition, secret-provider integration, networking/port forwarding, cross-Context transfer policy and fine-grained device/GPU mediation require concrete use cases and explicit decisions. None belongs in the core ontology.
