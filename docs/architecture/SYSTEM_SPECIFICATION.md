# ORRERY System Specification

**ID:** ORR-SPEC-001 | **Version:** 0.4.0 | **Status:** Foundational baseline

## 1. Purpose

ORRERY is a continuous multidimensional information environment for Linux. It provides a persistent model of information entities and relationships, multiple contextual representations, and explicit transformations between representations. Its strategic interface is inspired by advanced spacecraft command systems. Users explore information spatially, semantically, hierarchically, temporally and operationally, moving between perspectives without losing identity, context, provenance or orientation.

Normative terms MUST, MUST NOT and SHOULD are requirements. The cross-system coherence rules are defined in [ORRERY Design Principles](DESIGN_PRINCIPLES.md).

## 2. Goals and non-goals

Goals: dependable Wayland execution; persistent entities independent of windows; a minimal and consistent domain model; typed relationships; explicit transformations and representations; spatial continuity; strategic and operational views; graceful failure; no cloud/AI dependency for core operation.

Non-goals: replacing all native applications; forcing all information into one graph or coordinate system; requiring full 3D; warping application content; AI-authoritative state; compositor dependence on Node/database/UI; claiming mathematical structures without implementing their laws; treating a renderer scene graph as the canonical ontology.

## 3. Core ontology

The primary domain concepts are **Context**, **Environment** and **Workspace**. Their definitions and associations are normative.

- **Context:** a persistent, user-defined logical grouping of application instances, resources, services and capabilities, with an execution and resource-access policy. It is non-spatial. Every ApplicationInstance belongs to exactly one Context for its lifetime.
- **Environment:** a functional composition for an activity, bringing together application instances, resources, services and capabilities. It may compose resources from multiple Contexts, subject to each Context's policy.
- **Workspace:** a spatial arrangement and interaction surface. It may present application instances from multiple Contexts; a Context may be represented across multiple Workspaces.

The cardinalities are deliberate: Context → ApplicationInstance is one-to-many; Workspace ↔ Context is many-to-many at the presentation level; Environment ↔ application instances/resources is many-to-many at the functional-composition level. These are typed associations, not a parent-child hierarchy. Workspace membership never changes Context membership or execution policy.

**Application** is an autonomous functionality provider. **ApplicationInstance** is a particular running invocation of that provider. One Application may have multiple simultaneous instances in different Contexts. An ApplicationInstance has immutable Context affinity from process creation to termination. It cannot switch Contexts while running.

Changing the active Context changes the default target for subsequent application launches. It does not migrate, reconfigure or terminate existing processes. Switching Workspace changes spatial presentation; it does not change Context. Keyboard focus is independent of both.

An **Entity and Relationship** are the generic identity substrate supporting the primary concepts. An Entity is a persistently identifiable resource, occurrence or functionality provider. A Relationship is an explicitly typed association, optionally directed and carrying provenance, confidence, Context and validity. Visual proximity, window stacking or scene hierarchy MUST NOT imply semantic association.

A **Representation** is a concrete view of an entity or relationship (for example a native window, graph node, timeline item, table row or status indicator). It retains explicit canonical correspondence and is not an independent source of truth.

An **Information model** (spatial, semantic, hierarchical, temporal, causal, dependency, operational, quantitative, provenance or epistemic) is a typed analytical view over entities and relationships. These models are not additional primary desktop containers.

A **Transformation** is a typed mapping between models or representations. It declares inputs/outputs, entity correspondence, pre/postconditions, preserved and discarded properties, information loss, reversibility, Context and provenance.

Entity identity MUST be independent of native surface IDs, process IDs, database IDs, coordinates and representation IDs.

## 4. Analytical information models

Spatial (position, adjacency, regions, orientation); semantic (meaning, classification, conceptual relationships, similarity); hierarchical (composition, containment, abstraction); temporal (events, intervals, history, projections); causal (causal influence, not sequence); dependency (requirements and prerequisites); operational (execution, health, status); quantitative (measurements, units and precision); provenance (origin, ownership, lineage); epistemic (evidence, confidence, uncertainty and conflicting claims).

