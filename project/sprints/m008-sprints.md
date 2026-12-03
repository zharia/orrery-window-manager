# M008 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S008-01 Context and Semantic Graph

**Goal:** Implement typed relationships and the canonical Context model: persistent logical application/resource grouping with execution-policy ownership.

### Work
- [ ] Graph/traversal
- [ ] provenance/confidence
- [ ] Context schema, stable identity and policy revision
- [ ] ApplicationInstance-to-Context association and immutable affinity contract
- [ ] Context resource declarations and explicit shared-resource grants
- [ ] active Context as default launch target, independent of focused application and active Workspace
- [ ] explicit/inferred edges
- [ ] query and launch-contract tests.

### Acceptance
- [ ] Shared entities/resources retain stable identity and are not duplicated by Context-specific views
- [ ] Every ApplicationInstance has exactly one Context association
- [ ] Existing instances retain Context affinity when active Context or Workspace changes
- [ ] Workspace-to-Context presentation is many-to-many; a Workspace may show multiple Contexts
- [ ] Environment composition may span Contexts without merging execution policy
- [ ] provenance queryable
- [ ] embedding similarity not factual edge.

## S008-02 Sections, Restriction and Compatibility

**Goal:** Implement analytical section operations. These sections and view scopes are distinct from the ORRERY Context execution-domain concept.

### Work
- [ ] Base regions/sections and explicit ViewScope/Section terminology
- [ ] restriction
- [ ] overlap compatibility
- [ ] conflict reporting
- [ ] gluing only when valid.

### Acceptance
- [ ] Definitions match implementation
- [ ] incompatible overlaps never silently merged
- [ ] Analytical sections/scopes are not conflated with application execution Contexts.


## S008-03 Context Policy and Launch Contract

**Goal:** Define and implement the runtime contract that turns a persistent Context definition into a policy-bound application launch request. Kernel-level isolation enforcement is validated and hardened as a separate production-security workstream.

### Work
- [ ] Define versioned Context execution-policy schema
- [ ] Define resource visibility and rights, explicit sharing, network/device/service grants and resource budgets
- [ ] Define policy revisioning and compatibility/migration behaviour
- [ ] Define Context Execution Manager module boundary inside Node runtime
- [ ] Define execution-domain preparation and application launch state machine
- [ ] Define process-tree, supervisor and native-surface association records
- [ ] Specify single-instance, D-Bus activation, URI handler and helper-process behaviour
- [ ] Define explicit failure/degraded outcomes when host enforcement capabilities are unavailable
- [ ] Document Linux mechanism mapping and security assumptions in CONTEXT_EXECUTION_MODEL.md

### Acceptance
- [ ] Context policy is canonical runtime state and independent of kernel handles and filesystem paths
- [ ] ApplicationInstance Context affinity is immutable and tested
- [ ] New launch requests identify their target Context and policy revision
- [ ] Existing application processes are never migrated when active Context changes
- [ ] Incompatible policies cannot share an execution domain
- [ ] Policy compilation and enforcement capability probing are independently testable
- [ ] No claim of kernel isolation is made until boundary tests pass on supported hosts

## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
