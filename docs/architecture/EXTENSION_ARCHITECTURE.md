# Extension and Provider Architecture

**Status:** Boundary principles only; public plugin runtime deferred.

## Purpose

ORRERY may eventually support specialist providers and extensions without turning the core desktop into an application monolith. Define boundaries early; do not build a public ecosystem until ontology, IPC, provider and transformation contracts stabilise.

## Candidate extension categories

Information-space providers/data-source connectors; ontology vocabularies/domain schemas; transformation providers; visualisation/representation modules; navigation strategies; application integrations/contextual tools; automation/workflow adapters. These are candidate integration families, not a promise that every category will have a stable public API.

## Trust and API permissions

Third-party code is not trusted merely because it is installed. Any future extension manifest must identify stable identity, version, API compatibility range, entry point, requested API operations, resource requirements and configuration schema.

Access must be explicit, scoped to the minimum required operations and enforced at the actual runtime boundary. This future extension permission model is separate from application metadata and does not reintroduce the dropped application-capability ontology or a general Host Capability Broker.

Extensions MUST NOT open the authoritative database directly; mutate canonical ontology/identity records outside approved runtime commands; bypass validation, provenance or authorization; execute inside compositor frame/input paths; block UI/runtime with unbounded work; or access arbitrary filesystem/network/process resources merely because installed.

Provider observations and extension-produced claims are attributed and provenance-bearing. An extension may propose a canonical change; the runtime validates and applies it under normal governance.

## Isolation and lifecycle

The final execution model (separate process, sandboxed WASM or another constrained host) requires an ADR and threat model. Prefer process isolation for untrusted or potentially unreliable extensions. Define startup, health, timeout, cancellation, restart, version negotiation, resource limits and shutdown behaviour.

Extension failure must not compromise compositor operation or corrupt canonical state. A provider may become unavailable while its last-known data remains timestamped and marked stale.

## Contract design

Use versioned typed contracts, explicit schemas, bounded messages, correlation IDs, timeouts, stable error codes and compatibility tests. No extension receives vendor database SDK types or internal runtime object references.

## Admission and release

Validate manifest, trust policy, requested API operations, compatibility, provenance behaviour, resource limits and upgrade/rollback path before enabling an extension. Installation does not imply automatic approval of every requested operation.

## Deferred decisions

Do not select Luau, WASM, native subprocesses or another plugin runtime by analogy alone. Prototype only after core contracts stabilise. Record runtime, sandbox, permission enforcement, packaging and ecosystem decisions in an ADR supported by a threat model and measured operational costs.
