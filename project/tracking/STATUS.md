# Project Status

- Overall: architecture and project-management scaffold; implementation not started.
- Current phase: architecture and bootstrap.
- Current milestone: M001 planned.
- Current sprint: S001-01 planned.

Normative model:
- Workspace: spatial presentation; each native top-level window has one Workspace assignment.
- Context: persistent operational execution/lifecycle domain, implemented by a Context Supervisor and process population; not a security sandbox.
- Environment: reusable configuration profile, resolved to immutable launch snapshots.
- LaunchAttempt: record of invocation request and evidence-backed outcome.
- ApplicationInstance: confirmed invocation with immutable Context association.

General Resources ontology, application capabilities and Host Capability Broker are out of current scope. Dev Container is a reference, not a compatibility promise or implementation dependency.

Update active milestone/sprint changes with date, commit/PR, evidence and blockers. Do not mark done based on intent.

First implementation session validates toolchain and creates the smallest executable compositor/runtime skeleton. The first integrated Context journey must use two Context Supervisors, verified process attribution and independent Workspace switching.
