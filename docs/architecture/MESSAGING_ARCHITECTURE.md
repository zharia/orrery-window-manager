# Messaging Architecture

**Status:** Accepted architectural direction; Hyrx capability validation and runtime implementation remain pending  
**Governing decisions:** [ADR-0014](../decisions/ADR-0014-hyrx-standard-application-messaging.md), [ADR-0015](../decisions/ADR-0015-hierarchical-context-messaging.md)

## 1. Purpose and governing model

HyrxCore and HyrxMQ are ORRERY's messaging stack and application-facing service boundary. HyrxCore provides the core messaging/runtime foundation; HyrxMQ provides the brokered AMQP 0-9-1 interoperability adapter. ORRERY uses HyrxCore/HyrxMQ, not Hyrx++. The stack provides typed commands, queries, events, service discovery and coordination for ORRERY-integrated applications and services.

The messaging topology is hierarchical and security-partitioned:

1. **One host-global Hyrx broker** provides the host/system-wide messaging domain.
2. **One independent Hyrx broker per Context** provides that Context's local messaging domain.
3. **One host-controlled Context Gateway per Context** mediates all authorised traffic between that Context broker and the global broker.

A Context broker is not a tenant namespace inside the global broker. It is a separate broker instance and failure/resource boundary. A Context-local application connects to its own Context broker, never directly to the host-global broker. Global services and host applications connect to the global broker.

The gateway is an explicit policy enforcement and forwarding component, not a transparent unrestricted bridge. No broker has implicit authority to access another broker's queues, services or messages.

This is a target logical architecture, not a claim that HyrxMQ currently implements every desired broker topology feature. Validate independent broker instances, gateways and forwarding against actual HyrxCore/HyrxMQ capabilities; do not infer clustering, federation or forwarding support from basic AMQP interoperability.

## 2. Protocol boundaries

| Boundary | Mechanism | Responsibility |
|---|---|---|
| Native desktop protocol | Wayland | Surfaces, buffers, input, focus, outputs and window-system interaction |
| ORRERY application/service protocol | HyrxCore contracts over HyrxMQ where brokered interoperability is required | Domain commands, queries, events, discovery and coordination; payload transfer is permitted where suitable |
| Cross-broker boundary | Context Gateway | Explicit, authenticated, policy-controlled message forwarding |
| Native compositor command bridge | Bounded asynchronous adapter/queue | Deliver authorised native operations to Smithay and report compositor facts |

Hyrx MUST NOT replace Wayland or require arbitrary third-party Wayland applications to implement Hyrx. GTK, Qt and other ordinary Wayland clients remain interoperable without Hyrx. ORRERY-integrated applications use Hyrx for ORRERY-specific services.

Terminal I/O, PTY control, rendering, input events and frame scheduling do not become Hyrx service calls merely because an application uses Hyrx for management operations.

## 3. Broker domains and ownership

### 3.1 Global broker

The global broker carries host-wide service traffic and explicitly exported Context traffic. Global service ownership remains with the relevant subsystem; the broker does not become the domain authority.

Initial global service domains:

- Context catalogue, identity and lifecycle orchestration.
- Environment profile catalogue and source revision management.
- Workspace and global presentation policy.
- Global application catalogue and launch coordination.
- Host configuration and system administration.
- Global operations, diagnostics, audit and monitoring.
- Compositor-facing service façades and native presentation coordination.
- Service discovery and global policy.

The Context Manager is global: it creates, configures, starts, stops and destroys Contexts. It may provision and supervise a Context-local broker, but does not thereby own that broker's local application state.

### 3.2 Context-local broker

Each Context broker is the local messaging authority for applications and services executing within that Context. It supports Context-local service discovery, local application coordination, automation, development tooling and other explicitly Context-owned services.

A Context broker MUST NOT possess host credentials or direct authority over the global broker. It is considered untrusted from the host's perspective: Context root may control or compromise its local broker. The host gateway MUST NOT accept a Context broker's self-asserted Context identity, principal or authorisation decision as proof.

A Context broker is lifecycle-associated with its Context. It may be healthy or unhealthy independently of the container's running state. ORRERY-integrated application launch requiring Hyrx MUST wait for the broker's readiness; ordinary non-integrated processes need not.

### 3.3 Context Gateway

