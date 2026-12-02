# Testing and Verification Strategy

Compilation alone never completes a milestone. Test observable contracts and invariants at the lowest owning layer, then exercise boundaries with integration and end-to-end tests.

## Rust compositor
Unit tests for pure policy/state; protocol encoding/decoding; nested/headless Wayland integration; manual DRM/KMS, GPU, multi-output and input matrix; runtime-disconnect and malformed-IPC tests.

## TypeScript domain
Unit tests for identity, ontology, relationships, contexts, transformations, metrics and navigation; property-based invariants; package API/IPC contract tests; worker cancellation and stale-result tests.

## Persistence
Repository contract suite independent of vendor; transaction/revision tests; crash/restart and journal replay; queue ordering/coalescing/backpressure/retry; migration/rollback.

## UI
Component/interaction tests; accessibility; visual regression; rendering/performance at increasing entity counts; browser/WebGPU host matrix.

## System
End-to-end UI/runtime/compositor/storage journeys; restart/reconnect; multi-monitor and Wayland/XWayland; session restoration; degraded mode.

## Mathematical/model invariants
Identity stable across representations; coordinate round trips within tolerance; restriction preserves valid information; compatible sections glue and incompatible ones conflict; composition respects contracts; lossy projection leaves source unchanged; conformal maps preserve local angles within tolerance; quasiconformal distortion bounded; geodesics satisfy declared metric; navigation does not move persistent entities; coalescing preserves intended state and never drops domain events; revisions monotonic and durable revision never exceeds committed revision.

Do not assert formal sheaf, fibre-bundle or metric properties until structures are defined.

## Workloads
100/500/1,000 windows; 10k/100k relationships; overlapping contexts; multiple projections; high-frequency focus/geometry; slow DB/IPC. Report p50/p95/p99, hardware, dataset, warm/cold state and method.

Initial hypotheses: directional resolution <10 ms; common spatial lookup <5 ms; semantic lookup <10 ms; local IPC round trip <5 ms nominal; strategic view target 60 FPS on declared reference hardware. These are targets, not guarantees.

Use deterministic fixed-seed synthetic fixtures; include malformed ontology, contradictory/uncertain evidence, dense/disconnected graphs and overlapping contexts. Never commit personal data.

CI gates: formatting, lint/static analysis, typecheck, unit, contract, relevant integration, dependency/licence review, secret scanning, reproducible build and docs checks.

Critical defects include corruption, identity collision, privilege failure and ordinary compositor crash. High: lost changes, unrecoverable session, broken core navigation. Medium: incorrect secondary view/recoverable integration issue. Low: cosmetic/non-blocking. Every defect records reproduction, expected/actual, versions, evidence and regression test.
