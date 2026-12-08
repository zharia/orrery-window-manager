#!/usr/bin/env bash
# Build and start the ORRERY interactive Wayland compositor.
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

fail() { printf '\nORRERY: %s\n' "$*" >&2; exit 1; }

command -v cargo >/dev/null 2>&1 || command -v nix >/dev/null 2>&1 || \
  fail "Install Rust/Cargo or Nix before running ORRERY."

command -v fgconsole >/dev/null 2>&1 || \
  fail "fgconsole is missing. Install the Linux kbd utilities package."

ACTIVE_VT="$(fgconsole 2>/dev/null)" || fail "Cannot determine the active virtual terminal."
CURRENT_TTY="$(tty 2>/dev/null || true)"
case "$CURRENT_TTY" in
  /dev/tty[0-9]*)
    REQUESTED_VT="${CURRENT_TTY#/dev/tty}"
    [ "$REQUESTED_VT" = "$ACTIVE_VT" ] || \
      fail "You are on VT$REQUESTED_VT, but VT$ACTIVE_VT is active. Switch to the active VT and run ./run.sh again."
    ;;
  *)
    fail "This must be run from a Linux virtual terminal, not COSMIC or another desktop terminal. Press Ctrl+Alt+F4, log in, and run ./run.sh from the repository."
    ;;
esac

if [ -z "${ORRERY_DRM_DEVICE:-}" ]; then
  for candidate in /dev/dri/by-path/*-card; do
    if [ -c "$candidate" ]; then ORRERY_DRM_DEVICE="$candidate"; break; fi
  done
fi
if [ -z "${ORRERY_DRM_DEVICE:-}" ]; then
  for candidate in /dev/dri/card*; do
    if [ -c "$candidate" ]; then ORRERY_DRM_DEVICE="$candidate"; break; fi
  done
fi
[ -n "${ORRERY_DRM_DEVICE:-}" ] && [ -c "$ORRERY_DRM_DEVICE" ] || \
  fail "No usable DRM device found under /dev/dri. Check that your GPU driver is loaded."

printf '\nORRERY Working Core\n'
printf '  Repository: %s\n  Display:    %s\n  Terminal:   VT%s\n\n' "$ROOT" "$ORRERY_DRM_DEVICE" "$ACTIVE_VT"
printf 'Starting compositor. The display will be taken over by ORRERY.\n'
printf 'Press Ctrl+C to stop ORRERY and return to this terminal.\n\n'

export ORRERY_DRM_DEVICE
export RUST_BACKTRACE="${RUST_BACKTRACE:-1}"

if command -v nix >/dev/null 2>&1 && [ -f flake.nix ]; then
  exec nix develop --command cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --compositor-smoke
else
  exec cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --compositor-smoke
fi
