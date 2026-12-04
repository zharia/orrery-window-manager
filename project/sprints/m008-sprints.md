# M008 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S008-01 — Semantic Graph and Core Ontology

**Goal:** Implement typed semantic relationships and settled Workspace/Context/Dev Container configuration/LaunchAttempt/ApplicationInstance distinctions.

### Work
- [ ] Graph/traversal and typed relationship contracts.
- [ ] Provenance/confidence model.
- [ ] Context schema, stable identity and persistent definition.
- [ ] Environment profile/source reference is reusable and points to standard Dev Container configuration; no ORRERY-defined base configuration schema.
- [ ] Context selects a reusable Environment profile/source containing standard `devcontainer.json` configuration; the profile may be shared, but Context identity/lifecycle/data policy remain distinct.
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

## S008-04 — Dev Container Configuration and Desktop Integration

**Goal:** Integrate the standard Dev Container configuration and upstream ecosystem with ORRERY's mediated desktop and Context policies.

### Work
- [ ] Resolve standard `devcontainer.json` semantics through the upstream CLI/ecosystem wherever possible.
- [ ] Support image/build, workspace, mounts, user, environment, Features, lifecycle and port semantics according to the documented implementation matrix.
- [ ] Manage secrets separately from ordinary configuration and redact them from logs/diagnostics.
- [ ] Implement additive, namespaced and versioned ORRERY Context extensions without shadowing standard fields.
- [ ] Resolve the combined configuration to an immutable create/rebuild execution plan.
- [ ] Validate requested mounts, devices, privileged operations, ports and host integrations against ORRERY policy.
- [ ] Reject unsupported or policy-denied required settings; never silently alter standard semantics or weaken isolation.
- [ ] Implement Wayland, portals, PipeWire, clipboard, D-Bus, notification, GPU/device and filesystem mediation as explicit integrations.

### Acceptance
- [ ] Standard Dev Container fields retain their specification-defined semantics.
- [ ] Base configuration is not duplicated in an ORRERY-native schema; an Environment profile is only a source reference.
- [ ] ORRERY extensions are versioned and namespaced.
- [ ] Supported features and known deviations are documented in a conformance matrix.
- [ ] Rebuild preserves explicitly persistent workspace/home/configuration data.
- [ ] Required host integrations fail closed; optional ones follow explicit degraded policy.
- [ ] No unrestricted host home, session D-Bus or Wayland socket is exposed by default.
- [ ] No application capability or universal launch-contract framework is introduced.

## Milestone integration review

Record delivered/not delivered, exact tests/commands, evidence/PR, defects/follow-up and ontology/ADR/docs updated. M008 is not complete until the first two-Context container journey and fail-closed tests pass.
