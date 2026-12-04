# Project Status

- Overall: architecture and bootstrap scaffold; executable implementation not yet started.
- Current phase: S001-01 repository/toolchain baseline.
- Current milestone: M001 in progress.
- Current sprint: S001-01 in progress; CI/toolchain baseline under review.

## Normative model

- Workspace: spatial presentation; each native top-level window has one Workspace assignment.
- Context: persistent owner of a containerised execution environment, its lifecycle, isolation policy and explicitly persistent data.
- Environment profile: reusable reference to a standard Dev Container configuration source; may be shared across Contexts without sharing Context identity or lifecycle.
- Contexts record the adopted profile/source revision or snapshot; profile updates require explicit adoption.
- Context base configuration: the selected profile/source's standard `devcontainer.json`, authoritative under the Dev Container specification.
- ORRERY Context: additive superset with namespaced metadata/policy for persistent identity/lifecycle, data policy, isolation and desktop integration.
- LaunchAttempt: record of invocation request and evidence-backed outcome.
- ApplicationInstance: confirmed invocation with immutable Context association, created only after process membership inside the Context container is verified.

## Foundational constraints

- Every Context executes applications inside a container by default.
- Different Contexts have distinct container execution domains.
- Required isolation fails closed; no direct-host-process fallback.
- Upstream Dev Container CLI/ecosystem integration and conformance work are architectural requirements; implementation support is tracked by an explicit matrix.
- Docker Engine is the initial compatibility-oriented runtime candidate; Docker/OCI are not mandatory domain dependencies, and runtime selection remains behind an adapter.
- Host integration is explicit and mediated.
- General Resources ontology, application capabilities and Host Capability Broker are not part of the current model.

Update active milestone/sprint changes with date, commit/PR, evidence and blockers. Do not mark done based on intent.

First implementation session validates toolchain and creates the smallest executable compositor/runtime skeleton. The first integrated Context journey must create two isolated Context containers, verify process attribution and filesystem/process isolation, exercise explicit desktop integration, and prove Workspace switching is independent.
