# Messaging Architecture

**Status:** Accepted architectural direction; protocol and runtime implementation remain pending  
**Decision:** [ADR-0014](../decisions/ADR-0014-hyrx-standard-application-messaging.md)

## 1. Purpose

Hyrx is ORRERY's standard messaging framework and application-facing service boundary. It provides a consistent way for ORRERY-integrated applications and services to discover and invoke Window Manager services, exchange typed events and coordinate across process boundaries.

Hyrx is not merely an optional event bus. Every Window Manager service intentionally exposed to external applications MUST be accessible through a versioned Hyrx service contract. Every application declaring itself ORRERY-integrated MUST use Hyrx for ORRERY-specific service access.

## 2. Scope and interoperability

Three boundaries remain distinct:

| Boundary | Mechanism | Responsibility |
|---|---|---|
| Native desktop protocol | Wayland | Surfaces, buffers, input, focus, output and window-system interaction |
| ORRERY application/service protocol | Hyrx | Domain commands, queries, events, service discovery and coordination |
| Internal native command bridge | Bounded adapter/queue | Deliver authorised native operations to Smithay and report compositor facts |

Hyrx MUST NOT replace Wayland or require arbitrary third-party Wayland applications to implement Hyrx. Existing GTK, Qt and other Wayland clients remain ordinary interoperable clients. An application may be a valid Wayland client without being ORRERY-integrated. ORRERY-aware applications use Wayland for native desktop interaction and Hyrx for ORRERY-specific semantics and services.

Terminal I/O, PTY control, rendering, input events and frame scheduling do not become Hyrx service calls merely because the application uses Hyrx for management operations.

## 3. Transport

Hyrx transport is selected independently of service semantics.

- Unix-domain sockets are the preferred local connection mechanism where supported.
- Shared memory may be used for high-throughput or large-payload transfer where Hyrx supports it.
- The transport implementation may use an appropriate combination of socket control and shared-memory data paths.
- A transport fallback MUST preserve message semantics, identity, ordering guarantees where specified, delivery guarantees and error behaviour.
- The system MUST NOT assume that shared memory is automatically faster or appropriate for every message.

Shared-memory transport contracts MUST define allocation and ownership, bounds, lifetime, synchronisation, memory visibility, backpressure, crash cleanup, stale-region handling and resource quotas. Shared memory is a data transport, not an authority grant. Clients MUST NOT be able to nominate arbitrary host memory or access memory outside the explicitly mapped region.

## 4. Service ownership and exposure

Node/TypeScript owns canonical domain services and persistent domain state. Hyrx exposes service contracts; it does not move canonical ownership into the broker or client.

Rust/Smithay owns native compositor facts and native operations. Services that expose compositor functionality are implemented as authorised Hyrx façades/adapters. These translate semantic requests into bounded asynchronous native commands and publish compositor-observed results. The compositor MUST NOT synchronously wait for Hyrx, Node, persistence or container operations in frame, input, renderer or DRM/KMS paths.

The service catalogue MUST identify, for each service:
- Stable service and operation identifiers.
- Contract and schema version.
- Owning subsystem and authoritative state owner.
- Commands, queries and event streams.
- Input/output schemas and error taxonomy.
- Required identity and authorisation policy.
- Idempotency, retry and timeout semantics.
- Long-running operation and progress semantics.
- Compatibility and deprecation policy.

All externally supported Window Manager services MUST be represented in this catalogue and accessible over Hyrx. Internal implementation modules need not be exposed as public services.

## 5. Initial service domains

The initial public service catalogue should cover:

| Domain | Examples |
|---|---|
| System and capabilities | Host facts, runtime health, hardware/graphics status, supported integrations |
| Context | Create, inspect, validate, resolve, start, stop, rebuild, delete |
| Environment profiles | Discover, inspect, validate, compare source revisions, adopt |
| Workspace | Create, inspect, select, move window, query presentation state |
| Applications | Discover, launch, inspect LaunchAttempt and ApplicationInstance, terminate |
| Processes | Query confirmed process membership and resource observations |
| Terminal sessions | Create, attach, detach, resize and inspect ORRERY-managed sessions |
| Configuration | Read, validate, update, export and import permitted settings |
| Launcher and interaction | Query command catalogue, inspect/update gesture and invocation profiles |
| Operations | Health, structured events, diagnostics, operation status and progress |
| Native presentation | Supported focus/window/output operations and observed native state, through compositor adapters |

This is a service-domain inventory, not a commitment to one daemon per row. Services may be composed within the Node runtime or exposed by native adapters according to ownership and latency requirements.

## 6. Application integration contract

