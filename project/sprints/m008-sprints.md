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
## S008-04 Context Integration and Host Capabilities

**Goal:** Define and implement the host-integration contract that makes isolated Contexts usable as first-class desktop execution environments without exposing unrestricted host-session authority.

### Work
- [ ] Define declarative capability configuration and schema/versioning, separating requested policy from effective grants and enforcement status
- [ ] Define Host Capability Broker responsibility and narrow interfaces to native enforcement authorities
- [ ] Define per-Context Wayland connection/client attribution and compositor-enforced protocol policy
- [ ] Define clipboard policy for intra-Context, host and cross-Context transfers, preserving Wayland ownership/MIME/lazy-transfer semantics
- [ ] Integrate scoped file/document access through XDG Desktop Portal where supported
- [ ] Define separate PipeWire playback, capture and camera/video grants
- [ ] Define screencast, remote desktop and virtual-input privilege boundaries
- [ ] Define notification and URI routing without cross-Context delegated activation
- [ ] Define outbound network, forwarded-port scope, bind address, lifetime and collision behaviour
- [ ] Define SSH/GPG/credential-agent forwarding without exposing credential files or unrestricted session D-Bus
- [ ] Define GPU/render and device grants, compatibility probing and host-specific limitations
- [ ] Define bounded lifecycle hooks, reusable Features, provisioning stages and configuration-revision semantics
- [ ] Define revocation, broker restart, unavailable backend, required/optional capability and degraded-mode behaviour
- [ ] Implement policy-unit and native-boundary integration tests for supported host capabilities

### Acceptance
- [ ] No unrestricted host home, session D-Bus, Wayland/PipeWire sockets, credentials or device tree exposed by default
- [ ] Ordinary display access does not imply screencast, remote desktop or input injection
- [ ] Clipboard intra-Context, host and cross-Context policies are distinct and tested
- [ ] File chooser/document grants are scoped; failure never falls back to unrestricted host paths
- [ ] Audio playback, capture and camera/video are distinct capabilities
- [ ] Port forwarding defaults to loopback; LAN/public exposure requires explicit policy
- [ ] Capability requested, approved, effective and enforced states are independently observable
- [ ] Unsupported required capabilities fail closed; optional capabilities follow explicit fallback policy
- [ ] Cross-Context transfer is explicit and does not merge execution domains
- [ ] Context configuration changes do not mutate running ApplicationInstances
- [ ] Broker/backend failure and revocation do not silently widen access
- [ ] Native-boundary evidence exists for every capability claimed as enforced
