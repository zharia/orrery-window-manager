# Development bootstrap

## Toolchain

The root flake.nix provides the Linux development shell and native compositor build dependencies.

- Node.js: exact version from .node-version (currently 22.16.0)
- pnpm: exact version from the root package.json packageManager field (currently 9.15.9)
- Rust: exact version from rust/rust-toolchain.toml (currently 1.86.0), with rustfmt and clippy
- Linux development host for compositor work; nested backend work is scheduled in S001-02

The repository-level version files are authoritative. Do not infer exact versions from broad package names such as nodejs_22.

## Initial checkout

1. Read AGENTS.md and the active milestone/sprint.
2. Enter the development shell with nix develop.
3. Verify the selected toolchains with bash scripts/check-toolchain.sh all.
4. Prepare the project-pinned package manager if Corepack has not already prepared it: corepack prepare pnpm@9.15.9 --activate.
5. Run pnpm install --frozen-lockfile, then pnpm build, pnpm typecheck and pnpm test.
6. Run cargo fmt --manifest-path rust/Cargo.toml --all -- --check, cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings and cargo test --manifest-path rust/Cargo.toml --workspace.
7. Record exact command output, host details and backend limitations in sprint evidence.

## Nix flake reproducibility

The repository currently has no committed flake.lock. Therefore the nixos-25.11 Nixpkgs input is branch-pinned, not revision-pinned, and the development shell is not yet fully reproducible. This is an outstanding S001-01 exit item.

On a Nix-capable checkout, run nix flake lock, inspect the generated lock, then commit flake.lock. Do not run nix flake update as routine maintenance: that deliberately advances the pinned dependency graph. CI currently verifies the Node.js, pnpm and Rust toolchains but does not evaluate the Nix flake; add Nix evaluation after the lock is committed.

## Lockfile integrity

The committed pnpm lockfile contains SHA-512 integrity hashes for its external package resolutions, and CI uses pnpm install --frozen-lockfile. Do not regenerate it unless dependency metadata changes or a clean-checkout install demonstrates a defect.
