#!/usr/bin/env bash
# Poll a GitHub task branch and hand new assignments to the local OpenCode CLI.
# Remote content is treated as a prompt, never as a shell script.
set -Eeuo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "Run this script from inside the ORRERY git working tree." >&2
  exit 2
}
cd "$ROOT"

REMOTE_NAME="${ORRERY_OPENCODE_REMOTE:-origin}"
QUEUE_BRANCH="${ORRERY_OPENCODE_QUEUE_BRANCH:-opencode/queue}"
QUEUE_REF="refs/heads/$QUEUE_BRANCH"
INDEX_PATH="opencode/queue/INDEX"
TASKS_PATH="opencode/queue/tasks"
POLL_SECONDS="${ORRERY_OPENCODE_POLL_SECONDS:-15}"
MODE="${1:-watch}"
BRIDGE_ISSUE="${ORRERY_OPENCODE_BRIDGE_ISSUE:-92}"

case "$MODE" in
  watch|once|status) ;;
  *) echo "Usage: bash scripts/opencode/github-bridge.sh [watch|once|status [TASK-ID]]" >&2; exit 2 ;;
esac

for command in git python3; do
  command -v "$command" >/dev/null 2>&1 || {
    echo "Required command not found: $command" >&2
    exit 1
  }
done

[[ "$POLL_SECONDS" =~ ^[0-9]+$ ]] || {
  echo "ORRERY_OPENCODE_POLL_SECONDS must be an integer." >&2
  exit 2
}

STATE_DIR="$(git rev-parse --path-format=absolute --git-path opencode-bridge)"
umask 077
mkdir -p "$STATE_DIR/completed" "$STATE_DIR/failed" "$STATE_DIR/blocked" "$STATE_DIR/logs" "$STATE_DIR/tasks"
if [[ "$MODE" == "status" ]]; then
  if [[ -n "${2:-}" ]]; then
    python3 scripts/opencode/bridge-status.py "$STATE_DIR" "$2"
  else
    python3 scripts/opencode/bridge-status.py "$STATE_DIR"
  fi
  exit $?
fi
for command in opencode flock; do
  command -v "$command" >/dev/null 2>&1 || {
    echo "Required command not found: $command" >&2
    exit 1
  }
done
REMOTE_URL="$(git remote get-url "$REMOTE_NAME")"
exec 9>"$STATE_DIR/bridge.lock"
flock -n 9 || {
  echo "Another ORRERY OpenCode bridge is already running." >&2
  exit 1
}

printf 'ORRERY OpenCode bridge started.\n'
printf '  Repository: %s\n' "$ROOT"
printf '  Remote:     %s (%s)\n' "$REMOTE_NAME" "$REMOTE_URL"
printf '  Queue:      %s\n' "$QUEUE_BRANCH"
printf '  Mode:       %s\n' "$MODE"
printf '  Polling:    every %s seconds\n' "$POLL_SECONDS"
printf '  OpenCode:   %s\n' "$(command -v opencode)"
printf 'Waiting for GitHub assignments. Press Ctrl-C to stop.\n'

redacted_log_excerpt() {
  local file="$1"
  [[ -r "$file" ]] || return 0
  tail -n 80 "$file" | sed -E -e 's/(gh[pousr]_[A-Za-z0-9_]{20,})/[REDACTED_GITHUB_TOKEN]/g' -e 's/(github_pat_[A-Za-z0-9_]{20,})/[REDACTED_GITHUB_TOKEN]/g' -e 's/(Bearer )[A-Za-z0-9._~+\/-]+/\1[REDACTED]/Ig' -e 's/((token|password|passwd|secret|api[_-]?key)[=:][[:space:]]*)[^[:space:]]+/\1[REDACTED]/Ig'
}

