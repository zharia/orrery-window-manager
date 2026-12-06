# Contracts

Versioned domain and cross-process contracts. Define command/event/snapshot envelopes, identifiers, errors, protocol versions and shared schemas. Contract changes require compatibility tests on both Rust and TypeScript sides. Do not place database-specific query types here.

The seed currently defines only a versioned outer envelope. It does not yet encode the complete ontology or payload schemas. Add command-specific validation, stable error codes and compatibility fixtures in S002-01/S002-02.


## Ontology relationship types

The package re-exports generated, ontology-derived relationship cardinality types from `@orrery/ontology`. `OntologyRelationshipCardinalityById` preserves each registered relationship's directional minimum and maximum as literal TypeScript types; `OntologyRelationshipCardinalityOf<Id>` selects the contract for a particular relationship. These declarations are compile-time metadata, not runtime relationship records or enforcement. The canonical ontology remains authoritative.
