#!/usr/bin/env bash
# Collect a reproducible, non-destructive DRM/libseat acquisition report.
# Run from the repository root as the logged-in user; privileged inspection uses
# sudo for narrowly scoped, read-only DRM debugfs access (never prompts).
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

DEVICE="${ORRERY_DRM_DEVICE:-}"
if [ -z "$DEVICE" ]; then
  echo "Set ORRERY_DRM_DEVICE to the intended DRM primary node (for example /dev/dri/card1)." >&2
  exit 2
fi
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
DEFAULT_REPORT_ROOT="$ROOT/reports/diagnostics/drm-acquisition"
OUT="${1:-$DEFAULT_REPORT_ROOT/$STAMP}"
case "$OUT" in
  /*) ;;
  *) OUT="$ROOT/$OUT" ;;
esac
mkdir -p "$OUT"

# Use .txt rather than .log: the repository intentionally ignores *.log files.
exec > >(tee "$OUT/collection.txt") 2>&1

section() { printf '\n\n===== %s =====\n' "$*"; }
capture() {
  local name="$1"; shift
  section "$name"
  printf 'COMMAND:'
  printf ' %q' "$@"
  printf '\n'
  "$@" 2>&1 | tee "$OUT/$name.txt"
  local status=${PIPESTATUS[0]}
  printf 'EXIT_STATUS=%s\n' "$status" | tee -a "$OUT/$name.txt"
  return 0
}

cat > "$OUT/REPORT.md" <<EOF
# ORRERY DRM acquisition diagnostic report

- Collected (UTC): $STAMP
- Repository revision: $(git rev-parse HEAD 2>/dev/null || echo unknown)
- Selected DRM node: $DEVICE
- Operator: $(id -un 2>/dev/null || echo unknown)

## Result summary

| Check | Result |
|---|---|
| Device/session inventory | See \`inventory.txt\` |
| \`--probe-drm\` | See \`probe-drm.txt\` |
| \`--probe-gbm-export\` | See \`probe-gbm-export.txt\` |

## Interpretation

Do not infer success from an earlier stage. The compositor emits explicit acquisition-stage markers. Record the last marker and the exact error line. A successful \`--probe-drm\` does not imply GBM allocation/export succeeded.

## Attachments

All raw command output is retained in this directory. This report is stored under \`reports/diagnostics/drm-acquisition/\` by default. Commit the complete run directory so reports can be compared without transcription.
EOF

section "Collection metadata"
printf 'Output directory: %s\n' "$OUT"
printf 'Repository: %s\n' "$ROOT"
printf 'Device selector: %s\n' "$DEVICE"
printf 'Do not run as root: '
if [ "$(id -u)" -eq 0 ]; then echo "WARNING: currently root"; else echo "yes, unprivileged UID $(id -u)"; fi

{
  echo "UTC: $STAMP"
  echo "UID: $(id -u)"
  echo "GID: $(id -g)"
  echo "User: $(id -un)"
  echo "Groups: $(id -Gn)"
  echo "Kernel: $(uname -a)"
  echo "Git revision: $(git rev-parse HEAD 2>/dev/null || echo unknown)"
  echo "ORRERY_DRM_DEVICE: $DEVICE"
  for key in XDG_SESSION_ID XDG_SESSION_TYPE XDG_SEAT XDG_VTNR XDG_RUNTIME_DIR WAYLAND_DISPLAY DISPLAY LIBSEAT_BACKEND LIBSEAT_LOGLEVEL; do
    value="${!key-}"
    printf '%s=%s\n' "$key" "${value:-<unset>}"
  done
} > "$OUT/inventory.txt"
cat "$OUT/inventory.txt"

capture "device-stat" stat -c 'owner=%U group=%G mode=%a major=%t minor=%T path=%n' "$DEVICE"
if command -v getfacl >/dev/null 2>&1; then
  capture "device-acl" getfacl -p "$DEVICE"
else
  echo "getfacl unavailable" | tee "$OUT/device-acl.txt"
fi
if command -v readlink >/dev/null 2>&1; then
  capture "device-realpath" readlink -f "$DEVICE"
fi
if command -v udevadm >/dev/null 2>&1; then
  capture "udev-device" udevadm info --query=property --name="$DEVICE"
fi
if command -v loginctl >/dev/null 2>&1; then
  capture "login-sessions" loginctl list-sessions
  while read -r sid uid user seat tty rest; do
    if [ "${uid:-}" = "$(id -u)" ]; then
      capture "session-$sid" loginctl session-status "$sid"
    fi
  done < <(loginctl list-sessions --no-legend 2>/dev/null)
else
  echo "loginctl unavailable" | tee "$OUT/login-sessions.txt"
fi
if command -v fgconsole >/dev/null 2>&1; then
  capture "foreground-vt" fgconsole
fi
if command -v fuser >/dev/null 2>&1; then
  capture "device-users" fuser -v "$DEVICE"
fi

# The DRM debugfs client table can expose per-client PID and master state.
# First try as the current user; if permissions deny access, use sudo for
# this single read-only file. Non-interactive sudo never prompts and performs
# no device, permission, mount, or session changes.
collect_drm_client_state() {
  local minor_hex minor debug_dir clients privileged_status
  minor_hex="$(stat -c '%T' "$DEVICE" 2>/dev/null || true)"
  if [[ "$minor_hex" =~ ^[0-9a-fA-F]+$ ]]; then
    minor=$((16#$minor_hex))
    debug_dir="/sys/kernel/debug/dri/$minor"
    clients="$debug_dir/clients"
    {
      echo "Device: $DEVICE"
      echo "DRM minor: $minor"
      echo "Debugfs directory: $debug_dir"
      if [ -r "$clients" ] && cat "$clients"; then
        echo "CLIENT_TABLE=available"
        echo "CLIENT_TABLE_ACCESS=unprivileged"
      elif command -v sudo >/dev/null 2>&1; then
        echo "Unprivileged client-table read failed; attempting sudo (read-only; password prompt may appear)."
        if sudo cat "$clients"; then
          echo "CLIENT_TABLE=available"
          echo "CLIENT_TABLE_ACCESS=sudo-n-read-only"
        else
          privileged_status=$?
          echo "CLIENT_TABLE=unavailable"
          echo "CLIENT_TABLE_ACCESS=denied"
          echo "SUDO_READ_EXIT_STATUS=$privileged_status"
          echo "sudo could not read $clients; sudo read failed; see the error above."
          echo "Debugfs mount:"
          findmnt -T /sys/kernel/debug 2>&1 || true
          echo "Directory listing (sudo, read-only):"
          sudo ls -la "$debug_dir" 2>&1 || true
        fi
      else
        echo "CLIENT_TABLE=unavailable"
        echo "CLIENT_TABLE_ACCESS=sudo-not-installed"
        echo "Debugfs mount:"
        findmnt -T /sys/kernel/debug 2>&1 || true
        echo "Directory listing:"
        ls -la "$debug_dir" 2>&1 || true
      fi
    } > "$OUT/drm-client-state.txt" 2>&1
  else
    echo "Could not determine DRM minor from $DEVICE" > "$OUT/drm-client-state.txt"
  fi
}
collect_drm_client_state
if command -v drm_info >/dev/null 2>&1; then
  capture "drm-info" drm_info "$DEVICE"
else
  echo "drm_info unavailable (optional)" | tee "$OUT/drm-info.txt"
fi

run_probe() {
  local mode="$1"
  local log="$OUT/$mode.txt"
  section "ORRERY $mode"
  echo "COMMAND: LIBSEAT_LOGLEVEL=debug RUST_BACKTRACE=1 ORRERY_DRM_DEVICE=$DEVICE cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --$mode"
  LIBSEAT_LOGLEVEL=debug RUST_BACKTRACE=1 ORRERY_DRM_DEVICE="$DEVICE" \
    cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- "--$mode" 2>&1 | tee "$log"
  local status=${PIPESTATUS[0]}
  echo "EXIT_STATUS=$status" | tee -a "$log"
  echo "$mode exit status: $status"
}

run_probe probe-drm
run_probe probe-gbm-export
run_probe probe-kms-test-only

{
  printf 'probe\texit_status\tlast_stage\tfinal_error\n'
  for mode in probe-drm probe-gbm-export probe-kms-test-only; do
    log="$OUT/$mode.txt"
    status="$(sed -n 's/^EXIT_STATUS=//p' "$log" | tail -n 1)"
    stage="$(grep 'DRM acquisition stage:' "$log" | tail -n 1 | sed 's/^[[:space:]]*//')"
    error="$(grep 'ORRERY DRM backend failed:' "$log" | tail -n 1)"
    printf '%s\t%s\t%s\t%s\n' "$mode" "${status:-unknown}" "${stage:-not reached}" "${error:-none}"
  done
} > "$OUT/summary.tsv"

{
  echo
  echo "## Probe summary"
  echo
  echo "| Probe | Exit status | Last acquisition stage | Final error |"
  echo "|---|---:|---|---|"
  while IFS="$(printf '\t')" read -r mode status stage error; do
    [ "$mode" = "probe" ] && continue
    printf '| `%s` | %s | %s | %s |\n' "$mode" "${status:-unknown}" "${stage:-not reached}" "${error:-none}"
  done < "$OUT/summary.tsv"
  echo
  echo "Machine-readable summary: \`summary.tsv\`."
  echo "DRM client/master evidence: \`drm-client-state.txt\` (when debugfs is readable)."
} >> "$OUT/REPORT.md"

section "Completion"
echo "Report directory: $OUT"
echo "Repository-relative path: ${OUT#"$ROOT"/}"
echo "Summary: $OUT/summary.tsv"
echo "Share the complete directory; it contains no deliberate credential collection."