report_bridge_error() {
  local message="$1" detail="${2:-}" signature marker body
  mkdir -p "$STATE_DIR/reported-errors"
  signature="$(printf '%s\n%s' "$message" "$detail" | cksum | awk '{print $1}')"
  marker="$STATE_DIR/reported-errors/$signature"
  [[ -e "$marker" ]] && return 0
  body="$(printf '## OpenCode bridge error\n\n- Time: %s\n- Repository: %s\n- Queue: %s\n- Error: %s\n\n```text\n%s\n```\n\nRepeated identical reports are deduplicated locally.' "$(date -u '+%Y-%m-%d %H:%M:%S UTC')" "$ROOT" "$QUEUE_BRANCH" "$message" "$detail")"
  if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
    if gh issue comment "$BRIDGE_ISSUE" --repo "${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}" --body "$body"; then
      : > "$marker"
    else
      echo "Could not publish bridge diagnostics to issue #$BRIDGE_ISSUE; it will retry on the next occurrence." >&2
    fi
  else
    echo "Bridge error could not be reported: GitHub CLI is unavailable or unauthenticated." >&2
  fi
}

report_issue() {
  local issue="$1" body="$2" log_file="${3:-}" excerpt=""
  [[ "$issue" =~ ^[0-9]+$ ]] || issue="$BRIDGE_ISSUE"
  if [[ -n "$log_file" && -r "$log_file" ]]; then
    excerpt="$(redacted_log_excerpt "$log_file")"
    [[ -z "$excerpt" ]] || body+="\n\n### Captured OpenCode output\n\n```text\n$excerpt\n```"
  fi
  if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
    gh issue comment "$issue" --repo "${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}" --body "$body" || report_bridge_error "Could not post task result to issue #$issue" "gh issue comment failed."
  else
    report_bridge_error "GitHub CLI unavailable or unauthenticated" "Could not publish task result to issue #$issue."
  fi
}

