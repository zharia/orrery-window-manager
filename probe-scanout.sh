#!/usr/bin/env bash
# Safely inspect the framebuffer currently attached to the selected DRM device.
# This probe performs no modeset and does not start the interactive compositor.
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

fail() { printf '\nORRERY scanout probe: %s\n' "$*" >&2; exit 1; }

command -v cargo >/dev/null 2>&1 || fail "Cargo is required."
command -v fgconsole >/dev/null 2>&1 || fail "fgconsole is required (install the kbd utilities)."

ACTIVE_VT="$(fgconsole 2>/dev/null)" || fail "Cannot determine the active VT."
CURRENT_TTY="$(tty 2>/dev/null || true)"
case "$CURRENT_TTY" in
  /dev/tty[0-9]*)
    REQUESTED_VT="${CURRENT_TTY#/dev/tty}"
    [[ "$REQUESTED_VT" == "$ACTIVE_VT" ]] ||
      fail "This shell is on VT$REQUESTED_VT, but VT$ACTIVE_VT is active. Run this script from the active VT."
    ;;
  *)
    fail "Run this script from a Linux VT, not from a desktop terminal."
    ;;
esac

if [[ -z "${ORRERY_DRM_DEVICE:-}" ]]; then
  for candidate in /dev/dri/by-path/*-card; do
    if [[ -c "$candidate" ]]; then ORRERY_DRM_DEVICE="$candidate"; break; fi
  done
fi
if [[ -z "${ORRERY_DRM_DEVICE:-}" ]]; then
  for candidate in /dev/dri/card*; do
    if [[ -c "$candidate" ]]; then ORRERY_DRM_DEVICE="$candidate"; break; fi
  done
fi
[[ -n "${ORRERY_DRM_DEVICE:-}" && -c "$ORRERY_DRM_DEVICE" ]] ||
  fail "No DRM primary node found under /dev/dri."

STATE_HOME="${XDG_STATE_HOME:-$HOME/.local/state}"
LOG_DIR="$STATE_HOME/orrery/logs"
mkdir -p "$LOG_DIR"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
LOG="$LOG_DIR/scanout-probe-$STAMP.log"

printf 'ORRERY current-scanout probe\n'
printf 'VT: %s\nDRM device: %s\nLog: %s\n\n' "$ACTIVE_VT" "$ORRERY_DRM_DEVICE" "$LOG"
printf 'This is a read-only KMS query. It does not modeset or start ORRERY.\n\n'

set +e
ORRERY_DRM_DEVICE="$ORRERY_DRM_DEVICE" \
  cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --probe-current-scanout 2>&1 | tee "$LOG"
status=${PIPESTATUS[0]}
set -e

printf '\nProbe exit status: %s\nFull report: %s\n' "$status" "$LOG"
exit "$status"
