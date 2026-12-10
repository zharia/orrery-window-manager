# GitHub-to-local OpenCode bridge

ORRERY has a local execution bridge for work assigned through GitHub. The bridge keeps source-code execution on the developer's machine while allowing assignments to be issued remotely.

## Flow

1. The assignment is committed to the dedicated `opencode/queue` branch.
2. The local bridge checks the branch ref with `git ls-remote`. It fetches only when polling the queue.
3. The bridge reads the immutable task IDs in `opencode/queue/INDEX` and retrieves each corresponding `opencode/queue/tasks/<ID>.md`.
4. The bridge changes into the repository root before invoking the locally installed OpenCode CLI; it relies on the process working directory rather than the unsupported `opencode run --dir` flag.
5. OpenCode inspects the checkout, edits files and runs terminal commands/tests locally. The bridge invokes `opencode run` from the repository root; it does not pass `--dir` (unsupported by the installed CLI version).
6. While OpenCode is active, the bridge prints a heartbeat every 30 seconds. This is a liveness indicator, not a progress estimate; task output is streamed to the terminal and captured in a transcript.
7. The bridge records the task ID under the repository's Git metadata directory so it is not executed twice, and posts the outcome to the issue named in the task front matter when `gh` is authenticated.
8. Queue polling failures and unexpected bridge errors are captured and reported to [issue #92](https://github.com/zharia/orrery-window-manager/issues/92). Task execution failures are reported to their assigned issue and include a bounded, credential-redacted excerpt of the OpenCode transcript.

The queue contains prompts, not shell scripts. The bridge never evaluates queue content as Bash.

## Start the bridge

From the ORRERY checkout:

```bash
bash scripts/opencode/github-bridge.sh
```

It polls every 15 seconds. Keep this process running in a dedicated terminal while work is being assigned. During an OpenCode run, expect a `still running` heartbeat every 30 seconds; do not start a second watcher to try to wake it. The bridge uses a lock and refuses a concurrent instance. To process currently queued work once and exit:

```bash
bash scripts/opencode/github-bridge.sh once
```

Stop the watcher with Ctrl+C. It uses the configured Git remote named `origin` by default and the queue branch `opencode/queue`. The watcher does not check out the queue branch or change the developer's current branch. It fetches queue data into `FETCH_HEAD` and runs OpenCode in the existing local working tree.

Optional environment variables:

| Variable | Default | Purpose |
|---|---:|---|
| `ORRERY_OPENCODE_REMOTE` | `origin` | Git remote used for queue polling |
| `ORRERY_OPENCODE_QUEUE_BRANCH` | `opencode/queue` | Queue branch |
| `ORRERY_OPENCODE_POLL_SECONDS` | `15` | Poll interval |
| `ORRERY_OPENCODE_AUTO_APPROVE` | `0` | Set to `1` to pass OpenCode's `--auto` flag |
| `ORRERY_GITHUB_REPOSITORY` | `zharia/orrery-window-manager` | Repository receiving task-result comments |
| `ORRERY_OPENCODE_BRIDGE_ISSUE` | `92` | Issue receiving bridge-level runtime diagnostics |

By default OpenCode's normal permission handling remains in force. Auto-approval is an explicit local choice; enable it only when you trust the queue's writers and accept unattended terminal execution.

## Assignment format

Each task is a new immutable Markdown file. The queue index is append-only.

```markdown
---
issue: 90
---

# Task title

Implement the requested change in the local checkout. Run the relevant tests and report the results.
```

For example, add `opencode/queue/tasks/ORRERY-20261210-001.md` and append `ORRERY-20261210-001` to `opencode/queue/INDEX` in the same commit.

A task ID is processed once. Failed tasks are not automatically retried; issue a new task ID for a retry. The local completion ledger and transcripts live under the repository's Git metadata directory, not in the user's persistent state directory. The default transcript directory is `.git/opencode-bridge/logs/`; inspect the relevant `<TASK-ID>.log` locally when diagnosing a task. The bridge also keeps its lock, poll transcript, completion/failure markers and last-seen queue SHA there. These files are local Git metadata and are not committed.

## Error reporting

- Queue polling/fetch failures and unexpected non-zero shell failures are posted to the bridge diagnostics issue (default #92).
- OpenCode task failures are posted to the task's `issue` from its front matter; if absent, they go to #92.
- Task failure comments include the last 80 transcript lines. Common GitHub token, bearer-token, password, secret and API-key patterns are redacted before publication.
- Identical bridge errors are deduplicated locally. A failed GitHub publication is not marked as reported, so a later occurrence can retry it.
- Reporting requires the local `gh` CLI to be authenticated. If GitHub itself or `gh` authentication is unavailable, the bridge can only retain the transcript locally and emit a terminal warning; it cannot report through a broken network/authentication path.

## Safety and operating model

- GitHub is the assignment transport; the local OpenCode installation is the execution engine.
- Only trusted writers should have permission to update the queue branch. A queue writer can cause OpenCode to run tools on the local machine.
- The bridge does not execute shell text directly. It submits the assignment as a prompt to OpenCode.
- OpenCode is instructed to preserve pre-existing local changes, avoid destructive operations outside the repository, and not push or publish unless the task explicitly requests it.
- Review the resulting local diff before committing or publishing.
- The bridge requires Git access to the queue branch and an installed `opencode` CLI. The optional GitHub issue acknowledgement requires authenticated `gh`.

## Instructions for developers issuing work

1. Ensure the developer's bridge is running from an up-to-date checkout of `main`. The bridge must remain running on the machine where OpenCode should execute.
2. Create a new task file at `opencode/queue/tasks/<TASK-ID>.md`. Use a unique, descriptive ID containing only letters, digits, dots, underscores or hyphens (maximum 64 characters).
3. Begin the task file with YAML front matter containing the destination issue number:
   ```markdown
   ---
   issue: 90
   ---
   ```
   Omit the issue field only when the task should report to bridge diagnostics issue #92.
4. Write a concrete assignment. State the observed behaviour, investigation scope, implementation outcome, required regression coverage and relevant validation commands. Tell the agent to preserve unrelated working-tree changes and not push unless explicitly requested.
5. In the same commit, append the exact task ID as a new line to `opencode/queue/INDEX`. Never edit or reuse an existing task file or ID; the index is append-only.
6. Commit both changes to the `opencode/queue` branch. Do not put executable shell commands in the task file: it is a prompt for OpenCode, not a script.
7. Monitor the assigned issue for the completion/failure comment. If no task result appears, check the local bridge terminal for 30-second heartbeats and inspect the local transcript. A quiet interval shorter than 30 seconds is normal. A heartbeat means the CLI process has not yet returned; it does not prove forward progress.
8. A failed task is marked and will not be replayed. Correct the cause and enqueue a new task with a new ID.

Keep tasks bounded and independently verifiable. Do not enqueue a second task that edits the same files while the first is running unless the assignments are deliberately coordinated.

## Instructions for agents receiving work

- When operating as the local OpenCode worker, follow the assignment embedded in the task file. Inspect `git status` before editing and preserve all pre-existing changes.
- Work on the currently checked-out development branch; the bridge does not switch branches for you. Do not checkout `opencode/queue`: it is transport-only.
- Read `AGENTS.md` and the relevant architecture/specification documents before implementation. Treat repository instructions and the task's explicit acceptance criteria as binding.
- Implement and test the requested change locally. Do not merely provide a plan or tell the developer to run commands.
- Do not push, publish, create releases or modify the queue unless the assignment explicitly authorises it. Report changed files, commands and test outcomes, plus any unresolved blocker.
- Do not alter the bridge's completion/failure ledger or claim success by writing a status marker. The bridge records the CLI exit status after OpenCode exits.
- If the task cannot be completed safely, stop and explain the precise blocker rather than discarding local changes or broadening scope.

## Troubleshooting

| Symptom | Interpretation / response |
|---|---|
| No output for up to 30 seconds during a task | Normal; wait for the next heartbeat or OpenCode output. |
| Heartbeat continues but no task output | OpenCode is still running but may be waiting for permission or stalled. Inspect the local transcript and the OpenCode session; do not assume success. |
| No periodic queue-check line | The watcher may have exited or been stopped. Check the terminal's exit status and local poll log. |
| `Another ORRERY OpenCode bridge is already running` | A process holds the lock. Check the existing watcher before terminating anything; do not launch a competing instance. |
| Task failure comment | Read the linked local transcript path. The task ID is marked failed and requires a new ID for retry. |
| No GitHub report | Confirm `gh auth status`, network access and the configured repository/issue. The local transcript remains the primary evidence if remote reporting is unavailable. |
| Queue polling error | Check the configured remote, queue branch access and Git authentication. Polling retries at the configured interval in watch mode. |

The bridge cannot report through GitHub while the network or local GitHub authentication is unavailable. In that case, use the local terminal and files under `.git/opencode-bridge/`; do not infer that a missing issue comment means no task ran.
