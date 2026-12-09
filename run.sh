#!/usr/bin/env bash
# Build and start ORRERY, retaining every launch attempt and offering one-step
# GitHub issue submission when the launch fails.
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

STATE_HOME="${XDG_STATE_HOME:-$HOME/.local/state}"
LOG_DIR="$STATE_HOME/orrery/logs"
mkdir -p "$LOG_DIR"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
LOG="$LOG_DIR/launch-$STAMP.log"
TRACE_DIR="$LOG_DIR/trace-$STAMP"
mkdir -p "$TRACE_DIR"
SCREENSHOT_PATH="${ORRERY_SCREENSHOT_PATH:-$TRACE_DIR/output.bmp}"
export ORRERY_SCREENSHOT_PATH="$SCREENSHOT_PATH"
: > "$LOG"
exec > >(tee -a "$LOG") 2>&1

run_gh() {
  if command -v gh >/dev/null 2>&1; then
    gh "$@"
    return
  fi
  command -v nix-shell >/dev/null 2>&1 || {
    printf 'GitHub CLI (gh) and Nix are unavailable.\n' >&2
    return 127
  }
  local quoted=''
  printf -v quoted '%q ' "$@"
  nix-shell -p gh --run "gh $quoted"
}

convert_screenshot_to_png() {
  local source="$1" destination="$2"
  if command -v magick >/dev/null 2>&1; then
    magick "$source" -strip -define png:compression-level=9 "$destination"
  elif command -v convert >/dev/null 2>&1; then
    convert "$source" -strip -define png:compression-level=9 "$destination"
  elif command -v nix-shell >/dev/null 2>&1; then
    local quoted_source quoted_destination
    printf -v quoted_source '%q' "$source"
    printf -v quoted_destination '%q' "$destination"
    nix-shell -p imagemagick --run "magick $quoted_source -strip -define png:compression-level=9 $quoted_destination"
  else
    printf 'ImageMagick is unavailable; cannot encode screenshot as PNG.\n' >&2
    return 127
  fi
}

upload_screenshot_to_github() {
  local png="$1" stamp="$2" payload="$3" response="$4"
  local repository_path="reports/screenshots/${stamp}.png"
  # Keep the base64 payload in a file rather than the process argument list.
  python3 - "$png" "$payload" "$stamp" <<'PY'
import base64
import json
import sys
from pathlib import Path

image_path, payload_path, stamp = sys.argv[1:]
document = {
    "message": f"Add ORRERY runtime screenshot {stamp}",
    "content": base64.b64encode(Path(image_path).read_bytes()).decode("ascii"),
}
Path(payload_path).write_text(json.dumps(document))
PY
  if ! run_gh api --method PUT "repos/zharia/orrery-window-manager/contents/$repository_path" \
    --input "$payload" > "$response"; then
    printf 'GitHub Contents API rejected screenshot upload.\n' >&2
    return 1
  fi
  python3 - "$response" "$repository_path" <<'PY'
import json
import sys
from pathlib import Path

response_path, repository_path = sys.argv[1:]
response = json.loads(Path(response_path).read_text())
commit = response.get("commit", {}).get("sha")
if not commit:
    raise SystemExit("GitHub accepted no screenshot commit SHA")
print(f"https://raw.githubusercontent.com/zharia/orrery-window-manager/{commit}/{repository_path}")
PY
}

