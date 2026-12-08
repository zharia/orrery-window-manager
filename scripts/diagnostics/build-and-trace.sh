#!/usr/bin/env bash
# Build outside profiling, then profile only the compositor runtime and its clients.
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
TRACE_DIR="${1:?usage: build-and-trace.sh TRACE_DIRECTORY}"

cargo build --manifest-path rust/Cargo.toml -p orrery-compositor
exec bash scripts/diagnostics/run-profiled.sh "$TRACE_DIR" \
  rust/target/debug/orrery-compositor --compositor-smoke
