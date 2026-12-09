#!/usr/bin/env bash
# Build outside profiling, then profile only the compositor runtime and its clients.
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
TRACE_DIR="${1:?usage: build-and-trace.sh TRACE_DIRECTORY}"

if ! pkg-config --exists libseat; then
  echo "ORRERY ERROR: host libseat.pc was not found." >&2
  echo "Install CachyOS's libseat development package; Nix supplies tools, not host compositor libraries." >&2
  echo "PKG_CONFIG_PATH=${PKG_CONFIG_PATH:-<unset>}" >&2
  exit 1
fi

cargo build --manifest-path rust/Cargo.toml -p orrery-compositor
exec bash scripts/diagnostics/run-profiled.sh "$TRACE_DIR" \
  rust/target/debug/orrery-compositor --compositor-smoke
