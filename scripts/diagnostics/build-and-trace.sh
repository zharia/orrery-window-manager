#!/usr/bin/env bash
# Build and execute ORRERY with the native host toolchain and host graphics stack.
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
TRACE_DIR="${1:?usage: build-and-trace.sh TRACE_DIRECTORY}"

# ORRERY is a native host compositor. Do not allow a foreign runtime (including
# language-manager or bundled application libraries) to override host libc,
# GBM, EGL, DRM, or input libraries.
if [[ -n "${LD_LIBRARY_PATH:-}" ]]; then
  echo "Clearing inherited LD_LIBRARY_PATH for native ORRERY build/runtime."
fi
unset LD_LIBRARY_PATH

command -v cargo >/dev/null 2>&1 || {
  echo "ORRERY ERROR: native Cargo/Rust toolchain is required (install via rustup)." >&2
  exit 127
}
command -v pkg-config >/dev/null 2>&1 || {
  echo "ORRERY ERROR: pkg-config is required to discover host compositor libraries." >&2
  exit 127
}
pkg-config --exists libseat || {
  echo "ORRERY ERROR: host libseat.pc was not found. Install the CachyOS libseat development package." >&2
  echo "PKG_CONFIG_PATH=${PKG_CONFIG_PATH:-<unset>}" >&2
  exit 1
}

echo "Build environment: native host Rust toolchain"
cargo build --manifest-path rust/Cargo.toml -p orrery-compositor

LDD_OUTPUT="$(ldd rust/target/debug/orrery-compositor 2>&1)" || {
  printf '%s\\n' "$LDD_OUTPUT" >&2
  echo "ORRERY ERROR: host ldd could not inspect the compositor executable." >&2
  exit 1
}
printf '%s\\n' "$LDD_OUTPUT" | grep -E 'lib(gbm|EGL|GL|drm|input|seat|udev|wayland|xkbcommon)' || true
if printf '%s\\n' "$LDD_OUTPUT" | grep -q 'not found'; then
  printf '%s\\n' "$LDD_OUTPUT" >&2
  echo "ORRERY ERROR: missing compositor shared library in the host runtime." >&2
  echo "Install the corresponding CachyOS runtime package. Software rendering is not a fallback." >&2
  exit 127
fi

exec bash scripts/diagnostics/run-profiled.sh "$TRACE_DIR" \\
  rust/target/debug/orrery-compositor --compositor-smoke
