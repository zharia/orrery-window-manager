# GitHub-to-local OpenCode bridge

The ORRERY bridge is a local task supervisor. GitHub transports immutable assignments; the developer's machine executes them through its installed OpenCode CLI. The bridge maintains a durable mapping between each queue task and its OpenCode session, publishes structured progress, and recovers interrupted work without silently creating duplicate sessions.

## Architecture and lifecycle

1. A task is committed to the dedicated `opencode/queue` branch. The queue contains Markdown prompts, never executable shell scripts.
2. The local watcher polls the queue and fetches its immutable index and task files without checking out the transport branch.
3. Each task is assigned a private local state directory under Git metadata: `.git/opencode-bridge/tasks/<TASK-ID>/`.
4. `bridge-runner.py` invokes `opencode run --format json` from the repository root. The CLI's newline-delimited JSON event stream is parsed as it arrives; ordinary terminal text is not scraped to infer progress.
5. The runner persists the OpenCode session ID as soon as it appears, records raw structured events and a human-readable transcript locally, and updates one persistent GitHub issue comment with coalesced milestones.
6. The bridge records terminal task outcomes locally. A later queue poll skips completed, failed or manually blocked tasks. An interrupted task is resumed in its original OpenCode session.
7. Queue polling and unexpected bridge errors are reported to [issue #92](https://github.com/zharia/orrery-window-manager/issues/92). Task progress and outcomes are reported to the issue in the task front matter, or #92 when no issue is specified.

The JSON event stream provides session identifiers and typed step, tool, text and error events. The bridge publishes bounded summaries, not raw tool input/output or token-by-token chatter. Raw events remain local for diagnosis.

## Start and operate

From the ORRERY checkout:

```bash
bash scripts/opencode/github-bridge.sh
```

The watcher polls every 15 seconds. Keep it running in a dedicated terminal. It prints a 30-second liveness heartbeat during quiet execution intervals; structured progress is also written to the terminal and to the task's GitHub status comment.

To process queued work once and exit:

```bash
bash scripts/opencode/github-bridge.sh once
```

Inspect the local task ledger without starting the watcher or requiring OpenCode:

```bash
bash scripts/opencode/github-bridge.sh status
bash scripts/opencode/github-bridge.sh status <TASK-ID>
```

The status view lists task lifecycle, session ID, destination issue, first-seen queue revision and last update. Stop the watcher with Ctrl+C. It uses the configured Git remote named `origin` by default and queue branch `opencode/queue`. It does not switch branches or modify the developer's current branch. A lock prevents concurrent bridge instances.

Required local commands: `git`, `opencode`, `flock`, `python3`. The `gh` CLI must be installed and authenticated for GitHub issue reporting; execution and local state recording continue if GitHub reporting is unavailable.

### Configuration

| Variable | Default | Purpose |
|---|---:|---|
| `ORRERY_OPENCODE_REMOTE` | `origin` | Git remote used for queue polling |
| `ORRERY_OPENCODE_QUEUE_BRANCH` | `opencode/queue` | Queue branch |
| `ORRERY_OPENCODE_POLL_SECONDS` | `15` | Poll interval |
| `ORRERY_OPENCODE_AUTO_APPROVE` | `0` | Set to `1` to pass OpenCode's `--auto` flag |
| `ORRERY_GITHUB_REPOSITORY` | `zharia/orrery-window-manager` | Repository receiving progress/result comments |
| `ORRERY_OPENCODE_BRIDGE_ISSUE` | `92` | Issue receiving bridge-level diagnostics and tasks without a target issue |

Normal OpenCode permission handling remains in force by default. Auto-approval is an explicit local choice; enable it only when you trust the queue writers and accept unattended terminal execution.

## Task format and dispatch

Each assignment is a new immutable Markdown file. The queue index is append-only.

```markdown
---
issue: 90
---

# Task title

Implement the requested change in the local checkout. Run the relevant tests and report the results.
```

1. Create `opencode/queue/tasks/<TASK-ID>.md` with a unique ID containing only letters, digits, dots, underscores or hyphens (maximum 64 characters).
2. Include YAML front matter with the destination issue number. Omit `issue` to report to bridge diagnostics issue #92.
3. Write a bounded, testable assignment: observed behaviour, investigation scope, required outcome, regression coverage and validation expectations.
4. Append the exact task ID to `opencode/queue/INDEX` in the same commit as the task file.
5. Commit both changes to `opencode/queue`. Never reuse or edit an existing task ID.
6. Monitor the destination issue's single maintained progress comment and final result comment. The local terminal continues to show the full event stream and heartbeat.

Do not enqueue overlapping tasks that edit the same files while an earlier assignment is still running unless the work is deliberately coordinated.

## Durable state and recovery

The bridge's local state is stored beneath the repository's Git metadata directory and is not committed:

| Path | Purpose |
|---|---|
| `.git/opencode-bridge/tasks/<ID>/state.json` | Durable task status, OpenCode session ID, progress-comment ID and milestones |
| `.git/opencode-bridge/tasks/<ID>/events.jsonl` | Raw structured OpenCode event stream |
| `.git/opencode-bridge/tasks/<ID>/prompt.txt` | Exact prompt submitted for the task |
| `.git/opencode-bridge/logs/<ID>.log` | Human-readable local transcript |
| `.git/opencode-bridge/completed/<ID>` | Completed-task marker |
| `.git/opencode-bridge/failed/<ID>` | Failed-task marker |
| `.git/opencode-bridge/blocked/<ID>` | Manual-recovery marker |
| `.git/opencode-bridge/last-queue-sha` | Last fully processed queue revision |

The JSON state file is written atomically. It records the first-seen queue commit, the task file's Git blob SHA, timestamps, exit status, GitHub progress-comment ID and OpenCode session ID. The task blob SHA is checked on every poll; changing a task file while reusing its ID is treated as an immutability violation and blocked. The session ID is persisted as soon as an event exposes it. A task's GitHub progress comment is created once and subsequently edited; transient reporting failures do not invalidate local state.

On a normal interruption, the task is marked `interrupted`. The next queue poll invokes OpenCode with the same `--session` ID and a resume instruction. If the bridge restarts while the state still says `running`, it follows the same recovery path. A missing state file alongside prior event/transcript artifacts is also treated as `recovery_required`; a corrupt or mismatched state file is preserved under a timestamped `state.invalid-*.json` name and replaced with a visible recovery record. The runner never silently assumes that a new session is safe.

If the process was interrupted before a session ID could be captured, the bridge marks the task `recovery_required` and blocks automatic replay. This is deliberate: starting a fresh session could duplicate partially completed work. Reconcile the task's local state and working-tree diff before issuing a new task ID. Do not delete state files merely to force a retry.

A task that exits unsuccessfully is marked failed and is not automatically replayed. Correct the cause and issue a new task ID. A blocked task is also not automatically replayed; manual reconciliation is required.

## Progress and reporting semantics

- **Accepted/running:** the task status comment is created or updated with the task ID and session identity.
- **Meaningful events:** step starts/finishes, completed tool calls, agent text updates and errors become bounded milestones.
- **Coalescing:** structured progress updates are grouped and published at most once per 20 seconds, apart from the initial session identity update.
- **Quiet-period heartbeat:** while a task is active, the runner refreshes its GitHub status comment every 60 seconds even if OpenCode emits no new event. This distinguishes a quiet tool/model interval from a dead bridge.
- **Completion/failure:** the same status comment is updated to the terminal state; the bridge also posts a concise final result comment.
- **Heartbeat:** a 30-second heartbeat indicates that the runner process remains alive. It is not evidence of forward progress.
- **Reporting outage:** GitHub comment failures are printed locally; execution state and transcripts remain on disk and are retried on later progress updates.

The bridge does not publish raw tool arguments, raw tool output or full event payloads to GitHub. The local transcript is the detailed evidence. Common GitHub token, bearer-token, password, secret and API-key patterns are redacted before publishing progress summaries. Raw execution output is never copied into task comments.

## Safety and operating model

- Only trusted writers should be allowed to update the queue branch. Queue writers can cause OpenCode to invoke tools on the local machine.
- Queue content is submitted as a prompt; it is never evaluated as Bash by the bridge.
- OpenCode is instructed to inspect and preserve pre-existing local changes, avoid destructive operations outside the repository, and not push or publish unless explicitly authorised by the assignment.
- The bridge runs in the current checkout and does not switch branches. The queue branch is transport-only.
- Review the resulting local diff before committing or publishing.
- The bridge lock prevents competing watcher processes from executing the same queue concurrently.

## Instructions for agents receiving work

- Read `AGENTS.md` and the relevant architecture/specification documents before implementation.
- Inspect `git status` first and preserve all pre-existing changes.
- Work on the currently checked-out development branch; never checkout `opencode/queue`.
- Implement and test the assignment locally. Do not merely return a plan or ask the developer to run commands.
- Do not push, publish, create releases or modify the queue unless explicitly authorised.
- Report concrete changed files, commands and test outcomes, plus unresolved blockers.
- Do not alter bridge state files or fabricate task status markers.
- If interrupted, the bridge will resume the same OpenCode session. Do not create a replacement task ID while the original task remains active or interrupted.

## Troubleshooting

| Symptom | Interpretation / response |
|---|---|
| No new milestone for a short period | The model or a tool may be working. The heartbeat indicates process liveness only. Inspect the local transcript and OpenCode session if the pause is prolonged. |
| Progress comment is absent or stale | Confirm `gh auth status`, network access and the task issue number. Local state and events are retained even if GitHub reporting fails. |
| Task resumes after watcher restart | Expected. The runner reuses the persisted OpenCode session ID. |
| Task enters `recovery_required` | No session ID was durably captured before interruption. The bridge refuses to create a duplicate session; reconcile local state manually. |
| Task is marked failed | Read the local transcript and event stream. Assign a new task ID after correcting the cause. |
| Task is blocked | Inspect `.git/opencode-bridge/tasks/<ID>/state.json`; do not delete the marker or state to force replay. |
| `Another ORRERY OpenCode bridge is already running` | Check the existing watcher before terminating anything. Do not launch a competing instance. |
| Queue polling error | Check remote configuration, queue branch access and Git authentication. Watch mode retries at the configured interval. |
| No GitHub report | Verify `gh` installation/authentication and network access. The local terminal and `.git/opencode-bridge/` remain the source of detailed execution evidence. |
