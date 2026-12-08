# ADR-0014: Hyrx as the Standard Application Messaging Framework

- **Status:** Accepted
- **Date:** 2026-12-04
- **Decision owners:** ORRERY architecture

## Context

ORRERY requires a consistent application-facing interface to its Window Manager services. The system has multiple execution and presentation domains: a Rust/Smithay compositor, a TypeScript/Node semantic runtime, Context-owned containers, terminal applications and graphical clients.

Ad hoc IPC per subsystem would create fragmented contracts, duplicated identity and authorisation mechanisms, and inconsistent application integration. Hyrx already targets local and network messaging and supports Unix-domain socket and shared-memory operation.

## Decision

Hyrx is ORRERY's standard messaging framework and application-facing service boundary.

1. Every Window Manager service intentionally made available to external applications MUST be exposed through a versioned Hyrx service contract.
2. Every application declaring itself ORRERY-integrated MUST use Hyrx for ORRERY-specific commands, queries, events and service access.
3. Unix-domain sockets are the preferred local transport where supported; shared memory may be used for suitable high-throughput or large-payload paths.
4. Node/TypeScript remains the canonical owner of domain services and persistent domain state.
5. Rust/Smithay remains the owner of native compositor facts and native execution. Hyrx-accessible compositor operations are mediated by authorised façades and bounded asynchronous command queues.
6. Wayland remains the native desktop protocol for surfaces, buffers, input, focus, outputs and window-system interoperability. Hyrx does not replace Wayland.
7. Arbitrary third-party Wayland applications are not required to implement Hyrx. They remain interoperable as ordinary Wayland clients.
8. Context containers receive only explicitly scoped and authorised Hyrx access; a host-wide control endpoint is not exposed indiscriminately.
9. Hyrx is transport and service invocation infrastructure, not canonical state, a database or a sandbox.

## Consequences

### Positive

- One standard application integration contract across ORRERY services.
- Consistent service discovery, versioning, identity, authorisation, errors and event semantics.
- OpenTUI management applications and the Strategic Interface can share the same service contracts.
- Local Unix socket and shared-memory transports avoid requiring a network broker for every local application interaction.
- External applications can use supported Window Manager services without importing internal runtime or compositor implementation details.

### Constraints and costs

- Hyrx bindings and transport support are required for ORRERY-integrated applications.
- The project must define peer identity, Context scoping, service authorisation, shared-memory lifecycle and failure semantics.
- Rust compositor integration must remain asynchronous and bounded; no Hyrx work may block frame/input/DRM paths.
- Service contracts require compatibility management, conformance tests and observability.
- Applications that do not implement Hyrx cannot use ORRERY-specific service APIs, though they remain ordinary Wayland clients.

## Rejected alternatives

- **Ad hoc IPC per subsystem:** fragments the application contract and duplicates security and compatibility mechanisms.
- **Wayland as the sole application service API:** conflates native window-system protocol with ORRERY domain semantics and would require inappropriate Wayland protocol extensions for unrelated services.
- **Direct database or runtime access:** leaks implementation details, bypasses domain validation and weakens authority boundaries.
- **Hyrx for every compositor operation:** would put messaging latency and failure into hot paths. Hyrx is the application-facing boundary; native work remains local to the compositor event loop.

## Validation required

- Unix-domain socket client/server operation across host and Context boundaries.
- Shared-memory transport bounds, ownership, synchronisation, backpressure and crash cleanup.
- Authenticated peer identity and Context/application binding.
- Service and operation authorisation, including cross-Context denial.
- Contract version negotiation and generated/maintained Rust and TypeScript clients.
- Command idempotency, long-running operation status and reconnect reconciliation.
- Compositor command queue boundedness and proof that rendering/input/DRM paths never block on Hyrx.
- Operation when Node/Hyrx is unavailable: compositor retains basic Wayland functionality.

## References

- [Messaging Architecture](../architecture/MESSAGING_ARCHITECTURE.md)
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [Desktop Component Model](../architecture/DESKTOP_COMPONENT_MODEL.md)
- [Terminal Hosting Architecture](../architecture/TERMINAL_HOSTING_ARCHITECTURE.md)


## Implementation clarification — HyrxCore and HyrxMQ

ORRERY's selected messaging stack is **HyrxCore/HyrxMQ**. Hyrx++ is not part of this project and must not be introduced as an ORRERY dependency or architectural assumption. HyrxCore provides the core messaging foundation; HyrxMQ provides the AMQP 0-9-1 broker interoperability path. Hyrx transports both service messages and, where workload characteristics justify it, application payload data. There is no universal requirement that payload bytes travel out-of-band. The transport for each payload class is selected using measured limits, throughput, latency, backpressure, integrity, authorization and recovery behaviour.

The existing preference for local Unix-domain socket or shared-memory paths is not a prohibition on HyrxMQ payloads. Wayland surface/buffer traffic and compositor frame-critical operations retain their native protocol and local ownership constraints; this does not prevent other application data, including suitable asset payloads, from being carried by Hyrx.
