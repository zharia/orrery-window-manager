# Architecture Closure and Decision Register

**Status:** Normative decisions. Foundational Context container semantics are settled; runtime implementation choices remain subject to technical validation.

## Settled domain model

- **Context** is a persistent owner of a containerised execution environment, its lifecycle, isolation policy and explicitly persistent data.
- Applications launched into one Context execute inside its container and share its execution domain.
- Different Contexts have distinct container execution domains by default.
- Every confirmed **ApplicationInstance** belongs to exactly one Context for its lifetime.
- Active Context changes the default target for future launches only; it never migrates running processes.
- **Context base configuration** is standard `devcontainer.json`, authoritative under the Dev Container specification. ORRERY-specific extensions are additive and namespaced; no parallel schema defines standard fields.
- **Workspace** is a spatial work area in the shared 3D world, with its own frame, Window placements and default camera view; it is independent of execution policy.
- Each native top-level window belongs to exactly one Workspace at a time. Moving it is an explicit assignment/placement operation; switching Workspaces continuously navigates the camera to another work area's default view.
- Application-specific launch contracts are not generalised by ORRERY.
- General Resources ontology, application capabilities and Host Capability Broker are not part of the current model.

## Desktop integration and component ownership decisions

ORRERY follows an integration-first strategy: adopt existing Linux/Wayland applications and services, prefer established protocols/APIs, integrate existing libraries/frameworks and compose compatible software before building replacements. Conventional desktop facilities are not an ORRERY reinvention objective. Existing clients remain independent Wayland clients wherever possible; React is optional for ORRERY-specific interfaces, not a universal component framework.

Rust/Smithay provides the compositor foundation. ORRERY implements the spatial-desktop policy and native integration required to host and coordinate clients. Standard Wayland protocols are preferred over bespoke component protocols; protocol availability and compatibility are validated against the selected implementation. Additional compositor-side component semantics are introduced only where standard client roles/protocols cannot express a demonstrated requirement. The semantic runtime remains authoritative for domain state and operations. Hyrx is used when asynchronous coordination or process boundaries justify it, not as a mandatory transport for all UI interactions. Client/component failure must remain isolated from compositor integrity and unrelated desktop operation. See [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md), [ADR-0011](../decisions/ADR-0011-compositor-owned-desktop-component-model.md) and [ADR-0012](../decisions/ADR-0012-integration-first-desktop-ecosystem.md).

## Terminal application and hosting decision

ORRERY does not build a terminal emulator. It adopts an existing emulator behind a replaceable terminal-host integration boundary and provides native compositor-managed terminal surfaces for embedded desktop use. OpenTUI is the preferred framework for ORRERY-authored terminal applications; it is not the graphical Strategic Interface renderer. The same terminal applications remain usable in external terminals such as Ghostty and Kitty. Ghostty/libghostty is an embedded-backend candidate only, pending a feasibility spike; Kitty is an external-host compatibility target. Context owns process execution/lifecycle, the emulator owns terminal emulation/rendering, and the compositor/Workspace system owns native surface presentation. See [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md) and [ADR-0010](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md).

## Foundational Dev Container decision

The Dev Container specification and `devcontainer.json` are the definitive base specification for each Context. An ORRERY Context is a superset; standard fields retain native semantics, and ORRERY adds namespaced, versioned extensions. No parallel schema duplicates standard concepts. The upstream CLI/ecosystem is preferred. Implementation may be staged against a documented conformance matrix. See [Dev Container Architecture](DEV_CONTAINER_ARCHITECTURE.md) and [ADR-0009](../decisions/ADR-0009-devcontainer-as-context-base-spec.md).

## Context container boundary

Every Context MUST own a containerised execution environment. A supervisor, systemd unit/scope or cgroup is orchestration/resource governance, not a substitute for container isolation.

The container implementation must provide a distinct filesystem view and supported namespace/security/resource controls. Prefer rootless operation, least privilege, explicit host integration and evidence-backed security claims. Separate Contexts are isolated by default.

**No host-process fallback.** If required runtime or isolation capabilities are unavailable, Context-managed launch fails explicitly. It MUST NOT silently execute applications on the host while presenting them as Context members.

A container is not a VM and does not guarantee protection against kernel compromise. Exact runtime, rootfs/image strategy, user mapping, network defaults, LSM/seccomp policy and desktop mediation remain technical decisions, but cannot overturn the container requirement.

## Accepted configuration defaults

