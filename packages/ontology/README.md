# Ontology Package

This package contains ORRERY's canonical, machine-readable vocabulary, integrity validator and deterministic TypeScript identifier generation.

## Contents

- [`ontology.json`](ontology.json) — canonical term registry: stable IDs, definitions, kinds, properties, relationships, cardinalities, invariants and controlled values.
- [`ontology.schema.json`](ontology.schema.json) — JSON Schema 2020-12 structural contract for registry documents.
- [`src/index.mjs`](src/index.mjs) — dependency-free semantic validator and registry loader.
- [`scripts/generate-types.mjs`](scripts/generate-types.mjs) — deterministic generator for TypeScript ontology identifier declarations.
- [`src/generated.d.ts`](src/generated.d.ts) — generated term-ID and term-kind declarations consumed by `@orrery/contracts`.
- [`test/ontology.test.mjs`](test/ontology.test.mjs) — positive, negative and generation-conformance tests.

## Commands

Run from the repository root or this package:

- `pnpm --filter @orrery/ontology validate` — validate the canonical registry.
- `pnpm --filter @orrery/ontology generate` — regenerate TypeScript ontology identifiers after a registry change.
- `pnpm --filter @orrery/ontology check-generated` — fail if generated declarations are stale.
- `pnpm --filter @orrery/ontology typecheck` — syntax-check validator and generator.
- `pnpm --filter @orrery/ontology test` — run ontology conformance tests.

The package build validates the registry and checks generated declarations. The root workspace's recursive build, typecheck and test commands include this package.

## Validation boundary

The validator checks required term metadata, stable identifier syntax and namespace/kind agreement, uniqueness, recognised term kinds and lifecycle states, relationship endpoint declarations and references, explicit endpoint-kind agreement, namespaced property type references, controlled value-set references, property cardinalities, controlled-value uniqueness and global invariants.

The JSON Schema defines the structural document contract. Cross-reference integrity and ontology-specific rules are enforced by the package validator.

Generated TypeScript declarations provide closed unions for ontology term IDs and kind-specific IDs. They do not generate domain entities, runtime validators, persistence schemas, database migrations, Rust models or live semantic enforcement. Property declarations distinguish ordinary data types from ontology term references and explicitly named controlled value sets. The canonical JSON registry remains the sole source of truth; generated declarations must never be edited by hand.

A passing registry test proves the vocabulary file satisfies these checks. It does not prove the compositor, container runtime or services implement every ontology invariant.
