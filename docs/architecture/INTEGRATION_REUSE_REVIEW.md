# Integration and Reuse Review

**Status:** Normative architecture review checklist  
**Applies to:** New desktop facilities, UI components, protocols, services, application integrations and replacement implementations.

## Purpose

ORRERY's differentiating purpose is to integrate existing Linux/Wayland software with persistent Contexts and spatial Workspaces. This review prevents conventional desktop functionality from being rebuilt merely because ORRERY has its own compositor or Strategic Interface.

Use this review before approving a new launcher, panel, dock, notification service, status utility, settings interface, application catalogue, terminal facility, desktop protocol, component framework or similar feature.

## Required review

### 1. State the user requirement

- [ ] Describe the concrete user journey and required behaviour.
- [ ] Identify what is unique to ORRERY (Context awareness, Workspace semantics, spatial navigation, policy, etc.).
- [ ] Separate the differentiated requirement from conventional supporting functionality.

### 2. Search the existing ecosystem

- [ ] Identify mature applications/services that could be adopted as independent clients.
- [ ] Identify relevant Wayland protocols, Linux desktop APIs and stable application interfaces.
- [ ] Identify existing libraries/frameworks if process-level adoption is unsuitable.
- [ ] Check licence, maintenance, packaging, target distribution and accessibility.
- [ ] Check required protocol versions and implementation support in the selected Smithay compositor.
- [ ] Verify actual client compatibility; do not infer it from toolkit name, protocol family or wlroots ancestry.

### 3. Compare integration paths

Record the preferred path and why:

1. Adopt an existing application/service unchanged.
2. Configure or extend it through supported interfaces.
3. Integrate an existing library/framework behind a narrow adapter.
4. Compose multiple existing components.
5. Implement a new ORRERY-specific component only if the preceding options fail a stated requirement.

- [ ] Explain why the higher-priority options are insufficient if a lower-priority option is selected.
- [ ] Avoid new registries, manifests, processes, APIs or protocols unless a concrete lifecycle, security or compatibility need requires them.
- [ ] Do not require React or an ORRERY plugin API for ordinary Wayland clients.

### 4. Define ORRERY's integration responsibility

- [ ] Identify the native compositor policy actually needed: surface role, placement, output/Workspace scope, focus/input, exclusive zone or other protocol behaviour.
- [ ] Prefer established Wayland protocols over bespoke equivalents.
- [ ] Keep domain identity and durable state in their canonical runtime owner.
- [ ] Use Hyrx only where asynchronous coordination or process boundaries justify it; do not add a broker hop to local UI/compositor operations without benefit.
- [ ] Define failure, fallback, reconnection and compatibility behaviour.

### 5. Record the decision

The proposal or sprint must record:

- Requirement and ORRERY-specific differentiator
- Existing applications/services evaluated
- Protocols/APIs/libraries/frameworks evaluated
- Compatibility evidence or unresolved validation
- Selected adoption/integration/implementation path
- Reuse gap and justification, if building new
- Maintenance, security, packaging and test burden
- Relevant ADRs and acceptance evidence

A new implementation of conventional desktop functionality without a documented reuse gap SHOULD NOT pass architecture review.

## Principle

**Build the integration that makes existing software work as ORRERY—not a replacement for existing software merely because ORRERY exists.**
