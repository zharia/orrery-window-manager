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

[[ -r "$LOG_FILE" ]] || { echo "Session report skipped: log unavailable."; exit 0; }
command -v gh >/dev/null 2>&1 || { echo "Session report not uploaded: gh is not installed."; exit 0; }
gh auth status >/dev/null 2>&1 || { echo "Session report not uploaded: gh is not authenticated."; exit 0; }

STAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
COMMIT="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
BODY_FILE="$(mktemp)"
trap 'rm -f "$BODY_FILE"' EXIT

{
  echo "## ORRERY hardware session report"
  echo
  printf -- '- **UTC:** %s\n- **Exit status:** %s\n- **Commit:** `%s`\n' "$STAMP" "$EXIT_STATUS" "$COMMIT"
  echo "- **Local log:** retained at `$LOG_FILE`"
  echo
  echo "### Relevant compositor events (filtered; latest 180 lines)"
  echo
  echo '~~~text'
  grep -Ei 'XWayland|override.redirect|popup|surface.associated|scene.mapping|scene.entry|render.tree|render.element|mapped surface|wl_surface|xdg_popup|xdg_surface|buffer commit|import.*(surface|buffer)|surface.*import|frame.*(error|fail)|DRM.*(error|fail)|ERROR|WARN|panicked|Slow compositor frame' "$LOG_FILE" 2>/dev/null | tail -n 180 | cut -c1-500 || true
  echo '~~~'
} > "$BODY_FILE"

if URL="$(gh issue comment "$ISSUE" --repo "$REPO" --body-file "$BODY_FILE" 2>&1)"; then
  echo "Runtime evidence delivered to $REPO#$ISSUE."
else
  echo "Runtime evidence upload failed: $URL" >&2
fi
