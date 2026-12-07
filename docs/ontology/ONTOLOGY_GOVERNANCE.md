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
- **Workspace** is a spatial work area in the shared 3D world, with a local frame, Window placements and a defined default view. It does not own execution, processes or container lifecycle.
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

## Validation and generated contracts

The dependency-free validator, conformance tests and TypeScript identifier generator are implemented in `packages/ontology`.

- `pnpm --filter @orrery/ontology validate` validates the canonical registry.
- `pnpm --filter @orrery/ontology test` runs positive, negative and generated-file conformance tests.
- `pnpm --filter @orrery/ontology generate` regenerates the TypeScript term-ID declarations.
- `pnpm --filter @orrery/ontology check-generated` detects stale generated declarations.

The validator checks required metadata, stable ID syntax, namespace/kind agreement, uniqueness, term kinds/statuses, relationship endpoint declarations and references, explicit endpoint-kind agreement, property cardinalities, controlled-value uniqueness and global invariants.

The generated declarations expose term IDs as TypeScript unions for use by `@orrery/contracts`. They are not generated domain models, runtime validation, persistence schemas or live enforcement. The ontology JSON remains canonical; generated files are derivative and CI-checked.

Relationship cardinality is represented as two directional multiplicities: `domainToRange` (range instances per domain instance) and `rangeToDomain` (domain instances per range instance). Each multiplicity has a non-negative integer `min` and an integer `max`, or `null` for unbounded. Symmetric relationships must declare identical multiplicities in both directions. Property cardinality remains a compact string notation. The validator checks the structure and internal consistency of these declarations; it does not yet prove that runtime components enforce them.


## Typed property references

A property `type` beginning with `orrery:` is a reference to a registered ontology term and MUST resolve. A relationship term cannot be used as a property value type. A property constrained by a controlled value set declares that set explicitly through `valueSet`; the referenced key MUST exist in the registry's `controlledValues` object, and its data type MUST be `string`. Primitive or implementation-defined property types remain ordinary strings and are not implicitly treated as ontology terms. This avoids guessing whether an unqualified type token is a primitive, a domain-specific type or a misspelt value-set name.

## Semantic record envelope

The transport-neutral object/relationship envelope and its deliberately narrow structural guard are defined by [ADR-0016](../decisions/ADR-0016-semantic-record-envelope-and-validation-boundary.md) and implemented in `packages/contracts`. A successful envelope check is not ontology-aware semantic validation. Term resolution, property validation, provenance and graph-scope cardinality enforcement remain separate responsibilities.
