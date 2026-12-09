#!/usr/bin/env bash
# Safely import the currently attached CRTC scanout through ORRERY's selected-device Smithay EGL/GLES path.
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

STATE_HOME="${XDG_STATE_HOME:-$HOME/.local/state}"
LOG_DIR="$STATE_HOME/orrery/logs"
mkdir -p "$LOG_DIR"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
LOG="$LOG_DIR/scanout-probe-$STAMP.log"
: > "$LOG"
exec > >(tee -a "$LOG") 2>&1

on_exit() {
  local status=$?
  trap - EXIT
  if (( status == 0 )); then
    printf '\nScanout import probe completed successfully. Full output: %s\n' "$LOG"
  else
    printf '\nScanout probe failed (exit %s). Log: %s\n' "$status" "$LOG" >&2
  fi
  bash "$ROOT/scripts/diagnostics/report-scanout-probe.sh" "$LOG" "$status" ||
    printf 'Automatic GitHub reporting failed; the complete log remains at: %s\n' "$LOG" >&2
  exit "$status"
}
trap on_exit EXIT

fail() { printf 'ORRERY ERROR: %s\n' "$*" >&2; exit 1; }

printf 'ORRERY current-scanout import probe\n'
printf 'Log: %s\n' "$LOG"

command -v cargo >/dev/null 2>&1 || fail "Cargo/Rust toolchain is required."
command -v pkg-config >/dev/null 2>&1 || fail "pkg-config is required."
pkg-config --exists libseat || fail "Host libseat development files are missing."

command -v fgconsole >/dev/null 2>&1 || fail "fgconsole is missing (install the kbd utilities)."
ACTIVE_VT="$(fgconsole 2>/dev/null)" || fail "Cannot determine the active VT."
CURRENT_TTY="$(tty 2>/dev/null || true)"
case "$CURRENT_TTY" in
  /dev/tty[0-9]*)
    REQUESTED_VT="${CURRENT_TTY#/dev/tty}"
    [[ "$REQUESTED_VT" == "$ACTIVE_VT" ]] || fail "This shell is on VT$REQUESTED_VT, but VT$ACTIVE_VT is active."
    ;;
  *) fail "Run this script from a logged-in Linux virtual terminal, not a graphical terminal." ;;
esac

if pgrep -x orrery-compositor >/dev/null 2>&1; then
  fail "ORRERY is already running. Stop it with Super+Shift+Q before probing the outgoing VT scanout."
fi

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
[[ -n "${ORRERY_DRM_DEVICE:-}" && -c "$ORRERY_DRM_DEVICE" ]] || fail "No DRM primary node found under /dev/dri."

unset LD_LIBRARY_PATH
export ORRERY_DRM_DEVICE
export RUST_BACKTRACE="${RUST_BACKTRACE:-full}"

printf 'Device: %s\nActive VT: %s\n' "$ORRERY_DRM_DEVICE" "$ACTIVE_VT"
printf 'Building the native probe...\n'
cargo build --manifest-path rust/Cargo.toml -p orrery-compositor

printf '\nImporting the current scanout through Smithay EGL/GLES. This probe must not modeset or replace it.\n'
rust/target/debug/orrery-compositor --probe-scanout-import

printf '\nScanout probe completed. Full output: %s\n' "$LOG"
