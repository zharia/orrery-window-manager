# Extension and Provider Architecture

**Status:** Boundary principles only; public plugin runtime deferred

## Purpose

Extensions provide specialist capabilities without turning ORRERY core into an application monolith. Define extension boundaries early; do not build a public ecosystem until ontology, IPC, provider and transformation contracts stabilise.

## Candidate extension categories

Information-space providers/data-source connectors; ontology vocabularies/domain schemas; transformation providers; visualisation/representation modules; navigation strategies; application integrations/contextual tools; automation/workflow adapters. These are capability families, not a promise that every category will have a stable public API.

## Trust and capability model

Do not assume third-party code is trusted. Each extension declares a manifest containing stable identity, version, API compatibility range, entry point, requested capabilities, resource requirements and configuration schema.

Capabilities are granted explicitly and scoped to minimum required operations. Examples include read selected entities, publish provider observations, propose ontology terms, execute a named transformation, render a view, or issue a constrained navigation command.

Extensions MUST NOT open the authoritative database directly; mutate canonical ontology/identity records outside approved runtime commands; bypass validation, provenance or authorization; execute inside compositor frame/input paths; block UI/runtime with unbounded work; or access arbitrary filesystem/network/process resources merely because installed.

Provider observations and extension-produced claims are attributed and provenance-bearing. An extension may propose a canonical change; the runtime validates and applies it under normal governance.

## Isolation and lifecycle

The final execution model (separate process, sandboxed WASM or another constrained host) requires an ADR and threat model. Prefer process isolation for untrusted or potentially unreliable extensions. Define startup, health, timeout, cancellation, restart, version negotiation, resource limits and shutdown behaviour.

Extension failure must not compromise compositor operation or corrupt canonical state. A provider may become unavailable while its last-known data remains timestamped and marked stale.

## Contract design

Use versioned typed contracts, explicit schemas, bounded messages, correlation IDs, timeouts, stable error codes and compatibility tests. No extension receives vendor database SDK types or internal runtime object references. API compatibility and capability negotiation are mandatory.

## Admission and release

Validate manifest, trust policy, requested capabilities, compatibility, provenance behaviour, resource limits and upgrade/rollback path before enabling an extension. Installation does not imply automatic grant of every requested capability.

## Deferred decisions

Do not select Luau, WASM, native subprocesses or another plugin runtime by analogy alone. Prototype only after core contracts stabilise. Record runtime, sandbox, permission broker, packaging and ecosystem decisions in an ADR supported by a threat model and measured operational costs.
