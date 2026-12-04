# M001 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S001-01 Repository and Toolchain Baseline

**Status:** In progress (started 2026-12-04; implementation PR under review).

**Goal:** Make the scaffold reproducible.

### Work
- [ ] Pin Rust/Node/pnpm
- [ ] Nix shell and CI
- [ ] format/lint/typecheck/test
- [ ] clean Linux checkout
- [ ] establish baseline diagnostics and CI artefact retention.

### Acceptance
- [ ] Clean bootstrap and CI
- [ ] Rust fmt/clippy/test
- [ ] TS lint/typecheck/test
- [ ] lockfiles committed
- [ ] scope, architecture and frame-lifecycle docs included in agent onboarding.

## S001-02 Smithay Compositor Skeleton

**Goal:** Build the smallest runnable compositor.

### Work
- [ ] Evaluate Smithay APIs/backends
- [ ] crate/entrypoint
- [ ] nested backend
- [ ] logs and frame timing instrumentation
- [ ] lifecycle
- [ ] output/coordinate-frame model.

### Acceptance
- [ ] Test Wayland client connects/displays
- [ ] clean shutdown
- [ ] backend limits documented
- [ ] no runtime/database dependency in frame/input path
- [ ] coordinate-frame distinctions documented and unit-tested.

## S001-03 Native Surface, Input and Fallback

**Goal:** Deliver basic window/input behaviour without Node.

### Work
- [ ] Surface lifecycle
- [ ] keyboard/pointer focus
- [ ] close/cycle
- [ ] outputs and hotplug baseline
- [ ] native event model
- [ ] runtime-absent test
- [ ] frame scheduling/rendering lifecycle notes and instrumentation.

### Acceptance
- [ ] Wayland windows display and receive input
- [ ] focus/close work
- [ ] compositor usable without Node
- [ ] output removal/reconfiguration does not crash compositor
- [ ] no blocking IPC/database/domain work in frame/input-critical paths.

## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
