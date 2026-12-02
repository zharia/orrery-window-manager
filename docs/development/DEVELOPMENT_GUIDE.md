# Development Guide and Best Practices

## Rules

Read README, specification, architecture, scope, relevant ADRs and active sprint before coding. Work within sprint scope. Every change traces to requirement, ontology term, ADR, milestone or defect. Prefer small reviewable changes. Review dependencies for need, alternatives, licence, maintenance and operational cost. Domain logic stays independent of UI/storage. Compositor stays independent of Node/database. Never claim completion without tests/evidence. Update tracking with status changes. Contradictory evidence requires an ADR, not silent architectural drift.

Feature proposals must pass [Project Scope](../architecture/PROJECT_SCOPE.md)'s admission test. Do not add a dependency or core subsystem merely because it is convenient.

## Monorepo and dependency direction

Apps compose packages; packages never import apps. Domain packages do not import UI, database SDKs or compositor internals. Persistence implements domain ports. UI imports client/presentation contracts only. Rust and TypeScript have separate toolchains and pipelines. Cross-language contracts are versioned and tested on both sides.

## TypeScript

Strict TypeScript, ESM, explicit package exports. Enable strict, noUncheckedIndexedAccess and exactOptionalPropertyTypes where compatible. Validate untrusted boundaries with Zod or approved equivalent. Use branded opaque IDs. Distinguish absent, optional, null and unknown. Avoid any and unsafe casts. Prefer immutable/versioned cross-thread messages. Define cancellation, timeout and error semantics. Keep Node APIs in infrastructure adapters.

## Rust

Stable Rust and workspace dependency policy. Use types for protocol/lifecycle states. Avoid unsafe; every unsafe block requires safety comment and review. Never block frame/input path on IPC, DB or domain computation. Separate protocol, compositor state and policy adapters. Run fmt, clippy, unit/integration tests. Define graceful degradation.

## Frame and asynchronous work

Follow [Frame Lifecycle](../architecture/FRAME_LIFECYCLE.md). Rendering consumes prepared state; do not perform blocking IPC, database/network calls, ontology validation, unbounded traversal or expensive transformation in render/input-critical callbacks. Expensive work uses bounded workers, immutable revisioned inputs, cancellation and stale-result rejection. Coalesce redundant invalidations without dropping domain events or required acknowledgements.

## Configuration

Follow [Configuration Architecture](../architecture/CONFIGURATION_ARCHITECTURE.md). Keep configuration, session state and ephemeral UI state distinct. Validate complete candidate snapshots before activation. Preserve the last known-good configuration on parse, schema or migration failure. Add migration, precedence, rollback and secret-redaction tests with schema changes.

## UI and visual language

Use semantic design tokens rather than arbitrary per-component colour values. Separate semantic encoding (entity/relationship/epistemic/operational meaning) from theme decoration. A theme may alter presentation but must not erase critical distinctions. Provide reduced-motion behaviour that preserves destination, focus and context cues. Visual components consume typed view models; they do not invent domain semantics.

## Contracts and errors

Version IPC envelopes. Commands request actions; events report facts. Include correlation ID, sequence and schema version. Define retry/idempotency. Sending is not success; await acknowledgement. Contract changes require compatibility tests and migration notes. Use typed errors/stable codes. Never log secrets or document contents by default. Measure IPC latency, queue age/depth, stale results, transformation duration, persistence lag and frame timing.

## Naming and code organisation

Use ontology vocabulary. Distinguish information space, display space, coordinate frame and viewport. Name frames world, region, output-logical, output-physical, viewport and surface. Keep modules cohesive; avoid generic utils dumping grounds. Public APIs require docs/examples.

## Git and dependencies

Pin toolchains and critical dependencies; commit lockfiles. Prefer maintained, licensed Linux-compatible libraries. Record major choices in ADRs. Use short-lived branches and descriptive commits. One logical concern per commit. PRs include purpose, scope, design, tests, risks, UI evidence and tracking updates. Never commit build output, secrets, local state or user data. Ontology, IPC, persistence, security and boundary changes require specialist review.

## Definition of Ready

Outcome clear; scope/non-scope explicit; dependencies identified; testable acceptance criteria; ontology/ADR impact identified; test plan defined; risks and rollback understood.

## Definition of Done

Acceptance passes; unit/integration/contract tests pass; formatting/lint/type checks pass; docs/ontology updated; critical defects resolved or accepted; review complete; tracking/evidence updated; clean-checkout build reproducible.

## Development-agent protocol

Start: read project docs, active milestone/sprint, tracking and recent commits; inspect repo; identify criteria; report conflicts before implementation.

During: keep decision log, avoid unrelated files, add tests with code, never mark done without evidence.

End report: delivered work/commits; criteria passed/failed; exact commands; defects; ontology/ADR/docs changes; remaining work and next action.
