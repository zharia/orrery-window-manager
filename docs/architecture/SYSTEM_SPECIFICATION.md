# ORRERY System Specification

**ID:** ORR-SPEC-001 | **Version:** 0.3.0 | **Status:** Foundational baseline

## 1. Purpose

ORRERY is a continuous multidimensional information environment for Linux. It provides a persistent model of information entities and relationships, multiple contextual representations, and explicit transformations between representations. Its strategic interface is inspired by advanced spacecraft command systems. Users explore information spatially, semantically, hierarchically, temporally and operationally, moving between perspectives without losing identity, context, provenance or orientation.

Normative terms MUST, MUST NOT and SHOULD are requirements.

## 2. Goals and non-goals

Goals: dependable Wayland execution; persistent entities independent of windows; independently defined information spaces; typed relationships and overlapping contexts; explicit transformations; spatial memory; strategic and operational views; graceful failure; no cloud/AI dependency for core operation.

Non-goals: replacing all native applications; forcing all information into one graph or coordinate system; requiring full 3D; warping application content; AI-authoritative state; compositor dependence on Node/database/UI; claiming mathematical structures without implementing their laws; treating a renderer scene graph as the canonical ontology.

## 3. Core ontology

**Entity:** persistently identifiable object, process, resource, concept or occurrence. Examples: application, instance, window, document, project, service, device, event, dataset.

**Information space:** domain in which entities are organised, queried, traversed, measured or transformed. It declares schema, semantics, addressing, topology/metric where applicable, operations and representations. It need not be geometric.

**Relationship:** typed, optionally directed association. May carry strength, confidence, provenance, source, context and validity interval. Visual proximity MUST NOT imply semantic association.

**Context:** conditions under which entities, attributes and relationships are relevant or valid. Contexts may overlap or nest; shared entities are not duplicated.

**Representation:** concrete manifestation such as application window, graph node, timeline event, table row, cluster, thumbnail or status indicator. It references the underlying entity/model and is not an independent source of truth.

**Transformation:** typed mapping between spaces or representations. It declares inputs/outputs, pre/postconditions, preserved properties, information loss, reversibility, context and provenance.

Entity identity MUST be independent of native surface IDs, process IDs, database IDs, coordinates and representation IDs.

## 4. Information-space families

Spatial (position, adjacency, regions, orientation); semantic (meaning, classification, conceptual relationships, similarity); hierarchical (composition, containment, abstraction); temporal (events, intervals, history, projections); causal (causal influence, not sequence); dependency (requirements and prerequisites); operational (execution, health, status); quantitative (measurements, units and precision); provenance (origin, ownership, lineage); epistemic (evidence, confidence, uncertainty and conflicting claims).

Hybrid spaces may compose these models but MUST retain constituent semantics.

## 5. Transformation Engine

Support typed projection, embedding, restriction, expansion, aggregation, decomposition, interpolation, morphing, overlay, traversal, temporal slicing, differencing and composition.

Each transformation declares source/destination spaces, schemas, entity correspondence, preserved/discarded properties, reversibility, contextual constraints, provenance and version. Composition is valid only when intermediate contracts are compatible. Lossy operations MUST NOT destroy source models. Material loss must be disclosed. Interpolation is not assumed valid for arbitrary structures: define domain, correspondence, constraints and function first.

## 6. Geometric Engine

Provides geometric representations, navigation and layout; it does not define semantic truth.

Initial models: Euclidean geometry for local application layout; hyperbolic geometry/Poincare disk candidate for hierarchical overview; conformal mappings for angle-preserving scale changes; quasiconformal mappings for bounded anisotropic distortion; horizontally weakly conformal mappings where a defined horizontal distribution supports semi-conformal projection; Riemannian metrics/geodesics only when mathematically defined; constraint layout and replaceable spatial indexing.

Distinguish metric from heuristic navigation cost. Do not add semantic graph weights to metric tensors without a valid construction. Spatial indexing is independent of geometry. An H3-inspired planar hierarchy may be evaluated; geographic H3 is not presumed suitable.

