#!/usr/bin/env bash
# Build with Nix tools if available, but execute the compositor from the host
# environment. Never inject host libc paths into a Nix-shell process.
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

if command -v nix >/dev/null 2>&1 && [[ -f flake.nix ]]; then
  echo "Build environment: Nix development shell (toolchain only)"
  nix develop --command cargo build --manifest-path rust/Cargo.toml -p orrery-compositor
else
  echo "Build environment: host Rust toolchain"
  cargo build --manifest-path rust/Cargo.toml -p orrery-compositor
fi

# Important: this script is invoked by the host run.sh, not from inside
# 'nix develop'. The compositor and all diagnostic tools therefore use the
# host CachyOS loader, libc, GBM/EGL/DRM and NVIDIA driver as intended.
if [[ -z "${LD_LIBRARY_PATH:-}" ]]; then
  echo "Host LD_LIBRARY_PATH: unset (standard host loader paths)"
else
  echo "Host LD_LIBRARY_PATH inherited: $LD_LIBRARY_PATH"
  echo "Do not add Nix or mismatched libc directories to this variable."
fi

LDD_OUTPUT="$(ldd rust/target/debug/orrery-compositor 2>&1)" || {
  printf '%s\n' "$LDD_OUTPUT" >&2
  echo "ORRERY ERROR: host ldd could not inspect the compositor executable." >&2
  exit 1
}
printf '%s\n' "$LDD_OUTPUT" | grep -E 'lib(gbm|EGL|GL|drm|input|seat|udev|wayland|xkbcommon)' || true
if printf '%s\n' "$LDD_OUTPUT" | grep -q 'not found'; then
  printf '%s\n' "$LDD_OUTPUT" >&2
  echo "ORRERY ERROR: missing compositor shared library in the host runtime." >&2
  echo "Install the corresponding CachyOS runtime package. Software rendering is not a fallback." >&2
  exit 127
fi

exec bash scripts/diagnostics/run-profiled.sh "$TRACE_DIR" \
  rust/target/debug/orrery-compositor --compositor-smoke
