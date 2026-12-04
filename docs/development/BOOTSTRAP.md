# Development bootstrap

## Toolchain
- Node.js 22.16.0 (see `.node-version`)
- pnpm 9.15.9 (root `package.json`)
- Rust 1.85.0 (see `rust/rust-toolchain.toml`)
- Linux development host for compositor work; nested backend is planned in S001-02

## Initial checkout
1. Read `AGENTS.md` and the active milestone/sprint.
2. Install the pinned Node.js and Rust toolchains.
3. Enable Corepack and activate pnpm 9.15.9.
4. Run `pnpm install`, then `pnpm build`, `pnpm typecheck` and `pnpm test`.
5. Run `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`, `cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings` and `cargo test --manifest-path rust/Cargo.toml --workspace`.
6. Record exact command output and backend limitations in sprint evidence.

The committed pnpm lockfile is provisional and lacks verified registry integrity metadata. Before S001-01 is declared complete, run pnpm 9.15.9 in a clean checkout, commit its generated lockfile with integrity metadata, and change CI to `pnpm install --frozen-lockfile`.
