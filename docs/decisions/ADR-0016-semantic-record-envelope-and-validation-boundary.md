# ADR-0016 — Semantic Record Envelope and Validation Boundary

- Status: Accepted
- Date: 2026-12-07
- Decision owners: ORRERY architecture
- Related: ADR-0008, ADR-0011, ADR-0014, ADR-0015; ORRERY Ontology 1.0.0

## Context

The ontology now provides stable term identifiers, typed relationship endpoints, directional cardinalities and controlled value-set declarations. Cross-process contracts need a minimal representation for an instance classified by an ontology term and for an instance of a typed relationship.

This representation must not conflate ontology terms with record identifiers, native Wayland handles, renderer scene nodes, database keys or broker addresses. It must also avoid pretending that a single record can prove graph-wide cardinality constraints.

## Decision

### 1. Distinct object and relationship records

A semantic object record has:
- `recordType: "object"`;
- a stable, opaque `recordId`;
- the `ontologyVersion` used to interpret the record;
- a non-relationship `termId`;
- a property map keyed by ontology property names.

A semantic relationship record has:
- `recordType: "relationship"`;
- a stable, opaque `recordId`;
- the `ontologyVersion` used to interpret the record;
- a `relationshipId` naming the ontology relationship;
- explicit `domain` and `range` references.

Each endpoint reference carries both `recordId` and `termId`. The record identifier resolves an instance; the term identifier allows ontology-aware endpoint checking without trusting a caller's label.

### 2. Identity and ownership

- Ontology term IDs classify records; they are not record IDs.
- Record IDs are independent of native Wayland object IDs, process IDs, scene-node IDs, database keys and Hyrx routing identifiers.
- A record envelope does not grant authority to create, mutate or own the referenced domain object.
- The canonical semantic runtime remains authoritative for domain identity and policy. The compositor remains authoritative for native surface facts and presentation.

### 3. Validation layers

The first implementation provides only an envelope guard. It checks the discriminant, non-empty record identity, semantic ontology-version syntax, term-ID namespace shape, property-map shape and relationship endpoint-reference shape. Its return type preserves term identifiers as strings: it deliberately does not narrow a syntactically valid identifier to the generated registered-term union.

The guard does **not**:
- prove that a syntactically valid term ID exists in the selected ontology version;
- validate property names, property value types, controlled values or property cardinalities;
- resolve endpoint records or verify their actual term IDs;
- enforce relationship cardinalities;
- establish provenance, truth, process membership or authority.

Those checks belong to a subsequent ontology-aware validator. It must consume the canonical ontology registry rather than a duplicated schema.

### 4. Graph completeness and cardinality

Directional maximum cardinalities can be checked against a known graph scope. Minimum cardinalities are meaningful only when the validation scope is declared complete for the relevant relationship domain. A partial query result, filtered Workspace projection, cache fragment or renderer scene must never fail merely because omitted records are outside its scope; nor may it be treated as proof that a minimum is satisfied.

Graph validation must therefore distinguish at least:
- record-local validation;
- referential validation within a declared graph scope;
- cardinality validation over a complete authoritative scope.

No graph-wide cardinality enforcement is introduced by this ADR.

### 5. Deliberate exclusions

This envelope does not yet define:
- persistence, database transactions or storage identifiers;
- property-specific primitive encodings beyond a generic JSON-compatible value map;
- temporal validity, revision history or conflict resolution;
- provenance and confidence payloads;
- graph snapshot completeness declarations;
- scene-graph or presentation projection records.

These require separate normative decisions. In particular, the envelope guard must not be described as full semantic validation.

## Consequences

- TypeScript consumers can distinguish object records from relationship records and use ontology-derived term unions.
- Record identity is explicitly separate from ontology identity and native implementation handles.
- A narrow runtime guard is available at untrusted transport boundaries.
- Full semantic validation remains a separate layer and must not be inferred from a successful envelope check.
- Future record changes require compatibility review across TypeScript, Rust and Hyrx contracts.