A host-side gateway is provisioned for each Context. It binds the Context broker to the global messaging domain under a host-established identity and policy.

The gateway MUST:

- Establish the Context-to-gateway relationship from trusted runtime provisioning, not client-supplied identifiers.
- Authenticate both sides and enforce an explicit direction and allowlist for every forwarded contract/operation/event.
- Validate schema and supported contract version, size, deadline, rate and resource limits.
- Apply caller identity and Context-scoped authorisation at the host boundary.
- Preserve end-to-end correlation and causation while adding gateway-controlled forwarding provenance.
- Prevent loops, reflection, spoofed origin metadata and arbitrary reply routing.
- Audit privileged, rejected and policy-sensitive forwarding.
- Revoke forwarding promptly when the Context stops, is quarantined or loses its trusted runtime binding.

The gateway is not a general-purpose network router and MUST NOT provide arbitrary broker-to-broker connectivity.

## 4. Traffic scopes and isolation

Every message is classified by visibility:

| Scope | Meaning | Default handling |
|---|---|---|
| Context-local | Relevant only inside one Context | Remains on that Context broker |
| Exported | Explicitly permitted to cross the Context boundary | Forwarded only by its gateway under a matching policy |
| Global | Host/system-wide service traffic | Remains on the global broker unless an explicit Context target is authorised |

Context A to Context B communication is denied by default. Where cross-Context collaboration is required, applications call an authorised global service or use a separately approved, narrowly scoped mediated grant. Direct broker links between Contexts are not the default design.

A Context identifier MUST NOT be trusted merely because it appears in a payload or routing key. The gateway selects the target Context from its trusted provisioning/binding and policy. A client cannot select an arbitrary destination broker by crafting a routing key.

## 5. Logical exchanges and routing

The following names describe logical message planes, not an assumption that every AMQP feature is supported. HyrxMQ's AMQP 0-9-1 baseline has passed independent Node/amqplib and Rust/Lapin interoperability for exchange/queue declaration, binding, publish/consume, acknowledgements and publisher confirms. Do not infer support for untested features such as clustering, federation, topic wildcards or arbitrary consumer multiplexing.

### 5.1 Global broker planes

| Logical plane | Suggested pattern | Purpose |
|---|---|---|
| `global.commands` | Direct | Commands consumed by global service owners |
| `global.queries` | Direct | Queries consumed by global service owners |
| `global.events` | Topic/pub-sub | Global event distribution |
| `global.forwarding` | Explicit ingress/egress endpoints | Gateway-mediated Context traffic |

### 5.2 Each Context broker planes

| Logical plane | Suggested pattern | Purpose |
|---|---|---|
| `context.commands` | Direct | Commands consumed by local service owners |
| `context.queries` | Direct | Queries consumed by local service owners |
| `context.events` | Topic/pub-sub | Context-local event distribution |
| `context.forwarding` | Explicit ingress/egress endpoints | Gateway-mediated global traffic |

The same logical plane names may be reused inside each isolated broker because each broker is a separate namespace. The broker identity and trusted gateway binding identify the domain; do not encode a Context UUID into every routing key.

### 5.3 Routing-key convention

Use a stable, versioned, domain-oriented convention:

`<class>.<scope>.<domain>.<operation-or-aggregate>.<action>.v<major>`

Examples:

- `cmd.global.contexts.lifecycle.start.v1`
- `qry.global.workspaces.list.v1`
- `evt.global.contexts.lifecycle.started.v1`
- `cmd.local.automation.execute.v1`
- `qry.local.discovery.services.list.v1`
- `evt.local.applications.lifecycle.started.v1`

Message class is `cmd`, `qry` or `evt`; scope is `global` or `local`. The gateway's forwarding contract is separately declared and authorised. A routing key is a dispatch hint, never an authorisation token.

Do not put Context IDs, Workspace IDs, application IDs, user-supplied destinations, secrets or other high-cardinality identity into routing keys. Put resource identity in the typed envelope/payload and validate it against the authenticated principal and broker binding.

### 5.4 Queue/consumer topology

Queues are owned by service consumers, not by individual operations or Context instances. Illustrative logical consumer endpoints:

**Global service owners**
- `global.commands.contexts`
- `global.commands.workspaces`
- `global.commands.applications`
- `global.commands.configuration`
- `global.queries.contexts`
- `global.queries.workspaces`
- `global.queries.system`
- `global.queries.operations`
- `global.forward.context-ingress`
- `global.forward.context-egress`

