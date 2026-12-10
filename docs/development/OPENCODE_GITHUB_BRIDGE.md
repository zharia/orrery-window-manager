# GitHub-to-local OpenCode bridge

ORRERY has a local execution bridge for work assigned through GitHub. The bridge keeps source-code execution on the developer's machine while allowing assignments to be issued remotely.

## Flow

1. The assignment is committed to the dedicated `opencode/queue` branch.
2. The local bridge checks the branch ref with `git ls-remote`. It fetches only when polling the queue.
3. The bridge reads the immutable task IDs in `opencode/queue/INDEX` and retrieves each corresponding `opencode/queue/tasks/<ID>.md`.
4. The bridge changes into the repository root before invoking the locally installed OpenCode CLI; it relies on the process working directory rather than the unsupported `opencode run --dir` flag.
5. OpenCode inspects the checkout, edits files and runs terminal commands/tests locally.
6. The bridge records the task ID under the repository's Git metadata directory so it is not executed twice, and posts the outcome to the issue named in the task front matter when `gh` is authenticated.
7. Queue polling failures and unexpected bridge errors are captured and reported to [issue #92](https://github.com/zharia/orrery-window-manager/issues/92). Task execution failures are reported to their assigned issue and include a bounded, credential-redacted excerpt of the OpenCode transcript.

The queue contains prompts, not shell scripts. The bridge never evaluates queue content as Bash.

## Start the bridge

From the ORRERY checkout:

```bash
bash scripts/opencode/github-bridge.sh
```

It polls every 15 seconds. To process currently queued work once and exit:

```bash
bash scripts/opencode/github-bridge.sh once
```

Stop the watcher with Ctrl+C. It uses the configured Git remote named `origin` by default and the queue branch `opencode/queue`.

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

A task ID is processed once. Failed tasks are not automatically retried; issue a new task ID for a retry. The local completion ledger and transcripts live under the repository's Git metadata directory, not in the user's persistent state directory.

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
