# Architecture Review Checklist: Context and Container Invariants

**Audience:** maintainers, development agents, reviewers and contributors  
**Status:** Normative governance checklist

Use this checklist whenever a change touches Context configuration, application launch, process supervision, host integration, container lifecycle, filesystem access or security policy.

## Non-negotiable product invariants

- [ ] A Context owns a containerised execution environment.
- [ ] Applications launched into a Context execute inside that Context's container.
- [ ] Different Contexts have distinct container execution domains by default.
- [ ] A supervisor, systemd unit/scope or cgroup alone is not a container boundary.
- [ ] Required isolation failure is fail-closed; there is no direct-host-process fallback.
- [ ] The selected Environment profile is only a reusable reference to standard Dev Container configuration, not a parallel schema.
- [ ] Standard `devcontainer.json` fields retain their native semantics.
- [ ] ORRERY Context metadata/policy is additive, namespaced and versioned; it does not redefine standard fields.
- [ ] Container recreation preserves Context identity and explicitly persistent data.
- [ ] Host filesystem, session sockets, D-Bus and devices are not exposed unrestricted by default.
- [ ] ApplicationInstance requires evidence of process membership inside the selected Context container.
- [ ] Workspace presentation and navigation do not control Context/container lifecycle.

## Required questions for a proposed change

1. Does it preserve Context-owned container execution?
2. Does it change the isolation boundary, namespaces, filesystem, user mapping, network, capabilities, seccomp, LSM or resource policy?
3. Does it expose additional host authority? Is access direct or mediated?
4. What happens if the runtime, portal, proxy, device or policy backend is unavailable?
5. Can any failure silently run an application on the host or widen permissions?
6. Which data is disposable and which data must survive rebuild/recreation?
7. Does it preserve `devcontainer.json` as the definitive base specification, standard field semantics, and additive namespaced ORRERY extensions?
8. What tests prove the actual native boundary rather than only testing configuration intent?

## Mandatory change control

Any proposal to remove, weaken, bypass or make optional the Context container boundary MUST:
- Be explicitly identified as a product/architecture change, not an implementation detail.
- Include a threat model and concrete user-impact analysis.
- Add or amend an ADR and obtain explicit architectural approval.
- Update Context Execution Model, Dev Container Architecture, Context Integration Model, System Specification, README, milestones, sprint plans and tests.
- Include migration and compatibility consequences.
- Include negative tests demonstrating that unsupported configurations fail rather than silently degrade.

A development agent MUST NOT reinterpret a simpler host supervisor/cgroup implementation as equivalent to container execution. Reviewers MUST reject documentation or code that does so without the approved change process.

## Evidence standard

A setting named `isolated`, a namespace flag in configuration, a cgroup assignment or a successful container-runtime API call is not proof that the boundary is enforced. Evidence must inspect actual process namespace membership, mount/root filesystem view, user mapping, cgroup/resource policy and host-service exposure on supported hosts. Tests must include two simultaneously running Contexts and adversarial cross-Context access attempts appropriate to the declared threat model.

Container isolation is not VM isolation. Claims must remain bounded by the tested runtime, kernel, host configuration and exposed device/service interfaces.
