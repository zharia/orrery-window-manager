# Ontology Package

This package contains ORRERY's canonical, machine-readable vocabulary.

- [`ontology.json`](ontology.json) — stable term IDs, definitions, kinds, typed properties, relationships, cardinalities, invariants and controlled values.
- [Ontology Governance](../../docs/ontology/ONTOLOGY_GOVERNANCE.md) — contribution, lifecycle, validation and compatibility rules.
- [ORRERY Ontology](../../docs/ontology/ORRERY_ONTOLOGY.md) — human-readable normative explanation.
- [Ontology Changelog](../../docs/ontology/ONTOLOGY_CHANGELOG.md) — versioned semantic changes.

The registry is a vocabulary source, not by itself a runtime schema, generated type package, database schema or proof of implementation. Validators, generated contracts and conformance tests must be added and demonstrated before those capabilities are claimed.

Proposed terms are not accepted terms. Changes to identity, cardinality, relationship semantics or persisted meaning require architecture review and, where material, an ADR.
