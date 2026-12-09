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

# Nix's development shell is intentionally tool-only and does not populate the
# host dynamic-loader search path. ORRERY is a native CachyOS compositor:
# expose the host's standard library directories only to its runtime process
# tree (compositor + clients), keeping Nix libraries as fallback for tools.
HOST_RUNTIME_LIB_DIRS="/usr/lib:/usr/lib64:/lib:/lib64"
export LD_LIBRARY_PATH="${HOST_RUNTIME_LIB_DIRS}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
printf 'ORRERY host runtime LD_LIBRARY_PATH=%s\n' "$LD_LIBRARY_PATH"

# Catch missing host runtime dependencies before perf/strace starts. This gives
# a direct diagnostic (e.g. libgbm.so.1) instead of an empty profile and 127.
LDD_OUTPUT="$(ldd rust/target/debug/orrery-compositor 2>&1)" || {
  printf '%s\n' "$LDD_OUTPUT" >&2
  echo "ORRERY ERROR: ldd could not inspect the compositor executable." >&2
  exit 1
}
printf '%s\n' "$LDD_OUTPUT" | grep -E 'lib(gbm|EGL|GL|drm|input|seat|udev|wayland|xkbcommon)' || true
if printf '%s\n' "$LDD_OUTPUT" | grep -q 'not found'; then
  printf '%s\n' "$LDD_OUTPUT" >&2
  echo "ORRERY ERROR: one or more compositor shared libraries are missing from the host runtime." >&2
  echo "Install the corresponding CachyOS runtime packages; do not substitute software rendering." >&2
  exit 127
fi

exec bash scripts/diagnostics/run-profiled.sh "$TRACE_DIR" \
  rust/target/debug/orrery-compositor --compositor-smoke
