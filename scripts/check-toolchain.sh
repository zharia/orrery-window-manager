#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:-all}"

fail() {
  printf 'toolchain check failed: %s\n' "$1" >&2
  exit 1
}

check_node() {
  local expected_node actual_node expected_pnpm actual_pnpm
  expected_node="$(tr -d '[:space:]' < "$ROOT/.node-version")"
  actual_node="$(node --version | sed 's/^v//')"
  [[ "$actual_node" == "$expected_node" ]] || fail "Node.js $actual_node; expected $expected_node from .node-version"

  expected_pnpm="$(node -e 'const p=require(process.argv[1]); const [name, version] = p.packageManager.split("@"); if (name !== "pnpm") process.exit(2); process.stdout.write(version)' "$ROOT/package.json")"
  actual_pnpm="$(pnpm --version)"
  [[ "$actual_pnpm" == "$expected_pnpm" ]] || fail "pnpm $actual_pnpm; expected $expected_pnpm from package.json"

  printf 'Node.js %s: OK\npnpm %s: OK\n' "$actual_node" "$actual_pnpm"
}

check_rust() {
  local expected_rust actual_rust components
  expected_rust="$(sed -nE 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "$ROOT/rust/rust-toolchain.toml")"
  [[ -n "$expected_rust" ]] || fail "could not read Rust channel from rust/rust-toolchain.toml"
  actual_rust="$(rustc --version | awk '{print $2}')"
  [[ "$actual_rust" == "$expected_rust" ]] || fail "Rust $actual_rust; expected $expected_rust from rust/rust-toolchain.toml"

  components="$(rustup component list --installed)"
  grep -q '^rustfmt-' <<< "$components" || fail "rustfmt component is not installed"
  grep -q '^clippy-' <<< "$components" || fail "clippy component is not installed"

  printf 'Rust %s: OK\nrustfmt: OK\nclippy: OK\n' "$actual_rust"
}

case "$MODE" in
  node) check_node ;;
  rust) check_rust ;;
  all) check_node; check_rust ;;
  *) fail "usage: $0 [node|rust|all]" ;;
esac
