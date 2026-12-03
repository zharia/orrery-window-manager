# Ontology Governance

The ontology is ORRERY's canonical vocabulary. Changes affecting identity, relationship semantics, information spaces, transformations or persisted data are architectural changes.

## Principles
One canonical definition per concept; stable IDs; distinguish entity/type/attribute/relationship/context/space/representation/operation; separate observed/asserted/inferred/predicted; separate semantic relationship from geometric adjacency; every term has definition, scope, examples, exclusions and owner; deprecated terms remain traceable; schema evolution includes migration analysis.

**Context has a reserved meaning in ORRERY:** a persistent, user-defined logical grouping of ApplicationInstances, resources, services and capabilities, with an execution/resource-access policy. It is non-spatial. Do not use Context to mean a Workspace, Environment, focused application, temporary view filter, arbitrary relevance scope, or a sheaf-theoretic local section. Use explicit terms such as ViewScope, Section or ApplicabilityScope for those separate meanings. ApplicationInstance has exactly one Context affinity for its lifetime; Workspace presentation does not change it.

## Required term record
term_id; preferred_label; definition; category; parent_terms; typed properties/cardinality; permitted relations; constraints/invariants; positive examples; non-examples; source; lifecycle status; version; owner; introduced_in; change_history.

Use stable namespaced IDs, e.g. orrery:entity/window, orrery:relation/depends-on, orrery:space/spatial, orrery:operation/projection. Never encode mutable labels, implementation language or DB IDs.

## Lifecycle
Proposed → Reviewed → Accepted → Deprecated → Superseded. No agent may silently promote a proposed term. Accepted terms receive stable IDs and schema/test updates. Deprecation includes rationale and replacement; supersession includes mapping and migration.

## Change impact
Evaluate persisted records, relationship cardinality/direction, IPC/API contracts, space schemas, transformation pre/postconditions, search/vector indexes, UI/accessibility, migration/rollback, tests and docs.

## Provenance
Non-observed assertions carry mode and source: explicit user assertion, external source, deterministic derivation, model inference or prediction. Confidence is not truth. Similarity is not identity. Temporal succession is not causation. Visual adjacency is not semantic association.

## Initial candidate vocabulary
Entity, Application, ApplicationInstance, Window, Surface, Document, Project, Resource, Event; InformationSpace and its families; Context, Environment, Workspace, Relationship, Representation, Transformation, Session, Bookmark, Display, Output, Region, CoordinateFrame, ViewScope, Section; Contains, BelongsTo, DependsOn, DerivedFrom, OpenedFrom, AssociatedWith, RelatedTo, AdjacentTo, Represents, References, Precedes, Influences, Supports, Contradicts.

The candidate Context definition and its cardinalities are specified in [Context and Execution Model](../architecture/CONTEXT_EXECUTION_MODEL.md). The registry and machine-readable schema must be reconciled with that normative contract before implementation.

This is a candidate catalogue, not a completed formal ontology. Formalise every persisted/public concept before use. Update machine-readable definitions, registry, validators/types, positive/negative tests, changelog and ADR where required.