- Context definitions persist across reboot; running containers/processes follow explicit session/restart policy.
- `devcontainer.json` is the definitive base specification for each Context; ORRERY Contexts are supersets.
- An Environment profile is a reusable reference to a standard Dev Container configuration source; it does not own Context identity, runtime or persistent-data policy.
- Each Context records the profile/source revision or snapshot it has adopted; profile updates require explicit adoption and do not silently change existing Contexts.
- Each Context selects one profile/source revision; the same profile may be referenced by multiple Contexts without sharing their runtime or persistent data.
- Standard Dev Container fields retain their native semantics; no parallel base Environment schema.
- ORRERY extensions are additive, namespaced and versioned.
- Dev Container configuration plus ORRERY policy resolves to an immutable execution plan for each create/rebuild.
- Persistent workspace/home/configuration data is explicitly distinguished from disposable container state.
- Host paths and devices are never exposed implicitly.
- Secrets are separate from ordinary Dev Container/Context configuration values and must be redacted.
- Lifecycle operations and provisioning are part of the architectural model; implementation sequencing may be staged, but they are not categorically excluded.

## Workspace cardinality

- Every managed native top-level window has exactly one Workspace assignment at a time.
- A window is not duplicated or simultaneously visible as independent copies in several Workspaces.
- Moving a window changes only its Workspace presentation assignment, not its ApplicationInstance or Context.
- One ApplicationInstance may own multiple native windows; each window has its own single Workspace assignment.
- A Context may therefore be represented in several Workspaces through different windows or ApplicationInstances.
- Workspace switching is continuous camera navigation through the shared scene, not a visibility toggle or scene swap. Workspaces and their Windows remain composed; out-of-frustum Windows are not semantically hidden.
- Navigation does not change Window assignment, Context membership, process execution or container lifecycle. Active navigation and in-flight camera pose are transient; Workspace default views and arrangements are durable.

## Launch attribution contract

Separate a **LaunchAttempt** from a confirmed **ApplicationInstance**.

A LaunchAttempt records request identity, selected application, target Context, Context configuration revision, timestamps and outcome. Outcomes:

- `requested`: request accepted for processing.
- `handed_off`: invocation handed to selected application/desktop integration, process membership not confirmed.
- `confirmed`: process observed inside target Context container; create/associate ApplicationInstance.
- `delegated_unattributed`: activation forwarded to an existing/external process and Context membership cannot be established.
- `failed`: invocation or Context preparation failed.
- `timed_out`: confirmation did not arrive within bounded launch window.
- `unknown`: evidence cannot establish result.

Only `confirmed` creates a Context-bound ApplicationInstance. Delegated, timed-out or unknown attempts remain attempts. A later observation may reconcile only when evidence proves process membership. Window-to-instance association likewise requires reliable native client/process attribution.

## First end-to-end journey

1. Create/select a persistent Context.
2. Associate its selected Environment profile/source and ORRERY metadata/policy; resolve and validate the combined execution plan.
3. Prepare and start the Context container with required isolation.
4. Activate Context as default launch target.
5. Launch an application inside the container.
6. Confirm process membership before creating ApplicationInstance.
7. Present its window in exactly one Workspace through mediated desktop integration.
8. Switch Workspaces without affecting execution or container lifecycle.
9. Select a second Context and launch another application in its distinct container.
10. Verify filesystem/process/network isolation and explicit host-integration policy.
11. Verify unsupported isolation fails closed and never falls back to host execution.

## Deferred implementation choices, not deferred requirements

Docker Engine is the initial runtime candidate. Runtime adapter conformance, OCI compatibility, rootfs construction, distribution support matrix, exact desktop portal/proxy architecture, GPU mediation and the staged Dev Container conformance matrix require technical spikes/ADRs. These are implementation decisions. They do not reopen the normative base specification or make containerisation/isolation optional.

## Integration-first anti-duplication rule

A proposal to implement functionality already present in the Linux/Wayland ecosystem MUST identify the existing applications, services, protocols, libraries or frameworks considered and document why adoption or integration is inadequate. Prefer interoperability through standard protocols and narrow adapters. Do not require React, an ORRERY-specific plugin API or a bespoke component registry for software that can participate as an ordinary Wayland client. This rule applies to launchers, panels, docks, notifications, status utilities, settings interfaces, terminal hosting and other conventional desktop facilities.

## Change control and anti-regression rule

A change to a settled invariant requires an ADR, affected-document update, migration impact and tests. Implementation convenience alone is not grounds to alter the ontology.

No proposal, agent instruction, sprint simplification or implementation shortcut may:
- Replace Context containers with host process groups/cgroups alone.
- Remove namespace/filesystem isolation without an approved ADR and explicit product decision.
- Do not reduce standard Dev Container configuration to a dotenv variable bag or replace its semantics with an ORRERY schema.
- Expose host filesystem/session sockets/devices by default.
- Silently run Context applications on the host when container preparation fails.

Reviewers MUST reject contradictory wording in README, architecture docs, milestone/sprint plans, code comments, tests or generated agent specifications.
