# M008 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S008-01 — Semantic Graph and Core Ontology

**Goal:** Implement typed semantic relationships and settled Workspace/Context/Dev Container configuration/LaunchAttempt/ApplicationInstance distinctions.

### Work
- [ ] Graph/traversal and typed relationship contracts.
- [ ] Provenance/confidence model.
- [ ] Context schema, stable identity and persistent definition.
- [ ] Context configuration is based on standard `devcontainer.json` plus namespaced ORRERY extensions; no parallel schema for standard fields.
- [ ] LaunchAttempt record and outcome contract.
- [ ] Confirmed ApplicationInstance-to-Context association and immutable affinity.
- [ ] Active Context as default launch target, independent of focus and Workspace.
- [ ] Workspace presentation relationships independent of Context execution.
- [ ] Explicit/inferred edges and query tests.

### Acceptance
- [ ] Shared entities retain stable identity.
- [ ] Every confirmed ApplicationInstance has exactly one Context association.
- [ ] Active Context changes do not migrate running instances.
- [ ] Workspace changes do not alter execution policy or process/container lifecycle.
- [ ] Every managed top-level window has one Workspace assignment.
- [ ] Embedding similarity is not treated as a factual edge.

## S008-02 — Sections, Restriction and Compatibility

**Goal:** Implement analytical section operations, distinct from execution Contexts.

### Work
- [ ] Base regions/sections and explicit ViewScope/Section terminology.
- [ ] Restriction.
- [ ] Overlap compatibility.
- [ ] Conflict reporting.
- [ ] Gluing only where formal conditions are defined.

### Acceptance
- [ ] Definitions match implementation.
- [ ] Incompatible overlaps are never silently merged.
- [ ] Analytical sections/scopes are not conflated with execution Contexts.

## S008-03 — Context Container Runtime and Launch Attribution

**Goal:** Implement a Context-owned isolated container execution environment and truthful application attribution.

### Work
- [ ] Define container-runtime adapter contract and host capability model.
- [ ] Technical spike for rootless runtime, rootfs/image construction and namespace support.
- [ ] Define Context create/start/stop/rebuild/recreate/delete lifecycle.
- [ ] Define persistent versus disposable filesystem/storage classes.
- [ ] Establish required user/mount/PID/IPC/UTS and network isolation policy.
- [ ] Establish capability reduction, seccomp, available LSM policy and cgroups v2 resource controls.
- [ ] Context supervisor/init and deterministic process-tree shutdown.
- [ ] Launch application processes inside the selected Context container.
- [ ] LaunchAttempt state machine: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out, unknown.
- [ ] Create ApplicationInstance only after process membership inside the target container is confirmed.
- [ ] Fail closed when required isolation/runtime support is unavailable; no host-process fallback.
- [ ] Keep app-specific invocation semantics outside generic ORRERY contract.

### Acceptance
- [ ] Applications launched into one Context execute inside its container.
- [ ] Different Contexts have distinct container identities and execution domains.
- [ ] Filesystem and process isolation between two Contexts is demonstrated.
- [ ] Required isolation failure prevents launch; negative test proves no host fallback.
- [ ] Context shutdown/rebuild/recovery is deterministic.
- [ ] Designated persistent data survives container recreation.
- [ ] Active Context changes do not migrate running applications.
- [ ] Only confirmed process membership creates a Context-bound ApplicationInstance.
- [ ] Delegated/unattributed activation never receives false Context attribution.
- [ ] No universal application compatibility framework is introduced.

## S008-04 — Dev Container-Informed Environment and Desktop Integration

**Goal:** Implement declarative Environment configuration and the mediated host integration needed for usable containerised desktop applications.

### Work
- [ ] Versioned Environment schema informed by Dev Container concepts.
- [ ] Base image/rootfs and reproducible build inputs.
- [ ] Workspace folder, mounts, container user and user mapping.
- [ ] Environment variables and separately managed secrets.
- [ ] Feature/provisioning model and supply-chain policy.
- [ ] Lifecycle operations with bounded timeouts, idempotence and failure semantics.
- [ ] Explicit port-forwarding and network policy.
- [ ] Validate configuration and retain last-known-good state on invalid updates.
- [ ] Wayland compositor endpoint/proxy or equivalent Context-aware mediation.
- [ ] XDG Desktop Portal file/document integration.
- [ ] PipeWire playback/capture, clipboard, D-Bus and notification policy.
- [ ] Explicit GPU/device access and security implications.
- [ ] Host filesystem access only through explicit mounts/portals.
- [ ] Reject or report unsupported configuration fields; never silently ignore them.

### Acceptance
- [ ] Environment is declarative and broader than dotenv.
- [ ] Environment may be reused across Contexts.
- [ ] Environment resolves to immutable create/rebuild specifications.
- [ ] Rebuild preserves explicitly persistent workspace/home/configuration data.
- [ ] Secrets are not stored/displayed as ordinary plaintext configuration.
- [ ] Required host integrations fail closed; optional ones follow explicit degraded policy.
- [ ] No unrestricted host home, session D-Bus or Wayland socket is exposed by default.
- [ ] Desktop integration uses existing Linux mechanisms where practical.
- [ ] No application capability registry or generic Host Capability Broker is introduced.
- [ ] UI/documentation makes effective isolation and host access legible.

## Milestone integration review

Record delivered/not delivered, exact tests/commands, evidence/PR, defects/follow-up and ontology/ADR/docs updated. M008 is not complete until the first two-Context container journey and fail-closed tests pass.
