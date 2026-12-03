# Context Integration Model

**Status:** Normative direction; implementation details remain subject to host validation  
**Purpose:** Define the boundary between ORRERY Contexts, Environment configuration and ordinary Linux desktop integration.

## 1. Design premise

ORRERY is in part a development-environment manager. The Dev Container model is a useful reference for declarative environment setup, reproducibility and lifecycle, but ORRERY is not required to implement the Dev Container specification and does not require Docker or OCI.

The core distinction is:

- **Context:** shared Linux execution domain.
- **Environment:** reusable configuration profile applied to a Context.
- **Workspace:** independent spatial presentation domain.
- **ApplicationInstance:** one invocation bound to one Context.

See [Context Execution Model](CONTEXT_EXECUTION_MODEL.md) for normative definitions.

## 2. Environment configuration

Environment profiles may define environment variables and optional shared configuration directories. They are configuration inputs, not general-purpose resource declarations.

The runtime resolves configuration into a versioned snapshot before launch. The snapshot records its source Environment revision(s), resolved values and applicable directory configuration, while ensuring secret values are not exposed in logs or ordinary inspection output.

Configuration directories should be read-only by default. Writable access must be explicit and should identify the intended persistence and sharing semantics. A directory used as configuration input does not create a general Resource object or sharing/reconciliation subsystem.

Secrets are not ordinary Environment values. Store secret material through a separate secret mechanism and inject it only at the necessary boundary. Redact values from logs, diagnostics, UI inspection and crash reports.

## 3. Native desktop integration

A Context-based execution model must remain usable as a Linux desktop. The implementation must investigate and document the practical integration requirements for:
- Wayland display and surface association.
- Keyboard and pointer input.
- Clipboard and primary-selection behaviour.
- File selection and document access.
- D-Bus/session activation.
- Audio and video through PipeWire.
- Notifications and URI handlers.
- GPU/render access.
- Host filesystem access and user-session services.

These are ordinary OS/compositor/session integration problems. They do not justify an application capability ontology, application capability registry, capability grant model or generic Host Capability Broker.

Use existing Linux and desktop mechanisms where appropriate: Wayland protocols, XDG Desktop Portal, PipeWire, D-Bus, systemd user services/scopes, kernel namespaces and access-control mechanisms. The exact integration must be validated against supported compositor, portal, session-manager and driver versions.

## 4. Context isolation and host interfaces

Context isolation is not synonymous with denying every host interface. Each host interface must be classified as:
- Shared directly by design.
- Exposed through a standard desktop protocol/service.
- Restricted by Linux policy.
- Not exposed.

This is a security and integration specification, not a runtime capability registry. Document the actual enforcement boundary and test it on supported hosts. Never infer enforcement from a UI toggle or a declarative request.

The first implementation should establish the smallest viable Context execution domain and the minimum desktop integrations required for a usable application journey. Avoid building a broker abstraction before a concrete integration requires one.

## 5. Dev Container lessons

Useful reference concepts:
- Declarative configuration and reproducible setup.
- Explicit lifecycle and rebuild semantics.
- Environment-variable configuration.
- Workspace folder/working-directory conventions.
- Optional lifecycle hooks and reusable setup features as future possibilities.

Not adopted as requirements:
- Docker/OCI implementation.
- Dev Container specification compatibility.
- A universal feature marketplace.
- Port forwarding, credential forwarding or device passthrough as default functionality.
- A generic resource model derived from bind mounts.
- A general capability broker.

## 6. Failure behaviour

- Required isolation that cannot be established must fail closed.
- Optional desktop integration may be unavailable with a clear degraded outcome.
- No integration failure may silently broaden filesystem, session, credential or device access.
- Runtime or broker failure must not disable basic compositor operation.
- The system must not claim an interface is mediated or restricted without evidence at the native enforcement boundary.

## 7. Deferred work

The following require concrete use cases and explicit decisions before implementation:
- Lifecycle hooks and reusable Context setup packages.
- Multiple Environment profile composition and precedence.
- Secret-provider integration.
- Context networking and port forwarding.
- Cross-Context clipboard/file transfer policy beyond standard desktop behaviour.
- Fine-grained device/GPU mediation.

No deferred item should be smuggled into the core ontology.
