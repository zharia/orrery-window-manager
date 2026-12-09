#!/usr/bin/env bash
# Post a bounded scanout-probe report to the tracked implementation issue.
set -Eeuo pipefail

if (( $# != 2 )); then
  echo "usage: report-scanout-probe.sh LOG_FILE EXIT_STATUS" >&2
  exit 2
fi

LOG_FILE="$1"
EXIT_STATUS="$2"
REPO="${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}"
ISSUE="${ORRERY_SCANOUT_ISSUE:-82}"

[[ -r "$LOG_FILE" ]] || { echo "Scanout report not uploaded: log is unreadable: $LOG_FILE" >&2; exit 1; }
command -v gh >/dev/null 2>&1 || { echo "Scanout report not uploaded: GitHub CLI (gh) is not installed." >&2; exit 1; }
gh auth status >/dev/null 2>&1 || { echo "Scanout report not uploaded: gh is not authenticated." >&2; exit 1; }

STAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
COMMIT="$(git -C "$(dirname -- "$0")/../.." rev-parse --short HEAD 2>/dev/null || echo unknown)"
BODY_FILE="$(mktemp)"
trap 'rm -f "$BODY_FILE"' EXIT

if [[ "$EXIT_STATUS" == "0" ]]; then
  RESULT="completed successfully"
else
  RESULT="failed (exit status $EXIT_STATUS)"
fi

{
  echo "## Automated scanout probe report"
  echo
  echo "- **Result:** $RESULT"
  echo "- **Timestamp (UTC):** $STAMP"
  printf -- '- **Commit:** `%s`\n' "$COMMIT"
  printf -- '- **Host log:** `%s` (retained locally)\n' "$LOG_FILE"
  echo
  echo "### Probe output (last 24 KiB)"
  echo
  echo '~~~text'
  tail -c 24000 "$LOG_FILE" 2>/dev/null || true
  echo
  echo '~~~'
} > "$BODY_FILE"

gh issue comment "$ISSUE" --repo "$REPO" --body-file "$BODY_FILE"
echo "Scanout report uploaded to $REPO#$ISSUE."
