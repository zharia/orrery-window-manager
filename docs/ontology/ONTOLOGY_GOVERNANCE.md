# Ontology Governance

The ORRERY ontology is the canonical vocabulary for domain identity, relationships, protocol objects, presentation roles and architectural infrastructure. The machine-readable registry is maintained at [`packages/ontology/ontology.json`](../../packages/ontology/ontology.json); the human-readable definition is [ORRERY Ontology](ORRERY_ONTOLOGY.md).

Changes affecting identity, relationship semantics, cardinality, information spaces, transformations, protocol contracts or persisted meaning are architectural changes.

## Principles

1. **One canonical definition per concept.** Use a stable term ID and link alternative labels to it; do not create synonyms with competing semantics.
2. **Separate kinds.** Distinguish domain entities, types/value sets, attributes, relationships, protocol objects, presentation roles, representations, operations and infrastructure.
3. **Separate authority from representation.** A rendered object, scene node, message or protocol handle is not automatically canonical domain state.
4. **Separate semantic relation from geometry.** Visual adjacency does not imply ownership, containment, dependency or association.
5. **State cardinality and direction.** Every relationship must define domain, range, direction, cardinality and constraints.
6. **Preserve epistemic provenance.** Distinguish observed, explicitly asserted, externally sourced, deterministically derived, inferred and predicted claims.
7. **Unknown remains unknown.** Do not infer identity or process membership merely to complete a record.
8. **Keep the ontology minimal.** Do not promote every implementation detail, UI widget, broker primitive or protocol handle into a domain entity.

## Reserved foundational meanings

- **Context** is the persistent identity and lifecycle owner of a containerised execution environment. It is an execution/isolation domain and is non-spatial.
- **Workspace** is a spatial presentation/navigation domain. It does not own execution, processes or container lifecycle.
- **Environment profile** is a reusable reference to standard Dev Container configuration. It is neither a running environment nor a parallel ORRERY schema.
- **ApplicationInstance** is created only after process membership in a Context container is verified.
- **Window** is a managed top-level presentation object. Each managed Window has exactly one Workspace assignment at a time.
- **Desktop component** is a presentation role, not a universal standalone domain entity. The compositor owns its native presentation.
- **Wayland Surface** is a protocol object, not a Window, ApplicationInstance or Workspace.
- **Hyrx broker and Context Gateway** are infrastructure terms, not canonical domain-state owners.

Context MUST NOT mean a Workspace, Environment profile, focused application, temporary view filter, arbitrary relevance scope or sheaf-theoretic local section. Use explicit terms such as ViewScope, Section or ApplicabilityScope if those concepts are later required. Generic Resource and Capability entities remain excluded from the current minimal ontology.

The normative Context cardinalities and execution invariants are specified in [Context Execution Model](../architecture/CONTEXT_EXECUTION_MODEL.md). The foundational vocabulary and typed relationships are specified in [ORRERY Ontology](ORRERY_ONTOLOGY.md).

## Required term record

Every accepted term must include:

- Stable `term_id` and preferred label.
- Definition, kind/category and scope.
- Typed properties and cardinalities where applicable.
- Permitted relationships, including domain, range, direction and cardinality.
- Constraints and invariants.
- Positive examples and non-examples.
- Authority/owner and source.
- Lifecycle status, ontology version and introduction/change history.

Use stable namespaced IDs such as `orrery:entity/window`, `orrery:relation/presents-window`, `orrery:role/desktop-component` and `orrery:infrastructure/context-gateway`. Never encode mutable labels, implementation language or database IDs.

## Lifecycle

Proposed → Reviewed → Accepted → Deprecated → Superseded.

No contributor or agent may silently promote a proposed term. Accepted terms receive stable IDs and registry entries. Deprecation records rationale and replacement; supersession records mapping and migration. A term's status in the machine-readable registry must agree with the changelog and governing ADRs.

## Change impact

For every ontology change, evaluate:

- Persisted records, identity and cardinality.
- Relationship direction, inverse semantics and referential integrity.
- IPC, Hyrx and public API contracts.
- Container/runtime and compositor protocol boundaries.
- Information-space and transformation schemas.
- Search/vector indexes and derived projections.
- UI, accessibility and presentation implications.
- Migration, rollback and compatibility.
- Positive and negative tests, examples and documentation.

## Provenance

Non-observed assertions carry an assertion mode and source. Supported modes are: observed, explicitly asserted, externally sourced, deterministically derived, inferred and predicted. Confidence is not truth. Similarity is not identity. Temporal succession is not causation. Visual adjacency is not semantic association.

## Validation requirements

The initial dependency-free validator and conformance tests are implemented in `packages/ontology`. Run `pnpm --filter @orrery/ontology validate`, `pnpm --filter @orrery/ontology typecheck` and `pnpm --filter @orrery/ontology test`. The JSON Schema 2020-12 structural contract is `packages/ontology/ontology.schema.json`.

The current validator checks required metadata, stable ID syntax and uniqueness, term kinds/statuses, relationship references and required semantics, property cardinalities, controlled-value uniqueness and global invariants. It does not yet generate application types or enforce ontology rules in the live compositor/runtime.

The validation contract is:

1. JSON syntax and schema/version compatibility.
2. Unique term IDs.
3. Every referenced term ID exists.
4. Relationship domain/range kinds are valid.
5. Cardinality declarations are parseable and internally consistent.
6. Controlled values are unique and referenced consistently.
7. Accepted terms have definitions, owners and invariants.
8. No contradictory definitions across normative architecture documents.

The registry is canonical vocabulary, not yet a runtime schema or persistence implementation. Add validators, generated types and conformance tests as a separately tracked implementation task; do not claim they exist until present and passing.
