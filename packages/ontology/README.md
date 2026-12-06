# Ontology Package

This package contains ORRERY's canonical, machine-readable vocabulary and its first executable integrity checks.

## Contents

- [`ontology.json`](ontology.json) — canonical term registry: stable IDs, definitions, kinds, properties, relationships, cardinalities, invariants and controlled values.
- [`ontology.schema.json`](ontology.schema.json) — JSON Schema 2020-12 structural contract for registry documents.
- [`src/index.mjs`](src/index.mjs) — dependency-free runtime validator and registry loader.
- [`test/ontology.test.mjs`](test/ontology.test.mjs) — positive and negative conformance tests.

## Commands

Run from the repository root or this package:

- `pnpm --filter @orrery/ontology validate` — validate the canonical registry.
- `pnpm --filter @orrery/ontology typecheck` — syntax-check the validator.
- `pnpm --filter @orrery/ontology test` — run ontology conformance tests.

The root workspace's recursive build, typecheck and test commands include this package.

## Validation boundary

The validator checks required term metadata, stable identifier syntax, uniqueness, recognised term kinds and lifecycle states, relationship references and required relationship semantics, property cardinalities, controlled-value uniqueness and global invariants.

The JSON Schema defines the structural document contract. Cross-reference integrity and ontology-specific rules are enforced by the package validator.

This is not yet a generated TypeScript/Rust domain model, persistence schema, database migration or runtime semantic enforcement layer. Those require separate design and conformance work. A passing registry test proves the vocabulary file satisfies these checks; it does not prove the compositor, container runtime or services implement every ontology invariant.
