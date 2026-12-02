# M003 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S003-01 Ontology Registry and Core Schemas

**Goal:** Create machine-readable ontology and term lifecycle.

### Work
- [ ] Stable IDs
- [ ] formalise Entity, InformationSpace, Relationship, Context, Representation, Transformation
- [ ] lifecycle/validators
- [ ] distinguish canonical entity, representation, scene-node and renderer-resource identity namespaces.

### Acceptance
- [ ] Complete term records
- [ ] duplicate IDs rejected
- [ ] compatibility review
- [ ] positive/negative tests
- [ ] tests prove presentation hierarchy/visibility cannot create semantic facts.

## S003-02 Information-Space and Relationship Model

**Goal:** Implement independent spaces and typed relationships.

### Work
- [ ] Space registry/families
- [ ] typed relationships/provenance/validity
- [ ] identity independent of native handles
- [ ] queries
- [ ] define renderer-neutral scene-node correspondence and aggregate membership/omission contracts.

### Acceptance
- [ ] Same entity shared across spaces
- [ ] explicit/inferred/predicted distinct
- [ ] proximity never creates semantic edge
- [ ] scene references resolve to canonical identities without duplicating domain truth
- [ ] scene aggregation and lossy projection disclose membership/coverage.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