An ORRERY-integrated application MUST:
- Connect through an explicitly provided Hyrx endpoint/transport configuration.
- Negotiate supported protocol and contract versions.
- Establish an authenticated application/process identity.
- Receive only the service scopes authorised for its execution Context and session.
- Use typed Hyrx commands and queries for ORRERY operations.
- Subscribe to relevant events and tolerate disconnect/reconnect.
- Reconcile state from authoritative snapshots after reconnect or event gaps.
- Handle unsupported operations and version mismatches explicitly.
- Avoid direct database, container-runtime, compositor-internal or privileged host access.

Applications MUST NOT treat client-side visibility, a menu entry or possession of a service name as authorisation. Service owners enforce authorisation on every operation.

An application that does not implement Hyrx remains a normal Wayland application; it simply does not claim ORRERY-integrated service functionality.

## 7. Identity, Contexts and security

Hyrx connection identity must be grounded in operating-system peer credentials and trusted launch/runtime evidence, not a client-supplied Context ID. The service layer determines the effective application identity, Context association and session scope.

Context containers receive only explicitly provisioned Hyrx access. The design must decide whether access is provided through a Context-specific proxy, brokered endpoint, scoped credentials or another mechanism supported by Hyrx. Do not expose an unrestricted host control socket inside every container.

The security model MUST address:
- Unix peer credential verification and process identity.
- Context/application/session binding and revocation.
- Per-service and per-operation authorisation.
- Container-to-host boundary and endpoint exposure.
- Resource quotas, rate limits and denial-of-service resistance.
- Message size and shared-memory bounds.
- Secret handling and redaction.
- Audit provenance for privileged and destructive operations.
- Broker/runtime restart and stale identity invalidation.

Hyrx is not itself a sandbox. Container isolation and OS permissions remain foundational.

## 8. Reliability and consistency

Hyrx delivery semantics must be explicitly documented per message class. A client must not infer that a command was executed merely because it was sent or accepted.

Long-running operations return an operation identifier and expose progress/status events. Clients reconnect and query authoritative operation state rather than assuming an uninterrupted event stream. Commands that may be retried define idempotency keys or safe duplicate handling. Event streams define ordering scope, replay/retention limits and gap detection.

The canonical database remains owned by Node. Hyrx messages and transient transport buffers are not durable state. Domain mutations are committed by the authoritative service owner before a success result claims durable completion.

## 9. Compositor independence and latency

The compositor must remain able to provide basic Wayland desktop operation if Hyrx, Node or the brokered service layer is unavailable.

- No synchronous Hyrx calls in frame, render, input, DRM/KMS or surface-commit hot paths.
- Native operations are submitted through bounded asynchronous queues.
- Queue saturation and service unavailability have explicit error/degradation behaviour.
- Native facts are reported asynchronously and reconciled by the runtime.
- No database access from the compositor.

Hyrx may be the standard application-facing API for native compositor services without becoming the compositor's internal frame-loop mechanism.

## 10. Versioning and evolution

Service and message schemas are explicitly versioned. Additive compatible changes should be preferred; breaking changes require a new supported contract version and a migration/deprecation period. Clients negotiate versions at connection or service discovery. Unknown required fields, unsupported versions and unavailable operations fail explicitly rather than being silently reinterpreted.

Language-specific bindings may be generated or maintained for Rust, TypeScript and other supported application languages. Bindings are clients of the Hyrx contract; they must not become competing sources of schema truth.

## 11. Observability and testing

The implementation must provide:
- Service discovery and contract introspection.
- Connection and peer-identity diagnostics.
- Request correlation IDs and structured error reporting.
- Operation progress and event-gap visibility.
- Transport metrics, queue depth and shared-memory usage.
- Contract compatibility and conformance tests.
- Reconnect, broker/runtime restart and stale-handle tests.
- Cross-Context authorisation and isolation tests.
- Fuzzing/validation for untrusted message and shared-memory metadata.

## 12. Non-goals

- Replacing Wayland or PTY/terminal protocols.
- Making every Linux desktop application a Hyrx client.
- Making Hyrx the canonical database or domain state store.
- Routing every local function call or compositor hot-path operation through a broker.
- Exposing internal implementation modules as public APIs.
- Treating shared memory as a security boundary or permission grant.
- Assuming every service must be a separate process or broker deployment.

## 13. Implementation status

This document establishes the architecture. It does not claim that Hyrx transport integration, service catalogue, identity propagation, Context-scoped access, bindings or compositor adapters are implemented. Those require explicit technical spikes and acceptance tests.

## Related documents

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md)
- [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md)
- [Context Execution Model](CONTEXT_EXECUTION_MODEL.md)
- [ADR-0014: Hyrx Standard Application Messaging](../decisions/ADR-0014-hyrx-standard-application-messaging.md)
