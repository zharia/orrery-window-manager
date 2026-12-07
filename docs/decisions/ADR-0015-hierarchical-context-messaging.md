# ADR-0015: Hierarchical Context Messaging and Explicit Forwarding

- **Status:** Accepted architectural direction; physical Hyrx feasibility is an implementation gate
- **Date:** 2026-12-04
- **Decision owners:** ORRERY architecture
- **Supersedes:** No; refines ADR-0014

## Context

ADR-0014 established Hyrx as ORRERY's standard application messaging framework, but a single shared broker/fabric does not by itself establish the isolation boundary required between independent Contexts. Contexts are distinct containerised execution domains. A compromised or noisy Context must not gain access to another Context's messages, host control services or broker credentials.

The architecture also needs explicit global messaging, controlled host-to-Context requests, Context-to-host service access, event export, request/reply correlation, forwarding provenance and failure isolation. Merely placing a Context identifier in a message envelope or routing key does not provide broker isolation.

## Decision

Adopt a hierarchical, broker-per-security-domain topology:

1. A single host-global Hyrx broker provides global messaging.
2. Each Context receives its own independent Hyrx broker instance and namespace.
3. A host-controlled Context Gateway mediates all traffic between each Context broker and the global broker.
4. Context-local applications connect only to their own Context broker. Global applications/services connect to the global broker.
5. Context-to-Context communication is denied by default. Legitimate collaboration is mediated through an authorised global service or a separately approved narrow grant.
6. Context/global forwarding is explicit, directional, allowlisted, authenticated, audited and bounded. It is not unrestricted federation or transparent exchange mirroring.
7. Context identity at the host boundary is derived from trusted gateway provisioning and runtime evidence, never from a Context-supplied identity claim.
8. The global service re-authorises forwarded Context requests. Gateway acceptance does not itself grant authority.
9. Context-local messaging must continue where possible during global broker or gateway failure. Failure of one Context broker must not impair other Contexts.
10. The compositor remains independent of broker availability for its basic Wayland and DRM/KMS operation.

The logical exchanges, routing conventions, queue ownership, message envelope, forwarding flow, acknowledgement boundaries, lifecycle, failure model and Hyrx capability audit are specified in [Messaging Architecture](../architecture/MESSAGING_ARCHITECTURE.md).

## Logical topology

```text
                         Host trust boundary
+---------------------------------------------------------------------+
|                         Global Hyrx broker                         |
|        Global services: Contexts, Workspaces, Operations, etc.      |
|                                  |                                  |
|                    host-controlled gateways                         |
|                       /                     \                        |
|              Gateway A                       Gateway B              |
+-------------------|-----------------------------|-------------------+
                    |                             |
       +------------v-----------+     +-----------v------------+
       | Context A broker       |     | Context B broker       |
       | local apps/services    |     | local apps/services    |
       +------------------------+     +------------------------+
            Context A security          Context B security
                 domain                      domain
```

The diagram is logical. Exact process/container placement and inter-broker transport are subject to the Hyrx capability audit.

## Consequences

### Positive

- Each Context has an independent messaging namespace and failure/resource boundary.
- A Context cannot directly consume another Context's messages.
- Host-global services remain centrally discoverable and authoritative.
- Cross-boundary traffic has an explicit policy enforcement point and auditable provenance.
- Context-local messaging can continue during loss of global messaging infrastructure.
- The design gives a concrete place to enforce quotas, rate limits, revocation and forwarding policy.

### Costs and constraints

- Broker-per-Context introduces memory, CPU, startup, monitoring and lifecycle costs.
- Gateway provisioning, credential management, forwarding protocol and correlation-safe replies must be implemented.
- Context broker compromise must be assumed; host gateway identity cannot depend on its assertions.
- Event export, retry and acknowledgement semantics require careful end-to-end definition.
- Hyrx may not yet support all required physical mechanisms. Feasibility must be demonstrated before committing to implementation details.

## Rejected alternatives

- **One shared broker with Context IDs in routing keys:** routing conventions do not establish isolation and make security dependent on every consumer correctly filtering messages.
- **One broker with logical per-Context namespaces only:** insufficient unless Hyrx proves that namespace isolation is a robust security boundary against Context compromise.
- **Unrestricted broker federation:** creates implicit transitive reachability, complicates authorisation and makes loops and data leakage harder to control.
- **Direct Context-to-Context broker links:** expands the trust graph and bypasses central policy; use mediated services or narrowly authorised grants instead.
- **Expose the global broker socket inside every Context:** unnecessarily exports the host control plane and its attack surface.

## Validation and acceptance gates

The Hyrx spike must demonstrate:

- Independent broker instances and isolated namespaces.
- A global broker plus at least two Context brokers and gateways.
- Local messaging that remains functional when global broker/gateway is unavailable.
- Denial of unapproved Context-to-Context and Context-to-global traffic.
- Explicit authorised ingress, egress and event export.
- Trusted Context binding independent of Context-supplied metadata.
- Correlation-safe request/reply and duplicate-safe retry across forwarding.
- Loop prevention, bounded hops, quotas, backpressure and revocation.
- Independent broker/gateway restart and failure recovery.
- Measured per-Context broker resource overhead.
- No dependency from compositor frame/input/DRM paths on broker availability.

If native Hyrx federation is absent, implement a narrow gateway bridge using supported Hyrx APIs. If independent broker instances cannot meet isolation requirements, do not substitute a shared broker namespace without a new security review and explicit ADR.

## References

- [ADR-0014: Hyrx Standard Application Messaging](ADR-0014-hyrx-standard-application-messaging.md)
- [Messaging Architecture](../architecture/MESSAGING_ARCHITECTURE.md)
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [Context Execution Model](../architecture/CONTEXT_EXECUTION_MODEL.md)