submit_diagnostics() {
  local status="$1"
  local outcome="session"
  if (( status != 0 )); then outcome="launch failure"; fi

  printf '\nORRERY %s (exit %s).\n' "$outcome" "$status"
  printf 'Full local log: %s\n' "$LOG"

  # Transfer diagnostics automatically; no manual copy or confirmation prompt.
  if ! run_gh auth status >/dev/null 2>&1; then
    printf 'Automatic GitHub log transfer unavailable (gh authentication failed).\n'
    printf 'Log retained locally: %s\n' "$LOG"
    return
  fi

  local commit json_report report
  commit="$(git rev-parse HEAD 2>/dev/null || printf unknown)"
  json_report="$LOG_DIR/diagnostics-$STAMP.json"

  # Preserve a machine-readable summary beside the full local log. Parse only
  # bounded aggregate/phase lines; never include raw input events or key data.
  if command -v python3 >/dev/null 2>&1; then
    if python3 "$ROOT/scripts/diagnostics/build-report.py" \
      "$LOG" "$json_report" "$commit" "$status" "$STAMP"; then
      printf 'Machine-readable diagnostic report: %s\n' "$json_report"
    else
      printf 'JSON report generation failed; retaining the original diagnostic log.\n'
      json_report=''
    fi
  else
    printf 'Python 3 unavailable; machine-readable JSON report was not generated.\n'
    json_report=''
  fi

  local screenshot_url=''
  local screenshot_error="$TRACE_DIR/screenshot-$STAMP-upload-error.txt"
  if [[ -s "$SCREENSHOT_PATH" ]] && python3 "$ROOT/scripts/diagnostics/verify-screenshot.py" "$SCREENSHOT_PATH"; then
    local screenshot_png="$TRACE_DIR/screenshot-$STAMP.png"
    local screenshot_payload="$TRACE_DIR/screenshot-$STAMP-upload.json"
    local screenshot_response="$TRACE_DIR/screenshot-$STAMP-response.json"
    if convert_screenshot_to_png "$SCREENSHOT_PATH" "$screenshot_png" 2>"$screenshot_error" &&
      upload_screenshot_to_github "$screenshot_png" "$STAMP" "$screenshot_payload" "$screenshot_response" > "$TRACE_DIR/screenshot-$STAMP-url.txt" 2>>"$screenshot_error"; then
      screenshot_url="$(cat "$TRACE_DIR/screenshot-$STAMP-url.txt")"
      printf 'Screenshot uploaded to GitHub: %s\n' "$screenshot_url"
    else
      printf 'Screenshot upload failed; details: %s\n' "$screenshot_error"
      cat "$screenshot_error"
      printf 'Screenshot retained locally: %s\n' "$SCREENSHOT_PATH"
    fi
  else
    printf 'No valid compositor screenshot was available for GitHub upload.\n'
  fi

  report="$(mktemp)"
  {
    printf '## ORRERY %s\n\n' "$outcome"
    printf -- '- Commit: %s\n' "$commit"
    printf -- '- Exit status: %s\n' "$status"
    printf -- '- Log file: %s\n' "$LOG"
    if [[ -n "$screenshot_url" ]]; then
      printf -- '- Compositor framebuffer screenshot: uploaded to GitHub\n\n'
      printf '![ORRERY compositor framebuffer](%s)\n\n' "$screenshot_url"
    elif [[ -s "$SCREENSHOT_PATH" ]]; then
      printf -- '- Compositor framebuffer screenshot: captured locally but GitHub upload FAILED (%s)\n' "$SCREENSHOT_PATH"
      if [[ -s "$screenshot_error" ]]; then
        printf -- '- Screenshot upload error: '
        tr '\n' ' ' < "$screenshot_error"
        printf '\n'
      fi
    else
      printf -- '- Compositor framebuffer screenshot: NOT CAPTURED (no successful client frame or readback failure)\n'
    fi
    if [[ -n "$json_report" ]]; then
      printf -- '- JSON report: %s\n\n' "$json_report"
      printf '## Machine-readable diagnostic report\n\n\`\`\`json\n'
      cat "$json_report"
      printf '\`\`\`\n\n'
    else
      printf '\n'
    fi
    if [[ -s "$TRACE_DIR/strace-summary.txt" ]]; then
      printf '## Slow syscall summary (top 30)\n\n```text\n'
      sed -n '1,35p' "$TRACE_DIR/strace-summary.txt"
      printf '```\n\n'
    fi
    if [[ -s "$TRACE_DIR/perf-report.txt" ]]; then
      printf '## CPU profile summary (first 100 lines)\n\n```text\n'
      sed -n '1,100p' "$TRACE_DIR/perf-report.txt"
      printf '```\n\n'
    fi
    printf '## Recent launch and runtime log\n\n```text\n'
    tail -c 18000 "$LOG"
    printf '\n```\n'
  } > "$report"

  if run_gh issue create --repo zharia/orrery-window-manager --title "ORRERY ${outcome} (${STAMP})" --body-file "$report"; then
    printf 'Diagnostic log transferred to the ORRERY GitHub issue tracker.\n'
  else
    printf 'Automatic GitHub transfer failed. Original log retained: %s\n' "$LOG"
  fi
  rm -f "$report"
}
on_exit() {
  local status=$?
  trap - EXIT
  submit_diagnostics "$status"
  exit "$status"
}
trap on_exit EXIT

fail() { printf '\nORRERY ERROR: %s\n' "$*" >&2; exit 1; }

printf 'ORRERY Working Core\n'
printf 'Launch log: %s\n' "$LOG"

command -v cargo >/dev/null 2>&1 || command -v nix >/dev/null 2>&1 ||
  fail "Rust/Cargo or Nix is required."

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

if [[ -f flake.nix ]]; then
  WORKTREE_FLAKE_HASH="$(sha256sum flake.nix | cut -d' ' -f1)"
  TRACKED_FLAKE_HASH="$(git show HEAD:flake.nix 2>/dev/null | sha256sum | cut -d' ' -f1 || true)"
  printf 'Nix flake SHA256 (working tree): %s\n' "$WORKTREE_FLAKE_HASH"
  printf 'Nix flake SHA256 (HEAD): %s\n' "${TRACKED_FLAKE_HASH:-<unavailable>}"
  if ! git diff --quiet -- flake.nix || ! git diff --cached --quiet -- flake.nix; then
    printf 'WARNING: flake.nix has local modifications; Nix will evaluate that modified file, not the committed version.\n'
    git status --short -- flake.nix
  fi
fi

printf 'Repository: %s\nDisplay: %s\nTerminal: VT%s\n' "$ROOT" "$ORRERY_DRM_DEVICE" "$ACTIVE_VT"
# Capture only graphics-selection overrides that can force a client onto
# Mesa's software rasteriser. Kitty inherits this environment from ORRERY.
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
printf 'Starting compositor. Press Ctrl+C to stop.\n\n'

export ORRERY_DRM_DEVICE
export RUST_BACKTRACE="${RUST_BACKTRACE:-full}"

if command -v nix >/dev/null 2>&1 && [[ -f flake.nix ]]; then
  nix develop --command bash scripts/diagnostics/build-and-trace.sh "$TRACE_DIR"
else
  bash scripts/diagnostics/build-and-trace.sh "$TRACE_DIR"
fi