**Within each Context broker**
- `ctx.commands.applications`
- `ctx.commands.automation`
- `ctx.commands.local-services`
- `ctx.queries.applications`
- `ctx.queries.discovery`
- `ctx.queries.local-services`
- `ctx.forward.global-ingress`
- `ctx.forward.global-egress`
- `ctx.events.audit`

These are examples, not a requirement to create all queues at bootstrap. Provision only queues for implemented service owners and declared subscriptions. Do not create queues per operation, application, or Context on the global broker. A Context's broker-local queues naturally belong to that broker's lifecycle.

For competing service workers, multiple consumers may share a work queue only where Hyrx's delivery semantics support that pattern. Event subscribers generally require independent delivery/subscription state; do not accidentally make independent consumers compete for a single copy of an event.

## 6. Message forwarding contract

Forwarding is an explicit protocol between a Context Gateway and the two broker domains. It is not automatic exchange mirroring.

### 6.1 Global-to-Context ingress

1. A global service or authorised global client submits a request to a global service contract.
2. The global service authorises the caller and resolves the target Context from authoritative state.
3. The gateway validates that the Context is active, its broker binding is current, and the requested operation is exported to that Context.
4. The gateway applies schema/version, policy, deadline, quota and duplicate checks.
5. The gateway forwards the request to the permitted Context-local service endpoint.
6. The Context service independently validates the operation within its local authority.
7. The response returns through the gateway-managed correlation route; the Context client cannot nominate an arbitrary reply endpoint.

### 6.2 Context-to-global egress

1. A Context application requests a global service through its local broker.
2. The Context gateway receives only traffic addressed to its explicitly provisioned egress interface.
3. The gateway derives Context identity from its host-side binding, not from the message body.
4. The gateway checks the egress allowlist, caller identity evidence, operation policy, quota and deadline.
5. The global service authenticates and authorises the effective caller/Context again. Gateway passage is not a grant of service authority.
6. The result returns only through the gateway-managed reply route.

### 6.3 Event export

Events are local by default. A Context event is exported only when a global subscription/policy explicitly permits that event contract and scope. No wildcard export of all Context events is permitted.

An exported event retains its original Context origin as trusted gateway-attested provenance. A global service that derives a new aggregate/system event publishes a distinct event with its own producer identity and causation reference; it must not disguise the derived event as a Context-originated event.

### 6.4 Forwarding metadata and loop prevention

Preserve end-to-end message ID, correlation ID, causation ID, contract/version, deadline and idempotency key. The gateway adds protected metadata including:

- Gateway identity and policy revision.
- Authenticated origin broker/domain and destination domain.
- Host-established Context binding, where applicable.
- Forwarding direction and hop count.
- Trace/visited-domain information and forwarding decision reference.

Forwarding metadata is gateway-owned and cannot be overwritten by the client. Enforce a small maximum hop count (normally one gateway crossing for Context/global traffic), reject repeated/visited destinations, and never forward a message back to its origin. No implicit transitive forwarding is allowed.

### 6.5 Acknowledgement boundaries

A successful send/forward acknowledgement is not proof that the target service completed the operation. Distinguish at least:

1. Source broker accepted the message.
2. Gateway accepted and authorised the forwarding attempt.
3. Destination broker accepted the message.
4. Target service accepted/rejected the operation.
5. Long-running operation completed/failed.

Expose operation IDs and status for long-running work. Preserve idempotency across retries and gateway restarts. The exact acknowledgement vocabulary and guarantees must be mapped to Hyrx's actual transport semantics before implementation.

## 7. Identity and security

The effective principal must be grounded in OS peer credentials and trusted launch/runtime evidence. A client-supplied principal, Context ID, role, scope or forwarding origin is untrusted input.

- Global services enforce authorisation on every operation.
- Context services enforce local policy and must not assume all local clients are equally trusted.
- The gateway enforces the host-side Context boundary and independently validates all forwarded messages.
- The global service re-authorises egress requests; gateway acceptance is not authorisation.
- Context broker compromise must not yield global broker credentials, host control-plane authority or another Context's messages.
- Container endpoint exposure is scoped; do not mount an unrestricted global control socket into Contexts.
- Revoke broker credentials, routes and gateway bindings on Context stop, deletion, quarantine or identity change.
- Apply message-size limits, quotas, rate limits, connection limits and backpressure per broker and per forwarding relationship.
- Audit privileged/destructive operations and security-relevant forwarding decisions.
- Redact secrets and sensitive payload fields from logs.

