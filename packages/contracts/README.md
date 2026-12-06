# Contracts

Versioned domain and cross-process contracts. Define command/event/snapshot envelopes, identifiers, errors, protocol versions and shared schemas. Contract changes require compatibility tests on both Rust and TypeScript sides. Do not place database-specific query types here.

The seed currently defines only a versioned outer envelope. It does not yet encode the complete ontology or payload schemas. Add command-specific validation, stable error codes and compatibility fixtures in S002-01/S002-02.


## Ontology relationship types

The package re-exports generated, ontology-derived relationship cardinality types from `@orrery/ontology`. `OntologyRelationshipCardinalityById` preserves each registered relationship's directional minimum and maximum as literal TypeScript types; `OntologyRelationshipCardinalityOf<Id>` selects the contract for a particular relationship. These declarations are compile-time metadata, not runtime relationship records or enforcement. The canonical ontology remains authoritative.

## Semantic record envelopes

`semantic-records.ts` defines the transport-neutral object/relationship record discriminated union and a narrow `isSemanticRecordEnvelope` guard. Object records carry an ontology term ID and a property map; relationship records carry a relationship term ID and explicit domain/range references. Record IDs remain distinct from ontology IDs and native handles.

The guard validates envelope shape only and returns envelope-level types whose term identifiers remain strings. It does not resolve terms against a registry, validate properties, establish provenance or enforce graph cardinalities. See [ADR-0016](../../docs/decisions/ADR-0016-semantic-record-envelope-and-validation-boundary.md) for the normative validation boundary.