Hybrid spaces may compose these models but MUST retain constituent semantics.

## 5. Transformation Engine

Support typed projection, embedding, restriction, expansion, aggregation, decomposition, interpolation, morphing, overlay, traversal, temporal slicing, differencing and composition.

Each transformation declares source/destination spaces, schemas, entity correspondence, preserved/discarded properties, reversibility, contextual constraints, provenance and version. Composition is valid only when intermediate contracts are compatible. Lossy operations MUST NOT destroy source models. Material loss must be disclosed. Interpolation is not assumed valid for arbitrary structures: define domain, correspondence, constraints and function first.

## 6. Geometric Engine

Provides geometric representations, navigation and layout; it does not define semantic truth.

Initial models: Euclidean geometry for local application layout; hyperbolic geometry/Poincare disk candidate for hierarchical overview; conformal mappings for angle-preserving scale changes; quasiconformal mappings for bounded anisotropic distortion; horizontally weakly conformal mappings where a defined horizontal distribution supports semi-conformal projection; Riemannian metrics/geodesics only when mathematically defined; constraint layout and replaceable spatial indexing.

Distinguish metric from heuristic navigation cost. Do not add semantic graph weights to metric tensors without a valid construction. Spatial indexing is independent of geometry. An H3-inspired planar hierarchy may be evaluated; geographic H3 is not presumed suitable.

## 7. Analytical sections and compatibility

Information analysis may draw on sheaf theory: a base topological space, open regions, local sections, restriction maps, overlaps, compatibility and gluing. These are mathematical structures for modelling local information and consistency; they are not ORRERY Context objects. Use explicit terms such as Section, ViewScope or ApplicabilityScope to avoid overloading Context. Do not claim a formal sheaf unless definitions and laws are satisfied.

A fibre-inspired representation model may associate multiple analytical representations with one base entity. Preserve identity and declare lifecycle, validity, capabilities and resource ownership. Do not claim a formal fibre bundle without its required structure.

## 8. Navigation and focus

Active Context, active Workspace, keyboard focus, Environment selection, analytical model selection, representation selection and spatial position are distinct. Active Context is the default execution target for new launches, not necessarily the Context of the focused window. Navigation changes attention/view; movement changes persistent Workspace placement. Switching Context does not migrate processes. Switching Workspace does not alter Context affinity. They MUST remain separate. Support spatial, hierarchical, semantic, graph, temporal, contextual, history and search navigation. An overview is an active navigation/manipulation mode, not merely a minimap.

## 9. Presentation Engine and rendering

The Presentation Engine derives immutable, revisioned, renderer-neutral presentation scene graphs from canonical runtime projections. The canonical information model, presentation scene graph and renderer render graph MUST remain separate. Scene hierarchy is not semantic containment; visual adjacency is not a semantic relationship; hidden/offscreen/occluded/paged-out content is not nonexistent. Scene nodes explicitly map to canonical entity/representation references. Aggregates declare membership and omission/coverage.

Three.js is the preferred candidate for the first M006 spatial-renderer prototype, subject to Linux host and workload validation. It is not the canonical information model or a committed production dependency. React remains the strategic application composition layer. React Three Fiber may be compared with direct Three.js integration, but renderer-neutral contracts MUST NOT depend on either. WebGPU and WebGL support/capability differences must be tested on the actual target host. Two-dimensional renderers remain first-class; ORRERY does not require every information space to be rendered in 3D.

Scene preparation is asynchronous and based on immutable revisions. Stale results MUST be discarded. Resource allocation and expensive traversal MUST NOT occur in compositor frame/input callbacks or React render functions. Multi-view scenes share canonical identity but may have independent presentation state. Renderer adapters own backend objects and deterministic GPU-resource retirement. See Presentation Engine, Scene Graph Model, LOD and Visibility, Scene Paging and Resources, ADR-0003, ADR-0004 and ADR-0005.

## 10. User experience

Workspace presentation begins restrained: rectangular axis-aligned application windows, applications occupy most of the display, no mandatory dock/panel, and user-authored spatial arrangements persist.