Hyrx is not itself a sandbox. Container isolation, OS permissions and host-side gateway enforcement remain foundational.

## 8. Broker placement and lifecycle

A Context broker belongs to the Context execution domain and is managed as part of Context provisioning/lifecycle. The Context Manager owns lifecycle orchestration; the broker does not own Context identity or lifecycle authority.

The gateway remains host-side and holds only the minimum credentials needed for its own broker connections and forwarding policy. It does not delegate host credentials into the Context.

The exact Context broker placement (inside the Context container, a dedicated sidecar/container, or another isolated execution unit) depends on Hyrx's runtime and transport capabilities. The selected placement must preserve the Context security boundary and prevent Context root from acquiring host gateway credentials. A broker process merely sharing a Context namespace is not automatically a sufficient boundary if its host-side credentials or mounts are exposed.

The design must validate:
- Independent broker instance and namespace lifecycle.
- Unix socket ownership/permissions and peer credentials across namespaces.
- Whether shared memory is local to a broker instance and how cross-boundary transfer works.
- CPU, memory, connection, queue and message quotas.
- Broker readiness, health, restart and graceful shutdown.
- Credential provisioning, rotation and revocation.
- Gateway availability and safe re-establishment after restart.

Do not weaken isolation to reduce per-broker resource cost. Measure broker overhead and establish practical Context scale limits.

## 9. Failure model

| Failure | Required behaviour |
|---|---|
| One Context broker fails | That Context's Hyrx integration degrades; other Contexts and global broker continue |
| One Context gateway fails | That Context's local messaging continues; global forwarding pauses |
| Global broker fails | Context-local messaging continues; global services/integration degrade |
| Context stops | Its broker and gateway binding are stopped/revoked; other Contexts are unaffected |
| Context broker is compromised | Treat all its claims/messages as untrusted at the host gateway; no lateral access |
| Context floods its broker | Per-Context quotas/backpressure prevent starvation of other Contexts |
| Node runtime fails | Brokers may remain available, but authoritative global domain services are unavailable |
| Compositor/Hyrx unavailable | Compositor retains basic Wayland operation; no hot path waits for messaging |
| Gateway restarts | Re-authenticate binding, reconcile in-flight work, reject stale credentials and prevent duplicate effects |

Broker health, gateway health, Context container health and global service health are distinct observations. Do not equate a running container with a healthy broker or a connected broker with healthy domain services.

## 10. Reliability, consistency and event semantics

Delivery guarantees must be specified per Hyrx message class and transport. Design for duplicate delivery unless Hyrx proves stronger semantics end-to-end. Commands that may be retried require idempotency keys or explicit duplicate handling. Queries have deadlines and bounded resource use. Events define ordering scope, retention/replay and gap detection.

Node remains the canonical owner of global domain state. Use an outbox or equivalent atomic publication mechanism where a committed domain change must reliably produce an event. Context-local services own only their explicitly local state. Forwarding does not make a Context's state authoritative globally.

Clients reconnect, renegotiate contracts and reconcile from authoritative snapshots after gaps or broker restarts. Long-running commands return operation identifiers; acceptance is not completion.

## 11. Compositor integration

Rust/Smithay owns native compositor facts and native operations. Global Hyrx compositor façades translate authorised semantic requests into bounded asynchronous commands consumed by the compositor event loop. The compositor reports observed outcomes asynchronously.

The compositor MUST NOT synchronously wait for the global broker, Context broker, gateway, Node, persistence or container operations in frame, input, renderer or DRM/KMS paths. Context-local applications do not receive direct privileged compositor broker access; they use authorised global service contracts where such functionality is exposed.

The compositor must retain basic Wayland functionality if Node, Hyrx or a gateway is unavailable.

## 12. Service catalogue and contracts

The global and Context-local service catalogues are logically distinct. The global catalogue advertises global services and only those Context service contracts explicitly exported under policy. A Context catalogue describes only services visible within that Context.