## 7. Contextual topology

The contextual model may draw on sheaf theory: base topological space, open regions, local sections, restriction maps, overlaps, compatibility and gluing. Label simplified models honestly; do not claim a formal sheaf unless definitions and laws are satisfied.

A fibre-inspired representation model may associate multiple contextual representations with one base entity. Preserve identity and declare lifecycle, validity, capabilities and resource ownership. Do not claim a formal fibre bundle without its required structure.

## 8. Navigation and focus

Focus, keyboard input focus, context, information-space selection, representation selection and spatial position are distinct. Navigation changes attention/view; movement changes persistent location. They MUST remain separate. Support spatial, hierarchical, semantic, graph, temporal, contextual, history and search navigation.

## 9. Presentation Engine and rendering

The Presentation Engine derives immutable, revisioned, renderer-neutral presentation scene graphs from canonical runtime projections. The canonical information model, presentation scene graph and renderer render graph MUST remain separate. Scene hierarchy is not semantic containment; visual adjacency is not a semantic relationship; hidden/offscreen/occluded/paged-out content is not nonexistent. Scene nodes explicitly map to canonical entity/representation references. Aggregates declare membership and omission/coverage.

Three.js is the preferred candidate for the first M006 spatial-renderer prototype, subject to Linux host and workload validation. It is not the canonical information model or a committed production dependency. React remains the strategic application composition layer. React Three Fiber may be compared with direct Three.js integration, but renderer-neutral contracts MUST NOT depend on either. WebGPU and WebGL support/capability differences must be tested on the actual target host. Two-dimensional renderers remain first-class; ORRERY does not require every information space to be rendered in 3D.

Scene preparation is asynchronous and based on immutable revisions. Stale results MUST be discarded. Resource allocation and expensive traversal MUST NOT occur in compositor frame/input callbacks or React render functions. Multi-view scenes share canonical identity but may have independent presentation state. Renderer adapters own backend objects and deterministic GPU-resource retirement. See Presentation Engine, Scene Graph Model, LOD and Visibility, Scene Paging and Resources, ADR-0003, ADR-0004 and ADR-0005.

## 10. User experience

Operational Space is restrained: rectangular axis-aligned app windows initially, apps occupy most display, no mandatory dock/panel, contextual clusters and spatial memory persist.

Strategic Space (initially Super+Space) provides global overview, hierarchy, context selection, relationship inspection, perspective switching, rearrangement, bookmarks and restoration.

Contextual Space focuses a selected entity/context.

Transitions preserve identity, context and landmarks; communicate destination; are interruptible and avoid unnecessary motion. Initial hypotheses: local focus 60–220 ms, context 150–350 ms, strategic overview 250–400 ms. Validate usability.

## 11. Integration and reliability

Support Wayland-native and XWayland. Model Application, ApplicationInstance, Window and Surface separately. Native IDs are runtime handles, not domain identity. Apps remain usable without semantic metadata.

Compositor MUST provide basic window management if Node/UI/database fails. Ordinary persistence MUST NOT block input or frame presentation. Critical operations require explicit durability acknowledgement. Runtime reconnection supports snapshot recovery. Scene preparation/paging failure retains a valid prior view where possible and degrades to lower detail rather than destabilising the desktop.

## 12. Technology direction

Rust + Smithay compositor; TypeScript + Node.js LTS runtime; React + TypeScript UI; Three.js candidate for spatial rendering; WebGPU preferred subject to Linux validation with WebGL/fallback strategy; SurrealDB + SurrealKV initial embedded candidate; Unix sockets; Nix, Cargo and pnpm. Choices remain subject to ADRs and prototype evidence. VSG is a source of architectural patterns, not a committed dependency.

## 13. Central acceptance demonstrator

Select a software project, view its apps spatially, transform to dependency graph, inspect temporal representation, return to original spatial arrangement. Identity, context and provenance remain intact; lossy transformation is disclosed. Presentation snapshots remain consistent across views, stale preparation cannot replace a newer user-selected context, and 2D/3D renderings resolve selection to the same canonical entities.
