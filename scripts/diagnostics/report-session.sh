#!/usr/bin/env bash
# Upload a bounded, filtered runtime report to the active popup investigation.
# No screenshots, syscall traces, profiling artefacts or full session logs.
set -uo pipefail

if (( $# != 2 )); then
  echo "usage: report-session.sh LOG_FILE EXIT_STATUS" >&2
  exit 2
fi

LOG_FILE="$1"
EXIT_STATUS="$2"
REPO="${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}"
ISSUE="${ORRERY_GITHUB_ISSUE:-90}"

# Repair owner-read permission here as well as in run.sh. This script is also
# invoked directly by developers, so it must not rely on the caller's cleanup.
if [[ -e "$LOG_FILE" ]]; then
  chmod u+r "$LOG_FILE" 2>/dev/null || {
    echo "Session report skipped: cannot grant read permission to $LOG_FILE (owner=$(stat -c '%U:%G' -- "$LOG_FILE" 2>/dev/null || echo unknown), mode=$(stat -c '%a' -- "$LOG_FILE" 2>/dev/null || echo unknown))." >&2
    exit 0
  }
fi
[[ -r "$LOG_FILE" ]] || { echo "Session report skipped: log is missing or unreadable: $LOG_FILE" >&2; exit 0; }
# Open once and read through the descriptor; report a precise error rather than
# letting grep emit an opaque permission failure from inside a pipeline.
if ! exec {LOG_FD}<"$LOG_FILE"; then
  echo "Session report skipped: unable to open launch log for reading: $LOG_FILE" >&2
  exit 0
fi
command -v gh >/dev/null 2>&1 || { echo "Session report not uploaded: gh is not installed."; exit 0; }
gh auth status >/dev/null 2>&1 || { echo "Session report not uploaded: gh is not authenticated."; exit 0; }

STAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
COMMIT="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
BODY="$(
  {
    echo "## ORRERY hardware session report"
    echo
    printf -- '- **UTC:** %s\n- **Exit status:** %s\n- **Commit:** `%s`\n' "$STAMP" "$EXIT_STATUS" "$COMMIT"
    echo "- **Local log:** retained at `$LOG_FILE`"
    echo
    echo "### Relevant compositor events (filtered; latest 180 lines)"
    echo
    echo '~~~text'
    grep -Ei 'XWayland|override.redirect|popup|surface.associated|scene.mapping|scene.entry|render.tree|render.element|mapped surface|wl_surface|xdg_popup|xdg_surface|buffer commit|import.*(surface|buffer)|surface.*import|frame.*(error|fail)|DRM.*(error|fail)|ERROR|WARN|panicked|Slow compositor frame' <&"$LOG_FD" 2>/dev/null | tail -n 180 | cut -c1-500 || true
    echo '~~~'
  }
)"

# Pass the bounded report directly to gh. Avoid creating a temporary body file:
# report transport must not depend on /tmp permissions, TMPDIR or sticky-bit
# behaviour on the host.
if URL="$(gh issue comment "$ISSUE" --repo "$REPO" --body "$BODY" 2>&1)"; then
  echo "Runtime evidence delivered to $REPO#$ISSUE."
else
  echo "Runtime evidence upload failed: $URL" >&2
fi
