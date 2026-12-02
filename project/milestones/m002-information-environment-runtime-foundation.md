# M002 — Information Environment Runtime Foundation

- Status: Planned
- Objective: Node/TypeScript runtime, package conventions, typed contracts and lifecycle.
- Dependencies: M001 protocol assumptions; contract work may proceed in parallel.

## Scope
Node LTS/pnpm; strict TS; runtime composition root; schemas; typed IDs; command/event envelopes; health/shutdown.

## Sprint breakdown
S002-01 runtime shell/contracts; S002-02 IPC/reconciliation.

## Acceptance criteria
- [ ] Clean build
- [ ] deterministic lifecycle
- [ ] validated versioned contracts
- [ ] domain packages independent of app entrypoints and DB SDK.
