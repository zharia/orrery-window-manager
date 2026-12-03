# ORRERY Design Principles

**Status:** Normative architectural guidance  
**Purpose:** Keep the system's ontology, runtime, interaction model and implementation mutually consistent.

This document consolidates the useful conceptual lessons from Plan 9, Niri and Kando. It is not a proposal to reproduce any of those systems. Their mechanisms are adopted only where they serve ORRERY's own system model.

Normative terms MUST, MUST NOT, SHOULD and MAY are requirements.

## 1. Governing rule: coherence before novelty

Every subsystem MUST implement the same underlying model. A new abstraction, technology or interaction technique is admitted only when it solves a demonstrated requirement without duplicating an existing responsibility or introducing a competing source of truth.

Prefer:
- one authoritative definition of each concept;
- the fewest concepts needed to explain observable system behaviour;
- explicit ownership and contracts at boundaries;
- simple mechanisms with measurable properties;
- reversible decisions while evidence is incomplete.

Do not introduce a new service, package, ontology type, protocol, renderer or mathematical structure merely because it is novel or elegant in isolation. Logical responsibilities do not imply separate processes or packages.

## 2. Minimal domain model

The domain model has a small number of primary concepts. Generic identity and relationship primitives support them; they are not an invitation to create a large taxonomy of desktop objects.

### 2.1 Entity and relationship substrate

An **Entity** is a persistently identifiable resource, occurrence or functionality provider. A **Relationship** is an explicitly typed association between entities. Identity is independent of process IDs, Wayland surface IDs, database keys, coordinates and renderer objects.

Applications, documents, projects, services, devices and other resources are entities where identity and lifecycle warrant it. A native window or surface is a runtime representation/handle associated with an entity, not automatically a new semantic object.

Visual proximity, scene hierarchy, window stacking and common membership MUST NOT silently create semantic relationships.

### 2.2 Context

A **Context** expresses the circumstances under which entities, attributes and relationships are relevant. It may include purpose, task, user intent, constraints, temporal validity and selected scope.

A context is not a screen, window, directory, workspace or container. Contexts may overlap; a shared entity retains one identity across them. Context changes alter relevance and available operations, not the identity of resources.

### 2.3 Environment

An **Environment** is a composed working arrangement for an activity. It brings together applications, resources, services and capabilities under one or more contexts.

An environment describes what is available and how its functional parts cooperate. Applications remain autonomous functionality providers; ORRERY discovers, invokes and coordinates them through explicit contracts rather than absorbing their internal functionality.

An environment is not merely a visual group of windows, nor is it a synonym for context or workspace.

### 2.4 Workspace

A **Workspace** is a spatial arrangement and interaction surface through which resources and environments are presented and manipulated. It owns spatial organisation, anchors, layout constraints, viewport/navigation state and relevant session continuity.

A workspace is not the semantic meaning of its contents. Moving, zooming, scrolling, hiding or rearranging a representation MUST NOT silently change the underlying entity, context or relationship.

### 2.5 The distinctions are invariant

- Context answers: **under what circumstances is this relevant?**
- Environment answers: **what functional arrangement supports this activity?**
- Workspace answers: **where and how is it spatially arranged and interacted with?**

A user may work in one context across several workspaces; one workspace may present resources relevant to multiple contexts; an environment may be represented in more than one workspace. Do not force these concepts into a single parent-child lifecycle.

## 3. Applications are autonomous providers

An application is a functionality provider, not a subordinate component of ORRERY's ontology or a special kind of workspace. ORRERY may discover application metadata, capabilities, invocation contracts and live instances. It does not claim ownership of an application's internal data model or behaviour.

Use explicit provider adapters and capability declarations. Treat unavailable, unsupported and denied operations as distinct outcomes. Do not infer capabilities from application names or desktop-environment conventions.

## 4. Information models and representations

Information-space families (spatial, semantic, temporal, causal, dependency, operational, quantitative, provenance and epistemic) are typed ways to inspect, organise or reason about entities and relationships. They are not additional primary desktop containers and MUST NOT compete with Context, Environment or Workspace.

A representation is a view of an entity or relationship for a particular task. It may be a window, graph node, timeline item, table row, spatial marker, cluster or status indicator. Representations retain explicit correspondence to canonical identity.

A transformation between representations or analytical spaces declares:
- source and destination models;
- entity correspondence and context;
- properties preserved and discarded;
- reversibility and constraints;
- provenance and version.

A projection or embedding is not truth. Lossy transformations MUST leave source data intact and disclose material omissions.

## 5. Spatial interaction: continuity over novelty

Niri provides useful evidence for stable spatial behaviour, scrollable layouts and active overview interaction. Adopt the invariants, not its exact workspace model.

- Unrelated window creation, closure or resizing SHOULD NOT displace the user's focused content.
- New resources SHOULD enter a predictable location without rearranging established resources.
- Navigation changes the viewpoint; moving a resource changes its persistent placement. These are distinct operations.
- Animation communicates a state change; it MUST NOT delay the semantic action, input acknowledgement or authoritative state transition.
- A transition is interruptible and superseded by newer intent.
- Spatial continuity is preserved across output hotplug, scale changes, renderer changes and view transformations wherever the mapping permits.
- Scrollable dimensions, tiling, free placement, grouping and overview are layout techniques, not ontology.
- Use scrollable space only where it improves orientation and task flow. Do not impose one spatial metaphor on every information task.

