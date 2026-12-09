# Development bootstrap

## Native toolchain

ORRERY uses the native Linux host toolchain. No Nix shell, Nix flake, or Nix-managed runtime is required.

- Linux host with the compositor's native development libraries (DRM, EGL, GBM, libinput, libseat, udev, Wayland and xkbcommon)
- Rust toolchain from `rust/rust-toolchain.toml`, including rustfmt and clippy
- Node.js: exact version from `.node-version`
- pnpm: exact version from the root `package.json` packageManager field
- `pkg-config`, C/C++ build tools and Git

On CachyOS, install the corresponding native development packages with the system package manager. Keep the compositor linked against the host graphics stack and NVIDIA/ Mesa driver; do not inject foreign `LD_LIBRARY_PATH` entries.

The repository-level version files are authoritative. Do not infer exact versions from broad package names.

## Initial checkout

1. Read `AGENTS.md` and the active milestone/sprint.
2. Install the native Rust toolchain and its `rustfmt`/`clippy` components.
3. Install the pinned Node.js version and activate the pinned pnpm version with Corepack.
4. Verify toolchains with `bash scripts/check-toolchain.sh all`.
5. Run `pnpm install --frozen-lockfile`, then `pnpm build`, `pnpm typecheck` and `pnpm test`.
6. Run `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`, `cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings` and `cargo test --manifest-path rust/Cargo.toml --workspace`.
7. Record exact command output, host details and backend limitations in sprint evidence.

## Lockfile integrity

The committed pnpm lockfile contains SHA-512 integrity hashes for external package resolutions, and CI uses `pnpm install --frozen-lockfile`. Do not regenerate it unless dependency metadata changes or a clean-checkout install demonstrates a defect.
