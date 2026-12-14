#!/usr/bin/env bash
# Build and start the native ORRERY compositor. Failures trigger a graphics diagnostic snapshot.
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

# X11 menu-cycle capture for issue #90 is enabled by default so a session
# needs no extra terminal commands. Set ORRERY_X11_MENU_CAPTURE=0 to disable.
# The capture script waits for Xwayland, opens the xscope bridge, and a
# background launcher starts Chromium through that bridge; a bounded cycle
# summary is posted to the issue when the compositor exits.
CAPTURE_ENABLED=1
if [[ "${ORRERY_X11_MENU_CAPTURE:-1}" == "0" ]]; then
  CAPTURE_ENABLED=0
fi
if (( CAPTURE_ENABLED )); then
  for capture_cmd in socat xscope python3; do
    if ! command -v "$capture_cmd" >/dev/null 2>&1; then
      printf 'X11 menu-cycle capture disabled: %s is missing.\n' "$capture_cmd"
      CAPTURE_ENABLED=0
    fi
  done
fi
if (( CAPTURE_ENABLED )); then
  if (exec 3<>"/dev/tcp/127.0.0.1/6012") 2>/dev/null || (exec 3<>"/dev/tcp/127.0.0.1/6013") 2>/dev/null; then
    printf 'X11 menu-cycle capture disabled: ports 6012/6013 already in use.\n'
    CAPTURE_ENABLED=0
  fi
fi
CAPTURE_DIR=""
CAPTURE_PID=""
CHROMIUM_PID=""

stop_capture() {
  if [[ -n "$CAPTURE_DIR" ]]; then
    : > "$CAPTURE_DIR/stop" 2>/dev/null || true
  fi
  if [[ -n "$CHROMIUM_PID" ]]; then
    kill "$CHROMIUM_PID" 2>/dev/null || true
  fi
}
trap 'stop_capture' INT TERM

if (( CAPTURE_ENABLED )); then
  CAPTURE_DIR="$LOG_DIR/x11-menu-capture"
  mkdir -p "$CAPTURE_DIR" || fail "Cannot create the capture directory: $CAPTURE_DIR"
  ORRERY_X11_MENU_CAPTURE=1 ORRERY_CAPTURE_SESSION=1 ORRERY_CAPTURE_DIR="$CAPTURE_DIR" \
    bash "$ROOT/scripts/diagnostics/capture-x11-menu-cycles.sh" &
  CAPTURE_PID=$!
  printf 'X11 menu-cycle capture: enabled (artifacts under %s)\n' "$CAPTURE_DIR"
  if command -v chromium >/dev/null 2>&1; then
    (
      capture_ready=0
      for _ in $(seq 1 180); do
        if (exec 3<>"/dev/tcp/127.0.0.1/6013") 2>/dev/null; then
          capture_ready=1
          break
        fi
        sleep 1
      done
      if (( ! capture_ready )); then
        printf 'Traced Chromium not launched: capture bridge never became ready.\n' >&2
        exit 1
      fi
      sleep 3
      exec env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE DISPLAY=127.0.0.1:13.0 \
        chromium --ozone-platform=x11 --incognito \
          --user-data-dir="$CAPTURE_DIR/profile" --no-first-run \
          --window-size=1300,1007 --window-position=0,0 about:blank
    ) &
    CHROMIUM_PID=$!
    printf 'Traced Chromium: starts through the capture bridge when Xwayland is ready\n'
  else
    printf 'Traced Chromium: chromium binary not found; launch it with DISPLAY=127.0.0.1:13.0 to be traced\n'
  fi
fi

if (( CAPTURE_ENABLED )); then
  printf 'Runtime tracing: X11 menu-cycle capture enabled (issue #90)\n'
else
  printf 'Runtime tracing: disabled (use the dedicated diagnostic scripts when explicitly needed)\n'