Every service contract declares:
- Stable service and operation identifiers.
- Contract/schema version and compatibility policy.
- Owning subsystem and authoritative state owner.
- Message class and request/response/event schema.
- Visibility scope: local, exported or global.
- Required principal, Context binding and authorisation rules.
- Idempotency, retry, timeout, ordering and delivery semantics.
- Forwarding eligibility and permitted direction, if any.
- Long-running operation/progress semantics.
- Error taxonomy, observability and deprecation policy.

The catalogue is not a broker-topology dump. Internal queues and bindings are implementation details, not public service discovery.

## 13. Initial Hyrx capability audit and implementation gates

Before selecting a physical topology or writing broker orchestration, inspect and test Hyrx for:

1. Independent broker instances with separate exchange/queue/binding namespaces.
2. Supported inter-broker transport across host/container boundaries.
3. Native forwarding/federation capability versus the need for an ORRERY gateway bridge.
4. Request/reply correlation and acknowledgement semantics across a bridge.
5. Per-broker and per-connection resource quotas and backpressure.
6. Shared-memory scope, ownership, lifecycle and cross-process/cross-container behaviour.
7. Unix socket permissions and peer-credential access across namespaces.
8. Broker startup/shutdown, health, restart and clean Context lifecycle integration.
9. Actual delivery, ordering, durability, routing and subscription semantics beyond the already-tested HyrxMQ AMQP baseline; do not infer unsupported AMQP features from terminology.
10. Isolation under Context-root compromise and gateway credential protection.

The first technical spike must demonstrate two isolated Context brokers, one global broker and two independent gateways. It must prove local traffic isolation, denied cross-Context traffic, explicit authorised ingress/egress, correlation-safe replies, loop prevention, quotas and independent failure/restart. Record measured resource cost.

If Hyrx cannot provide the required broker isolation or transport semantics, revise the physical deployment while preserving the logical security model. Do not silently collapse Context brokers into namespaces on the global broker.

## 14. Non-goals

- Replacing Wayland, PTY or terminal protocols.
- Requiring ordinary third-party Wayland clients to use Hyrx.
- Treating routing keys, broker possession or gateway passage as authorisation.
- Transparent unrestricted broker federation or wildcard Context event export.
- Direct Context-to-Context broker links by default.
- Exposing host-wide control sockets or credentials inside Contexts.
- Making Hyrx the canonical database or domain state store.
- Routing compositor frame/input/DRM hot paths through brokers.
- Assuming AMQP exchange/queue semantics until verified against Hyrx.

## Related documents

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Context Execution Model](CONTEXT_EXECUTION_MODEL.md)
- [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md)
- [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md)
- [ADR-0014: Hyrx Standard Application Messaging](../decisions/ADR-0014-hyrx-standard-application-messaging.md)
- [ADR-0015: Hierarchical Context Messaging](../decisions/ADR-0015-hierarchical-context-messaging.md)


## 14. Payload transport policy

Hyrx is not restricted to control-plane messages or opaque references. **Payload data MAY travel through HyrxMQ** when the message size, throughput, latency and delivery semantics suit the workload. A payload is not required to be moved through a separate data plane merely because it is large or binary.

Transport choice is a workload decision:

- Small commands, queries, events and metadata naturally use ordinary Hyrx messages.
- Bulk or streaming payloads may use HyrxMQ when bounded message/frame sizes, throughput, memory use, backpressure, acknowledgement and retry semantics are acceptable.
- A direct local asset path, shared-memory region, file descriptor or other out-of-band transfer may be preferable for particular local high-volume workloads, but is an optimisation/alternative—not a project-wide prohibition on Hyrx payloads.
- If a payload is chunked, define chunk identity/order, integrity verification, bounded reassembly, cancellation, expiry and partial-transfer cleanup. Do not assume AMQP delivery alone provides an atomic multi-message payload transfer.
- Preserve authorization, provenance, content integrity and resource limits regardless of transport.

For OpenVDB assets, retain the current resolver/staging path as the local-file loading implementation while evaluating HyrxMQ payload delivery as a valid alternative for remote/distributed asset delivery or other workflows. Compare real asset sizes and workloads before selecting the default. The resolver's SHA-256 remains the integrity authority for staged files; if Hyrx transports the bytes, verify the received payload before native decoding.
