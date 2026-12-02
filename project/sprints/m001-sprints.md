# M001 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S001-01 Repository and Toolchain Baseline

**Goal:** Make the scaffold reproducible.

### Work
- [ ] Pin Rust/Node/pnpm
- [ ] Nix shell and CI
- [ ] format/lint/typecheck/test
- [ ] clean Linux checkout.

### Acceptance
- [ ] Clean bootstrap and CI
- [ ] Rust fmt/clippy/test
- [ ] TS lint/typecheck/test
- [ ] lockfiles committed.

## S001-02 Smithay Compositor Skeleton

**Goal:** Build the smallest runnable compositor.

### Work
- [ ] Evaluate Smithay APIs/backends
- [ ] crate/entrypoint
- [ ] nested backend
- [ ] logs
- [ ] lifecycle.

### Acceptance
- [ ] Test Wayland client connects/displays
- [ ] clean shutdown
- [ ] backend limits documented.

## S001-03 Native Surface, Input and Fallback

**Goal:** Deliver basic window/input behaviour without Node.

### Work
- [ ] Surface lifecycle
- [ ] keyboard/pointer focus
- [ ] close/cycle
- [ ] outputs
- [ ] native event model
- [ ] runtime-absent test.

### Acceptance
- [ ] Wayland windows display and receive input
- [ ] focus/close work
- [ ] compositor usable without Node.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
