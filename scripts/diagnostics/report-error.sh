#!/usr/bin/env bash
# Upload a concise runtime failure report as a GitHub issue.
# Screenshots, syscall traces and profiling artefacts are deliberately excluded.
set -uo pipefail

if (( $# != 2 )); then
  echo "usage: report-error.sh LOG_FILE EXIT_STATUS" >&2
  exit 2
fi

LOG_FILE="$1"
EXIT_STATUS="$2"
REPO="${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}"

if [[ ! -r "$LOG_FILE" ]]; then
  echo "GitHub error report skipped: launch log is not readable: $LOG_FILE" >&2
  exit 0
fi
if ! command -v gh >/dev/null 2>&1; then
  echo "GitHub error report not uploaded: GitHub CLI (gh) is not installed." >&2
  exit 0
fi
if ! gh auth status >/dev/null 2>&1; then
  echo "GitHub error report not uploaded: gh is not authenticated." >&2
  exit 0
fi

STAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
COMMIT="$(git -C "$(dirname -- "$0")/../.." rev-parse --short HEAD 2>/dev/null || echo unknown)"
BODY_FILE="$(mktemp)"
trap 'rm -f "$BODY_FILE"' EXIT

{
  echo "## ORRERY runtime failure"
  echo
  echo "- **Timestamp (UTC):** $STAMP"
  echo "- **Exit status:** $EXIT_STATUS"
  printf -- '- **Commit:** `%s`\n' "$COMMIT"
  printf -- '- **Host log:** `%s` (local copy retained)\n' "$LOG_FILE"
  echo
  echo "### Recent log output"
  echo
  echo '~~~text'
  # Bound the issue payload and avoid attaching screenshots or trace files.
  tail -c 24000 "$LOG_FILE" 2>/dev/null || true
  echo
  echo '~~~'
} > "$BODY_FILE"

TITLE="ORRERY runtime error (exit $EXIT_STATUS) — $STAMP"
if URL="$(gh issue create --repo "$REPO" --title "$TITLE" --body-file "$BODY_FILE" 2>&1)"; then
  echo "GitHub error report created: $URL"
else
  echo "GitHub error report upload failed: $URL" >&2
  exit 0
fi