process_queue() {
  local advertised_sha queue_sha id task_path task issue prompt log issue_number status task_blob_sha
  if ! advertised_sha="$(git ls-remote "$REMOTE_URL" "$QUEUE_REF" | awk 'NR == 1 {print $1}')"; then
    echo "Could not query queue ref $QUEUE_REF on $REMOTE_NAME." >&2
    return 1
  fi
  if [[ -z "$advertised_sha" ]]; then
    echo "Queue branch not found: $QUEUE_BRANCH (remote: $REMOTE_NAME)." >&2
    return 1
  fi

  # Fetch on every poll so interrupted tasks can resume even when the queue
  # branch itself has not changed. Completion/failure/block markers prevent replay.

  if ! git fetch --quiet --no-tags "$REMOTE_URL" "$QUEUE_REF"; then
    echo "Could not fetch queue branch $QUEUE_BRANCH." >&2
    return 1
  fi
  if ! queue_sha="$(git rev-parse FETCH_HEAD)"; then
    echo "Could not resolve fetched queue commit." >&2
    return 1
  fi
  if ! git cat-file -e "$queue_sha:$INDEX_PATH" 2>/dev/null; then
    echo "Queue index is missing at $queue_sha: $INDEX_PATH" >&2
    return 1
  fi

  mapfile -t task_ids < <(
    git show "$queue_sha:$INDEX_PATH" |
      sed -e 's/#.*//' -e '/^[[:space:]]*$/d' -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//'
  )

  for id in "${task_ids[@]}"; do
    [[ "$id" =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$ ]] || {
      echo "Ignoring invalid task ID in queue index: $id" >&2
      report_bridge_error "Invalid task ID in queue index" "$id"
      continue
    }
    [[ -e "$STATE_DIR/completed/$id" || -e "$STATE_DIR/failed/$id" || -e "$STATE_DIR/blocked/$id" ]] && continue

    task_path="$TASKS_PATH/$id.md"
    if ! task="$(git show "$queue_sha:$task_path" 2>/dev/null)"; then
      echo "Queue entry $id has no task file: $task_path" >&2
      touch "$STATE_DIR/failed/$id"
      report_bridge_error "Queue entry has no task file: $id" "$task_path"
      continue
    fi

    issue_number="$(awk '
      NR == 1 && $0 == "---" { front = 1; next }
      front && $0 == "---" { exit }
      front && $1 == "issue:" { print $2; exit }
    ' <<<"$task")"
    issue_number="${issue_number:-$BRIDGE_ISSUE}"
    task_blob_sha="$(git rev-parse "$queue_sha:$task_path")"

    log="$STATE_DIR/logs/$id.log"
    task_state_dir="$STATE_DIR/tasks/$id"
    mkdir -p "$task_state_dir"
    prompt_file="$task_state_dir/prompt.txt"
    # The complete immutable task document is the OpenCode prompt. Keep its
    # front matter intact so the execution transcript can be traced to GitHub.
    prompt="$task"
    printf '%s\n' "$prompt" > "$prompt_file"
    runner_args=(
      --state-dir "$STATE_DIR"
      --task-id "$id"
      --issue "$issue_number"
      --queue-sha "$queue_sha"
      --task-blob-sha "$task_blob_sha"
      --repo "${ORRERY_GITHUB_REPOSITORY:-zharia/orrery-window-manager}"
      --log "$log"
      --prompt-file "$prompt_file"
    )
    [[ "${ORRERY_OPENCODE_AUTO_APPROVE:-0}" == "1" ]] && runner_args+=(--auto)

    echo
    echo "=== OpenCode task $id (queue $queue_sha) ==="
    printf 'Local output: %s\n' "$log"

    # Keep a liveness heartbeat during quiet model/tool intervals. Structured
    # progress and the persistent GitHub comment are maintained by bridge-runner.py.
    (
      # Prevent heartbeat descendants from retaining the bridge lock after task completion.
      exec 9>&-
      while sleep 30; do
        printf '[%s] OpenCode task %s is still running.\n' "$(date '+%Y-%m-%d %H:%M:%S')" "$id"
      done
    ) &
    heartbeat_pid=$!

    if python3 scripts/opencode/bridge-runner.py "${runner_args[@]}"; then
      status=0
    else
      status=$?
    fi

    kill "$heartbeat_pid" 2>/dev/null || true
    wait "$heartbeat_pid" 2>/dev/null || true

    if (( status == 0 )); then
      touch "$STATE_DIR/completed/$id"
      report_issue "$issue_number" "## OpenCode task completed locally: `$id`

- Queue commit: `$queue_sha`
- Local checkout: `$ROOT`
- OpenCode exit status: `0`
- Persistent session/progress ledger: `$task_state_dir/state.json`
- Local transcript: `$log`

OpenCode executed the assignment in the local working tree. Review the local diff before committing or publishing."
      echo "Task $id completed."
    elif (( status == 74 )); then
      echo "Task $id was interrupted; its OpenCode session is retained for automatic resumption." >&2
    elif (( status == 75 )); then
      touch "$STATE_DIR/blocked/$id"
      report_issue "$issue_number" "## OpenCode task requires recovery: `$id`

The bridge refused to start a duplicate session because it could not establish a safe resume point. The task is blocked locally; inspect `$task_state_dir/state.json` and reconcile the recorded state before issuing a new task ID."
      echo "Task $id requires manual recovery and has been blocked against automatic replay." >&2
    else
      touch "$STATE_DIR/failed/$id"
      report_issue "$issue_number" "## OpenCode task failed locally: `$id`

- Queue commit: `$queue_sha`
- OpenCode exit status: `$status`
- Persistent session/progress ledger: `$task_state_dir/state.json`
- Local transcript: `$log`

The bridge will not retry this task automatically. Assign a new task ID to retry after correcting the cause."
      echo "Task $id failed with exit status $status; marked failed to prevent an automatic retry." >&2
    fi
  done

  # Record the exact fetched tip only after every indexed task has been handled.
  printf '%s\n' "$queue_sha" > "$STATE_DIR/last-queue-sha"
}

trap 'bridge_status=$?; report_bridge_error "Unexpected bridge failure (exit $bridge_status)" "Line $LINENO: $BASH_COMMAND"; exit "$bridge_status"' ERR

while true; do
  printf '[%s] Checking %s...\n' "$(date '+%Y-%m-%d %H:%M:%S')" "$QUEUE_BRANCH"
  poll_log="$STATE_DIR/logs/poll.log"
  : > "$poll_log"
  if process_queue >"$poll_log" 2>&1; then
    cat "$poll_log"
  else
    poll_status=$?
    cat "$poll_log" >&2
    poll_detail="$(redacted_log_excerpt "$poll_log")"
    report_bridge_error "Queue poll failed (exit $poll_status)" "$poll_detail"
    [[ "$MODE" == "once" ]] && exit "$poll_status"
    echo "Queue poll failed; reported to issue #$BRIDGE_ISSUE and will retry in $POLL_SECONDS seconds." >&2
  fi
  [[ "$MODE" == "once" ]] && break
  sleep "$POLL_SECONDS"
done
