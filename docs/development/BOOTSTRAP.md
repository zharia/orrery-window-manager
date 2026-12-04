# Development bootstrap

## Toolchain
- Node.js 22.12+ (root package engine)
- pnpm 9.15.9
- Stable Rust toolchain and Cargo
- Linux development host for compositor work; nested backend may be used during S001-02

## Initial checkout
1. Read `AGENTS.md` and the active milestone/sprint.
2. Enable Corepack and activate the pinned pnpm version.
3. Run `pnpm install` to generate/refresh the workspace lockfile.
4. Run `pnpm build` and `pnpm typecheck`.
5. Run `cargo fmt --check` and `cargo check --manifest-path rust/Cargo.toml`.
6. Record host/backend limitations and exact command output in the sprint evidence.

The scaffold intentionally does not claim these checks have been executed. The first implementation sprint must commit the generated pnpm lockfile and CI/toolchain pins.
