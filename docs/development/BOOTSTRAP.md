# Development bootstrap

## Toolchain

The root flake.nix provides the Linux development shell and native compositor build dependencies.

- Node.js 22.x from the locked Nixpkgs input; repository baseline is 22.16.0 (.node-version)
- pnpm 9.15.9, selected by the root package.json through Corepack
- Rust 1.86.0, selected by rust/rust-toolchain.toml through rustup
- Linux development host for compositor work; nested backend work is scheduled in S001-02

## Initial checkout

1. Read AGENTS.md and the active milestone/sprint.
2. Enter the development shell with nix develop.
3. Prepare the project-pinned package manager once, if Corepack has not already done so: corepack prepare pnpm@9.15.9 --activate.
4. Verify node --version, pnpm --version and rustc --version. The project baselines are Node.js 22.16.0, pnpm 9.15.9 and Rust 1.86.0.
5. Run pnpm install, then pnpm build, pnpm typecheck and pnpm test.
6. Run cargo fmt --manifest-path rust/Cargo.toml --all -- --check, cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings and cargo test --manifest-path rust/Cargo.toml --workspace.
7. Record exact command output, host details and backend limitations in sprint evidence.

## Flake maintenance

When changing the Nixpkgs input or initially establishing this shell, generate the dependency lock with nix flake lock and commit flake.lock. Normal development uses the committed lock; do not routinely run nix flake update, because that deliberately advances the pinned dependency graph.

The Nix shell pins its package set through flake.lock. Node.js and Rust project-level versions remain governed by .node-version and rust/rust-toolchain.toml; verify those exact versions rather than assuming the Nixpkgs package version satisfies them. Corepack selects the exact pnpm version declared in package.json.

## Lockfile integrity

The committed pnpm lockfile is provisional and lacks verified registry integrity metadata. Before S001-01 is declared complete, run pnpm 9.15.9 in a clean checkout, commit its generated lockfile with integrity metadata, and retain pnpm install --frozen-lockfile in CI.
