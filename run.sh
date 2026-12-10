#!/usr/bin/env bash
# Build and start the native ORRERY compositor. Runtime diagnostics are opt-in.
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

fail() { printf '\\nORRERY ERROR: %s\\n' "$*" >&2; exit 1; }

# Do not reuse the persistent state directory for launch logs. Earlier
# elevated launches can leave ~/.local/state/orrery owned by root, and mkdir -p
# does not repair ownership or grant write access. Create a fresh private
# per-session directory under the user's runtime directory; fall back to /tmp
# only when the runtime directory is unavailable.
umask 077
LOG_BASE="${XDG_RUNTIME_DIR:-/tmp}"
if [[ ! -d "$LOG_BASE" || ! -w "$LOG_BASE" || ! -x "$LOG_BASE" ]]; then
  LOG_BASE="/tmp"
fi
LOG_DIR="$(mktemp -d "$LOG_BASE/orrery-logs-$(id -u).XXXXXXXX")" ||
  fail "Cannot create a private ORRERY session directory under: $LOG_BASE"
LOG="$LOG_DIR/launch.log"
: > "$LOG" || fail "Cannot create the ORRERY launch log: $LOG"
exec > >(tee -a "$LOG") 2>&1

fail() { printf '\nORRERY ERROR: %s\n' "$*" >&2; exit 1; }

printf 'ORRERY Working Core\n'
printf 'Launch log: %s\n' "$LOG"

command -v cargo >/dev/null 2>&1 ||
  fail "Cargo is required. Install the native Rust toolchain (rustup/cargo)."

command -v fgconsole >/dev/null 2>&1 ||
  fail "fgconsole is missing. Install the Linux kbd utilities package."

ACTIVE_VT="$(fgconsole 2>/dev/null)" ||
  fail "Cannot determine the active virtual terminal."
CURRENT_TTY="$(tty 2>/dev/null || true)"
case "$CURRENT_TTY" in
  /dev/tty[0-9]*)
    REQUESTED_VT="${CURRENT_TTY#/dev/tty}"
    [[ "$REQUESTED_VT" == "$ACTIVE_VT" ]] ||
      fail "This shell is on VT$REQUESTED_VT, but VT$ACTIVE_VT is active. Switch to the active VT."
    ;;
  *)
    fail "Run ORRERY from a Linux virtual terminal, not a terminal inside COSMIC or another desktop. Press Ctrl+Alt+F4, log in, then run bash run.sh."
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
  fail "No usable DRM device found under /dev/dri. Check that the GPU driver is loaded."

printf 'Repository: %s\nDisplay: %s\nTerminal: VT%s\n' "$ROOT" "$ORRERY_DRM_DEVICE" "$ACTIVE_VT"
printf 'Graphics environment inherited by compositor and clients:\n'
printf 'Filtered host NVIDIA EGL runtime directory: %s\n' "${ORRERY_NVIDIA_EGL_RUNTIME_DIR:-<not configured>}"
for variable in LIBGL_ALWAYS_SOFTWARE MESA_LOADER_DRIVER_OVERRIDE DRI_PRIME \
  __GLX_VENDOR_LIBRARY_NAME __EGL_VENDOR_LIBRARY_FILENAMES GBM_BACKEND EGL_PLATFORM; do
  if [[ -v "$variable" ]]; then
    printf '  %s=%s\n' "$variable" "${!variable}"
  else
    printf '  %s=<unset>\n' "$variable"
  fi
done
printf 'Native build/runtime: host Cargo + host graphics libraries\n'
printf 'Runtime tracing: disabled (use the dedicated diagnostic scripts when explicitly needed)\n'
if [[ -n "${ORRERY_SCREENSHOT_PATH:-}" ]]; then
  printf 'Explicit screenshot capture path: %s\n' "$ORRERY_SCREENSHOT_PATH"
  export ORRERY_SCREENSHOT_PATH
else
  unset ORRERY_SCREENSHOT_PATH
  printf 'Automatic screenshot capture/upload: disabled\n'
fi
printf 'Starting compositor. Press Ctrl+C to stop.\n\n'

export ORRERY_DRM_DEVICE
export RUST_BACKTRACE="${RUST_BACKTRACE:-full}"
if bash scripts/diagnostics/build-and-trace.sh; then
  status=0
else
  status=$?
fi
printf '\nORRERY exited with status %s. Local launch log: %s\n' "$status" "$LOG"
# The log inode was created by this user and remains private. Do not attempt
# to repair ownership or permissions on pre-existing files.
printf 'Transporting filtered runtime evidence to GitHub issue #90.\n'
bash "$ROOT/scripts/diagnostics/report-session.sh" "$LOG" "$status" || true
if (( status != 0 )); then
  echo "Runtime failure detected; uploading an error-only GitHub report."
  bash "$ROOT/scripts/diagnostics/report-error.sh" "$LOG" "$status" || true
fi
exit "$status"
