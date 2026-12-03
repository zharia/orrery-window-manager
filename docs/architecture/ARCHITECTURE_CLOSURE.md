# Architecture Closure and Open Decisions

**Status:** Normative decision register

## Settled decisions
- Context is a persistent shared Linux execution domain.
- Applications launched into one Context share its execution domain.
- Each ApplicationInstance belongs to exactly one Context for its lifetime.
- Active Context changes the default target for future launches only.
- Workspace is spatial presentation/navigation and does not alter execution policy.
- Environment is reusable configuration: variables and optional shared configuration directories, not an execution domain.
- Environment changes resolve to snapshots; running processes are not silently reconfigured.
- Application-specific launch contracts are not generalised by ORRERY.
- General Resources ontology, application capabilities and Host Capability Broker are dropped.
- Dev Container is a reference, not a compatibility promise or implementation dependency.
- Window placement belongs to the presentation/Workspace layer.

## Accepted baseline recommendations
- Context definitions persist across reboot; running processes do not. Application-set restoration is a separate feature.
- Shared configuration directories are read-only by default.
- Environment inheritance is deferred.
- Start with one Environment reference per Context; add composition only when justified.
- Lifecycle hooks and reusable provisioning packages are deferred.
- Secrets are separate from ordinary Environment configuration and must be redacted.
- Required Context isolation fails closed when unavailable.

## Environment composition
If multiple Environment profiles are later required, composition must define stable ordering, variable precedence, directory collision semantics, snapshot provenance and atomic failure. The initial implementation should use one Environment per Context unless the first end-to-end journey proves otherwise. No implicit inheritance or precedence.

## Namespace topology
The conceptual Context model is settled; exact Linux namespace topology remains an implementation/security decision. Specify and test which namespaces are Context-scoped, which host interfaces are shared or mediated, process descendant/activation behaviour, filesystem boundaries, resource limits and unsupported-host behaviour. Do not claim isolation based on cgroups alone or chroot.

## Workspace presentation cardinality
A Workspace may present instances from multiple Contexts, and a Context may be represented in multiple Workspaces. A native surface has one current compositor placement. Whether a window is visible in multiple Workspaces simultaneously or switched between Workspace views remains an implementation/UX decision; do not duplicate process identity or imply multiple independent native positions.

## Launch attribution
Define a narrow truthful contract for request, hand-off, confirmed process association where available, failure and unknown/unverified outcomes. Single-instance forwarding and D-Bus activation remain application/Context-specific. Do not build a universal app-launch compatibility layer.

## First end-to-end journey
1. Create or select a persistent Context.
2. Associate an Environment.
3. Activate the Context as the default launch target.
4. Launch an application.
5. Display the launch outcome and Context association to the extent verifiable.
6. Use the application in a Workspace.
7. Switch Workspaces without changing Context or execution policy.
8. Select a second Context and launch another application.
9. Verify the first application remains in its original Context.

Test with at least two Contexts. Do not introduce generic resources, capability registries or provisioning hooks to make this journey work.

## Status vocabulary
- **Settled:** conceptual decision accepted.
- **Baseline recommendation:** proceed as stated.
- **Open:** requires evidence or product judgement.
- **Deferred:** intentionally excluded from current scope.

Do not silently change a settled ontology to suit implementation convenience.
