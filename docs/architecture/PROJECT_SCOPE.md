# ORRERY Project Scope

**Status:** Foundational scope baseline

## Product responsibility

ORRERY is a native Linux desktop information environment. Its core responsibility is to maintain, represent, navigate and transform a coherent model of the user's digital information environment while providing a dependable Wayland desktop substrate.

ORRERY owns stable identity and lifecycle for managed entities and ApplicationInstances; canonical ontology and typed relationships; persistent Context definitions and execution/resource-access policy; Environment functional composition; Workspace spatial presentation and representation correspondence; explicit transformations and navigation semantics; strategic presentation and interaction; native window/surface integration and basic desktop fallback; Context-aware application launch and lifecycle coordination; session and preference coordination; and contracts through which external applications and providers can participate.

ApplicationInstances are bound to exactly one Context for their lifetime. Linux-native enforcement of Context policy is an ORRERY responsibility, implemented through established kernel and system facilities behind a runtime-owned Context Execution Manager. Workspaces remain presentation surfaces and may combine application instances from multiple Contexts.

ORRERY need not own the underlying business logic, content storage, source-of-truth records or execution of every connected application.

## Responsibility boundaries

| Area | Core responsibility | Not a core responsibility |
|---|---|---|
| Compositor | Wayland protocol, surfaces, input, outputs, presentation, fallback | Ontology, semantic search, persistence, strategic navigation |
| Information Environment Runtime | Identity, ontology, Context/Environment/Workspace semantics, Context policy and application-instance affinity, transformations, navigation policy, persistence coordination and Context Execution Manager | DRM/KMS, Wayland protocol, UI rendering |
| Strategic Interface | Presentation, interaction, accessibility, visualisation | Canonical identity, domain truth, direct DB access |
| Shared packages | Stable contracts, reusable domain/math/rendering primitives | App composition or hidden global state |
| Providers/extensions | Adapters, specialist operations and visualisations under declared capabilities | Unreviewed mutation of canonical state |

## Explicit non-goals for the core

Unless an ADR changes scope, the core will not replace native applications; become a general-purpose editor, IDE, workflow engine or business application; require cloud/AI/network access for basic desktop operation; force all information into one graph, vector index or coordinate system; treat proximity, embedding similarity or temporal succession as identity, truth or causation; execute arbitrary third-party native code in compositor or authoritative runtime; or implement a public extension marketplace before contracts and trust boundaries stabilise.

## Feature admission test

A proposed feature belongs in core only when it directly advances the product responsibility; cannot be implemented more safely as a provider, extension or external application; has a clear owner and bounded lifecycle; has explicit contracts, failure behaviour and resource limits; preserves execution-domain separation; has testable acceptance criteria and a maintenance plan; and has had dependency, licence, security and operational cost assessed.

Features that open a new product front require an ADR and scope review. Convenience alone is insufficient justification for a core dependency.

## Change control

Scope changes require an ADR stating the user problem, alternatives, affected execution domains, dependencies, security implications, failure modes, maintenance ownership, migration and test strategy. Update this document only after the decision is accepted.