fi
if [[ -n "${ORRERY_SCREENSHOT_PATH:-}" ]]; then
  printf 'Explicit screenshot capture path: %s\n' "$ORRERY_SCREENSHOT_PATH"
  export ORRERY_SCREENSHOT_PATH
else
  unset ORRERY_SCREENSHOT_PATH
  printf 'Automatic screenshot capture/upload: disabled\n'
fi
capture_graphics_diagnostics() {
  local destination="$LOG_DIR/graphics-diagnostics.txt"
  {
    printf 'ORRERY GRAPHICS DIAGNOSTICS\n'
    printf 'Timestamp (UTC): %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    printf 'Exit status: %s\n' "${1:-not-started}"
    printf 'Commit: %s\n' "$(git rev-parse HEAD 2>/dev/null || echo unknown)"
    printf 'Kernel: %s\n' "$(uname -a)"
    printf 'User/session: uid=%s gid=%s tty=%s active_vt=%s\n' "$(id -u)" "$(id -g)" "$(tty 2>/dev/null || echo unavailable)" "${ACTIVE_VT:-unknown}"
    printf '\n=== Selected environment ===\n'
    for variable in ORRERY_DRM_DEVICE XDG_SESSION_TYPE XDG_CURRENT_DESKTOP XDG_RUNTIME_DIR WAYLAND_DISPLAY DISPLAY EGL_PLATFORM GBM_BACKEND __EGL_VENDOR_LIBRARY_FILENAMES __GLX_VENDOR_LIBRARY_NAME LIBGL_ALWAYS_SOFTWARE MESA_LOADER_DRIVER_OVERRIDE DRI_PRIME LD_LIBRARY_PATH LD_PRELOAD RUST_LOG RUST_BACKTRACE; do
      if [[ -v "$variable" ]]; then printf '%s=%s\n' "$variable" "${!variable}"; else printf '%s=<unset>\n' "$variable"; fi
    done
    printf '\n=== DRM device nodes ===\n'; ls -la /dev/dri 2>&1 || true
    printf '\n=== DRM device identity ===\n'
    if [[ -n "${ORRERY_DRM_DEVICE:-}" ]]; then
      printf 'Selected path: %s\nResolved path: %s\n' "$ORRERY_DRM_DEVICE" "$(readlink -f "$ORRERY_DRM_DEVICE" 2>/dev/null || echo unresolved)"
      stat "$ORRERY_DRM_DEVICE" 2>&1 || true
      local node; node="$(readlink -f "$ORRERY_DRM_DEVICE" 2>/dev/null || printf '%s' "$ORRERY_DRM_DEVICE")"
      local card="${node##*/}"
      [[ ! -r "/sys/class/drm/$card/device/uevent" ]] || cat "/sys/class/drm/$card/device/uevent"
      for property in vendor device subsystem_vendor subsystem_device revision; do
        [[ ! -r "/sys/class/drm/$card/device/$property" ]] || { printf '%s=' "$property"; cat "/sys/class/drm/$card/device/$property"; }
      done
    fi
    printf '\n=== NVIDIA driver ===\n'
    if [[ -r /proc/driver/nvidia/version ]]; then cat /proc/driver/nvidia/version; else echo 'NVIDIA proc version unavailable'; fi
    if command -v nvidia-smi >/dev/null 2>&1; then nvidia-smi --query-gpu=name,pci.bus_id,driver_version,vbios_version,memory.total --format=csv 2>&1 || nvidia-smi -q 2>&1 || true; else echo 'nvidia-smi unavailable'; fi
    if command -v modinfo >/dev/null 2>&1; then modinfo nvidia 2>&1 | grep -E '^(filename|version|srcversion):' || true; fi
    printf '\n=== PCI display controllers and bound drivers ===\n'
    if command -v lspci >/dev/null 2>&1; then lspci -nnk 2>&1 | grep -A4 -Ei 'VGA compatible|3D controller|Display controller' || true; else echo 'lspci unavailable'; fi
    printf '\n=== EGL / GL shared libraries ===\n'
    if command -v ldconfig >/dev/null 2>&1; then ldconfig -p 2>&1 | grep -Ei 'lib(EGL|GLES|GLX|OpenGL|gbm|drm|nvidia-egl)' || true; fi
    printf '\n=== EGL vendor manifests ===\n'
    for manifest_dir in /usr/share/glvnd/egl_vendor.d /etc/glvnd/egl_vendor.d; do
      [[ ! -d "$manifest_dir" ]] || find "$manifest_dir" -maxdepth 1 -type f -name '*.json' -print -exec cat {} \; 2>&1
    done
    printf '\n=== EGL diagnostic utility ===\n'
    if command -v eglinfo >/dev/null 2>&1; then timeout 12s eglinfo --display surfaceless 2>&1 | head -n 180 || true; else echo 'eglinfo unavailable (optional egl-utils package)'; fi
    printf '\n=== Rust toolchain ===\n'; rustc --version --verbose 2>&1 || true; cargo --version 2>&1 || true
    printf '\n=== Executable graphics dependencies ===\n'
    if [[ -x rust/target/debug/orrery-compositor ]]; then ldd rust/target/debug/orrery-compositor 2>&1 | grep -Ei 'EGL|GLES|GLX|OpenGL|gbm|drm|nvidia|not found' || true; else echo 'Compositor executable was not produced.'; fi
    printf '\n=== Kernel graphics messages (permission permitting) ===\n'
    if command -v journalctl >/dev/null 2>&1; then journalctl -k -b --no-pager -n 120 2>&1 | grep -Ei 'nvidia|nouveau|drm|gpu|firmware|egl|gsp' | tail -n 100 || true
    elif command -v dmesg >/dev/null 2>&1; then dmesg 2>&1 | grep -Ei 'nvidia|nouveau|drm|gpu|firmware|egl|gsp' | tail -n 100 || true; fi
  } > "$destination" 2>&1
  printf '\n=== Graphics diagnostic snapshot: %s ===\n' "$destination"
  cat "$destination"
  printf '\n=== Shader / EGL / GLES / compiler failure context ===\n'
  grep -Ein -C 8 'shader|GLSL|compile|compiler|EGL|GLES|GL_INVALID|link(er|ing)?|fragment|vertex|renderer|panicked|error:' "$LOG" | tail -n 260 || true
  printf '\n=== End graphics diagnostics ===\n'
}

