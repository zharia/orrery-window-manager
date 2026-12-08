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
: > "$LOG"
exec > >(tee -a "$LOG") 2>&1

run_gh() {
  if command -v gh >/dev/null 2>&1; then
    gh "$@"
    return
  fi
  if command -v nix-shell >/dev/null 2>&1; then
    local quoted=''
    printf -v quoted '%q ' "$@"
    nix-shell -p gh --run "gh $quoted"
    return
  fi
  return 127
}

submit_failure() {
  local status="$1"
  printf '\nORRERY launch failed (exit %s).\n' "$status"
  printf 'Full log: %s\n' "$LOG"

  if [[ ! -r /dev/tty || ! -w /dev/tty ]]; then
    printf 'No interactive terminal; log retained locally.\n'
    return
  fi

  if ! command -v gh >/dev/null 2>&1; then
    printf 'GitHub CLI (gh) is not installed; log retained locally.\n'
    printf 'Install GitHub CLI and run: gh issue create --repo zharia/orrery-window-manager --title "ORRERY launch failure" --body-file "%s"\n' "$LOG"
    return
  fi

  if ! gh auth status >/dev/null 2>&1; then
    printf 'GitHub CLI is not authenticated; log retained locally.\n'
    printf 'Authenticate with GitHub CLI, then submit the log using the command above.\n'
    return
  fi

  printf '\nSubmit this launch log to the ORRERY GitHub issue tracker?\n'
  printf 'The log may contain local file paths and device information.\n'
  printf '[y/N] ' > /dev/tty
  local answer=''
  IFS= read -r answer < /dev/tty || true
  if [[ "$answer" =~ ^[Yy]$ ]]; then
    local report
    report="$(mktemp)"
    {
      printf '## Launch failure\n\n'
      printf -- '- Commit: %s\n' "$(git rev-parse HEAD 2>/dev/null || printf unknown)"
      printf -- '- Exit status: %s\n' "$status"
      printf -- '- Log file: %s\n\n' "$LOG"
      printf '## Complete launch log\n\n```text\n'
      tail -c 50000 "$LOG"
      printf '\n```\n'
    } > "$report"
    if run_gh issue create --repo zharia/orrery-window-manager --title "ORRERY launch failure ($STAMP)" --body-file "$report"; then
      printf 'Failure report submitted to GitHub.\n'
    else
      printf 'GitHub submission failed. The original log remains at: %s\n' "$LOG"
    fi
    rm -f "$report"
  else
    printf 'Not submitted. Log retained at: %s\n' "$LOG"
  fi
}

on_exit() {
  local status=$?
  trap - EXIT
  if (( status != 0 )); then
    submit_failure "$status"
  else
    printf '\nORRERY exited successfully. Launch log: %s\n' "$LOG"
  fi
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

printf 'Repository: %s\nDisplay: %s\nTerminal: VT%s\n' "$ROOT" "$ORRERY_DRM_DEVICE" "$ACTIVE_VT"
printf 'Starting compositor. Press Ctrl+C to stop.\n\n'

export ORRERY_DRM_DEVICE
export RUST_BACKTRACE="${RUST_BACKTRACE:-full}"

if command -v nix >/dev/null 2>&1 && [[ -f flake.nix ]]; then
  nix develop --command cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --compositor-smoke
else
  cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --compositor-smoke
fi
