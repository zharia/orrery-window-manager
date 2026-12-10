# OpenCode task queue

This branch is the remote work queue consumed by `scripts/opencode/github-bridge.sh`.

For each assignment:

1. Add an immutable `tasks/<ID>.md` file. Use a unique ID containing only letters, digits, dots, underscores or hyphens.
2. Include `issue: <number>` in the task's YAML front matter when the result should be reported to a GitHub issue.
3. Append the ID on its own line to `INDEX`.
4. Commit both changes to `opencode/queue`.

Do not put executable shell scripts in the queue. Tasks are prompts for the locally installed OpenCode agent; OpenCode decides and executes the necessary terminal operations in the local checkout.