The strategic overview is an active navigation and manipulation mode, not merely a minimap. It must retain identity, selection and the ability to perform meaningful operations at reduced detail.

## 6. Interaction: one command model, many modalities

Kando provides useful lessons in marking menus, stable directional mappings, preview/commit separation and transient-surface lifecycle.

All interaction modalities MUST resolve to the same stable command identities and typed invocation contracts. Pointer, keyboard, touch, touchpad, gamepad, pen, voice and accessibility interfaces are adapters, not separate command systems.

- Preview never mutates durable domain state.
- Commit revalidates target, context and capability.
- Execution is performed by the authoritative owner and success is shown only after acknowledgement.
- Cancellation, focus loss, superseding intent and stale context have explicit outcomes.
- Common gesture mappings remain stable enough to support motor memory.
- Essential commands retain keyboard and accessible paths.
- A radial menu is optional and transient; it is not the ontology, persistent desktop or universal navigation model.

The Contextual Interaction Engine is a logical subsystem. Do not create separate processes or duplicate command registries for each modality.

## 7. Resource identity and namespace-like views

Plan 9 contributes a useful principle: resources should have stable identities and be composed into views appropriate to a context. ORRERY may expose different contextual namespaces or resource views over the same underlying entities.

Such views are projections and addressing policies, not copied resources or new canonical identities. Resolution must be explicit, scoped and auditable. A resource can appear through more than one view without becoming multiple resources.

Adopt composability and consistent resource addressing where they reduce integration friction. Do not adopt 9P, plan9port, v9fs, diod or a Plan 9 compatibility layer as part of this architecture. No new protocol is justified merely by the analogy.

## 8. Messaging and authority

Hyrx is the preferred messaging substrate for typed, asynchronous communication between logical subsystems. Use the in-process Hyrx broker for local composition where practical; use HyrxMQ when a broker boundary or external integration is genuinely required.

Messaging is transport, not authority:
- the Node runtime owns canonical domain state and validates semantic mutations;
- the compositor owns native Wayland facts and native execution;
- the UI owns transient interaction and presentation state;
- persistence stores durable domain/session state;
- Hyrx/HyrxMQ transports commands, events and acknowledgements but is not the source of truth.

Contracts are versioned, typed and explicit about identity, correlation, ordering, idempotency, acknowledgement, failure and capability. Snapshot-plus-event recovery is preferred to polling. Consumers must tolerate unknown optional fields and reconcile after disconnect. Do not promise global ordering or atomic multi-system transactions unless actually provided.

The compositor must remain useful if the runtime, broker, UI or database fails. No broker, database or Node call belongs in frame scheduling or latency-critical input paths. Keep native compositor IPC local and bounded; Hyrx integration must not compromise compositor autonomy.

## 9. State, time and spatial continuity

Separate canonical state, durable user intent, transient interaction state, derived presentation state and backend resources.

- Canonical revisions are monotonic within their authority.
- Derived work is built from immutable, revisioned inputs.
- Stale results are discarded, never allowed to overwrite newer intent.
- Snapshots establish a recovery baseline; subsequent events advance it.
- Persistent user-authored anchors, layout constraints, bookmarks and preferences may be stored. Generated scene nodes, GPU objects and transient coordinates are rebuildable.
- Identity survives representation changes. Coordinates do not define identity.
- A workspace's saved spatial arrangement is distinct from a current viewport/camera position.

## 10. Failure and capability honesty

Subsystem boundaries exist to contain failure, not to multiply components. Every external or optional capability has an explicit supported, unavailable, denied, degraded or failed outcome.

The compositor retains basic window management without the strategic runtime. The UI can reconnect and request a snapshot. Persistence failure is visible and recoverable. Renderer failure degrades to a supported fallback or reduced mode. An application/provider failure does not corrupt canonical state.

Do not claim atomic completion for a multi-step operation unless the execution contract guarantees it. Report partial completion and compensation where relevant.

## 11. Admission test for design changes

Before adding a concept, dependency, protocol or subsystem, answer:

1. Which concrete requirement cannot be met by the existing model?
2. Which existing responsibility owns the behaviour?
3. Does this introduce a second source of truth or duplicate an abstraction?
4. What invariant becomes easier to state and test?
5. What operational, cognitive, build or maintenance cost is added?
6. Can the same result be achieved with a smaller change?
7. What evidence would cause us to reject or remove the proposal?

If these questions do not have clear answers, defer the change.

## 12. Source inspirations and deliberate limits

| System | Adopt | Do not import |
|---|---|---|
| Plan 9 | stable resource identity, composable contextual views, namespace-like addressing | 9P and the Plan 9 experimental technology track |
| Niri | spatial continuity, active overview, scrollable layout as an option, responsive compositor actions | Niri's exact tiling/workspace semantics as ORRERY ontology |
| Kando | typed commands, input separation, marking-menu ergonomics, preview/commit, cancellation and feedback | menu hierarchy as ontology or Electron implementation architecture |

These are design influences, not dependencies or compatibility commitments.

## Related normative documents

- [System Specification](SYSTEM_SPECIFICATION.md)
- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Contextual Interaction Engine](CONTEXTUAL_INTERACTION_ENGINE.md)
- [Gesture-Driven Application Launcher](GESTURE_DRIVEN_LAUNCHER.md)
- [Presentation Engine](PRESENTATION_ENGINE.md)
- [Testing and Verification Strategy](../testing/TESTING_STRATEGY.md)
- [Project Layout](../development/PROJECT_LAYOUT.md)
