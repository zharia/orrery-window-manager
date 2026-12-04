# M008 — Contextual and Semantic Architecture

- Status: Planned
- Objective: Deliver semantic graph foundations and the normative Context/Dev Container/Workspace model, including Context-owned container execution.
- Dependencies: M003, M005.

## Scope

- Typed semantic relationships, provenance and confidence.
- Analytical section/restriction/compatibility operations where formally defined.
- Persistent Context definitions and Context-owned container execution environments.
- Container runtime adapter and Context lifecycle orchestration.
- Reusable Environment profiles referencing standard Dev Container configuration sources; no parallel ORRERY schema.
- Standard `devcontainer.json` as the definitive base configuration for each Context, with additive ORRERY metadata/policy.
- Explicit Context filesystem, mounts, persistent data and resource policy.
- Required namespace/filesystem isolation and fail-closed host capability validation.
- LaunchAttempt outcomes and confirmed ApplicationInstance-to-Context affinity.
- Workspace/Context independence and one-Workspace-per-window presentation.
- Explicitly mediated desktop integration.

## Explicit exclusions

- Virtual-machine equivalence or protection against kernel compromise.
- No hard dependency on Docker Engine or OCI as a domain requirement; Docker Engine is the initial compatibility candidate behind the adapter, and alternatives must meet the same conformance/isolation contract.
- A competing ORRERY-native schema for standard Dev Container fields.
- General Resource ontology/provider/reconciliation.
- Application capability declarations, registry, grants or negotiation.
- Generic Host Capability Broker.
- Universal application launch compatibility framework.
- Per-application containers inside a Context.
- Automatic process migration between Contexts.
- Simultaneous multi-Workspace window cloning.
- Unrestricted host filesystem/session/device exposure.

## Acceptance criteria

- [ ] Shared identity and typed relationships are stable.
- [ ] Explicit/inferred edges remain distinct.
- [ ] Restriction and compatibility operations are deterministic and accurately defined.
- [ ] Every Context owns a containerised execution environment.
- [ ] Different Contexts have distinct container execution domains by default.
- [ ] Required filesystem and namespace isolation is enforced and tested.
- [ ] Missing required runtime/isolation capabilities fail closed; no host-process fallback.
- [ ] Context container lifecycle is deterministic and reconciled.
- [ ] Container recreation preserves Context identity and explicitly persistent data.
- [ ] Environment profiles reference standard Dev Container configuration sources and may be reused across Contexts without sharing Context identity/lifecycle.
- [ ] Each Context pins/adopts a profile/source revision or resolved snapshot; profile updates do not silently change existing Contexts.
- [ ] Standard Dev Container configuration is resolved using the upstream CLI/ecosystem wherever possible.
- [ ] ORRERY Context metadata/policy is additive, namespaced and versioned; standard fields are not shadowed.
- [ ] Unsupported or policy-denied required settings are reported and rejected; staged support is documented in a conformance matrix.
- [ ] Every confirmed ApplicationInstance has exactly one immutable Context association.
- [ ] ApplicationInstance creation requires verified process membership inside the target container.
- [ ] Workspace switching does not alter Context membership or process/container lifecycle.
- [ ] Every managed top-level window has exactly one Workspace assignment.
- [ ] Host integrations are explicit, mediated and tested on supported hosts.
- [ ] Secrets are not exposed in ordinary configuration, logs or diagnostics.
- [ ] Mathematical claims match implemented definitions.
- [ ] Dropped Resource/capability/broker concepts do not re-enter under new terminology.

See [Context Execution Model](../../docs/architecture/CONTEXT_EXECUTION_MODEL.md), [Dev Container Architecture](../../docs/architecture/DEV_CONTAINER_ARCHITECTURE.md), [Context Integration Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) and [Architecture Closure](../../docs/architecture/ARCHITECTURE_CLOSURE.md).