Strategic overview provides global spatial orientation, Environment inspection, Context selection, relationship inspection, perspective changes, rearrangement, bookmarks and restoration. A Workspace may combine application instances from multiple Contexts; Context identity and visual grouping remain inspectable. A Context may have instances represented across several Workspaces. Context selection sets the default destination for new launches; it does not reassign existing applications. Contextual interaction focuses a selected entity or command target without creating a separate ontology.

Preserve spatial continuity: unrelated window changes SHOULD NOT move focused content; new resources SHOULD NOT rearrange established placements; navigation changes viewpoint while explicit move operations change persistent placement. Scrollable tiling is one possible layout strategy, not a universal rule. Overview supports active navigation and manipulation at reduced detail.

Transitions preserve identity, context and landmarks; communicate destination; are interruptible and avoid unnecessary motion. Animation MUST NOT delay semantic state changes, command acknowledgement or newer user intent. Initial timing hypotheses remain subject to usability validation.

## 11. Integration and reliability

Support Wayland-native and XWayland. Model Application, ApplicationInstance, Window and Surface separately. Native IDs are runtime handles, not domain identity. Apps remain usable without semantic metadata.

Each ApplicationInstance MUST be launched into exactly one Context execution domain and retain that affinity until termination. Context selection affects subsequent launches only. Workspaces may present instances from multiple Contexts, and instances from one Context may be presented in multiple Workspaces. Application single-instance activation, D-Bus forwarding, browser profile reuse and delegated helper processes MUST NOT silently cross Context boundaries.

The Context Execution Manager is a logical Node runtime module that compiles Context policy into Linux isolation and lifecycle mechanisms. It does not replace the kernel sandbox, own native Wayland protocol, or require a separate daemon. Filesystem views, access restrictions, namespace isolation, capability reduction and cgroup resource governance have distinct responsibilities. See [Context and Execution Model](CONTEXT_EXECUTION_MODEL.md).

Compositor MUST provide basic window management if Node/UI/database fails. Ordinary persistence MUST NOT block input or frame presentation. Critical operations require explicit durability acknowledgement. Runtime reconnection supports snapshot recovery. Scene preparation/paging failure retains a valid prior view where possible and degrades to lower detail rather than destabilising the desktop.

## 12. Technology direction

Rust + Smithay compositor; TypeScript + Node.js LTS runtime; React + TypeScript UI; Three.js candidate for spatial rendering; WebGPU preferred subject to Linux validation with WebGL/fallback strategy; SurrealDB + SurrealKV initial embedded candidate; Hyrx for typed runtime messaging, HyrxMQ where brokered/external integration is justified; bounded Unix-domain-socket protocol for compositor integration; Nix, Cargo and pnpm. Choices remain subject to ADRs and prototype evidence. VSG is a source of architectural patterns, not a committed dependency.

## 13. Central acceptance demonstrator

Select a software project, view its apps spatially, transform to dependency graph, inspect temporal representation, return to original spatial arrangement. Identity, context and provenance remain intact; lossy transformation is disclosed. Presentation snapshots remain consistent across views, stale preparation cannot replace a newer user-selected context, and 2D/3D renderings resolve selection to the same canonical entities.
## Context integration and host capability contract

Host integration is governed by [Context Integration and Host Capability Model](CONTEXT_INTEGRATION_MODEL.md). Context configuration declaratively describes resource mappings, isolation requirements, capability policy, network forwarding, lifecycle hooks and resource budgets. A logical Host Capability Broker coordinates grants, while native authorities enforce them: the compositor for Wayland/clipboard, portals for supported desktop operations, PipeWire for media, the kernel for isolation/devices, and network adapters for port forwarding.

Host access is explicit and least-privilege. Unrestricted session sockets, home directories, credentials and device trees are not exposed by default. Display is distinct from screencast/input injection; clipboard distinguishes intra-Context, host and cross-Context transfer; file chooser grants are distinct from arbitrary filesystem access. Requested, approved, effective and enforced capability states must not be conflated. Required unsupported capabilities fail closed; optional capabilities follow declared fallback policy. Context configuration updates do not mutate running ApplicationInstances; they apply to future launches or an explicit rebuild.
