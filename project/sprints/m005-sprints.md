# M005 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S005-01 Transformation Contracts and Registry

**Goal:** Define schemas, invariants and registry.

### Work
- [ ] Input/output contracts
- [ ] pre/postconditions
- [ ] provenance
- [ ] loss/reversibility
- [ ] versioning/compatibility.

### Acceptance
- [ ] Invalid mappings rejected
- [ ] loss explicit
- [ ] source unchanged
- [ ] provenance inspectable.

## S005-02 Projection, Restriction and Composition

**Goal:** Implement initial transformations and safe composition.

### Work
- [ ] Projection/restriction
- [ ] aggregation/decomposition
- [ ] composition
- [ ] differencing
- [ ] property tests.

### Acceptance
- [ ] Incompatible composition rejected
- [ ] restriction preserves retained data
- [ ] deterministic operations.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