printf 'Starting compositor. Press Ctrl+C to stop.\n\n'

export ORRERY_DRM_DEVICE
export RUST_BACKTRACE="${RUST_BACKTRACE:-full}"
if bash scripts/diagnostics/build-and-trace.sh; then
  status=0
else
  status=$?
fi
printf '\nORRERY exited with status %s. Local launch log: %s\n' "$status" "$LOG"
if (( status != 0 )); then
  echo "Runtime/build failure: collecting graphics, EGL, driver and shader diagnostics."
  capture_graphics_diagnostics "$status"
  printf 'Diagnostic bundle retained at: %s/graphics-diagnostics.txt\n' "$LOG_DIR"
fi
if [[ -n "$CAPTURE_PID" ]]; then
  printf 'Stopping X11 menu-cycle capture and waiting for the bounded cycle summary.\n'
  stop_capture
  wait "$CAPTURE_PID" 2>/dev/null || true
fi
# The log inode was created by this user and remains private. Do not attempt
# to repair ownership or permissions on pre-existing files.
printf 'Transporting filtered runtime evidence to GitHub issue #90.\n'
bash "$ROOT/scripts/diagnostics/report-session.sh" "$LOG" "$status" || true
if (( status != 0 )); then
  echo "Runtime failure detected; uploading an error-only GitHub report."
  bash "$ROOT/scripts/diagnostics/report-error.sh" "$LOG" "$status" || true
fi
exit "$status"
