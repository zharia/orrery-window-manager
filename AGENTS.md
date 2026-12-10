# Development agent entrypoint

Read README, architecture, system specification, Context execution model, frame lifecycle, development guide, active milestone and sprint before coding.

## Boundaries
- Rust/Smithay owns native Wayland/compositor facts and fallback.
- Node/TypeScript owns canonical domain and runtime orchestration.
- Dev Container specification is authoritative; no parallel schema.
- Context execution must be containerised, fail-closed, and never host-fallback.
- Workspace placement is presentation-only.
- Create ApplicationInstance only after process membership is verified.
- No IPC/database/domain work in frame/input-critical paths.
- Packages never import apps; domain packages do not depend on UI or DB SDKs.
- Never mark work done without evidence.

Bootstrap code is scaffolding, not evidence that isolation, compositor, protocol or Dev Container conformance exists.

## Local OpenCode task bridge

When an assignment is delivered through the GitHub-to-local OpenCode bridge, execute it in the existing checkout as instructed by the task. The bridge runs `opencode run` from the repository root and does not switch branches: remain on the current development branch, never checkout the transport-only `opencode/queue` branch, and preserve all pre-existing local changes. Implement and test the assignment rather than returning instructions for the developer to execute. Do not push or publish unless explicitly authorised by the task. The bridge records task completion from the OpenCode process exit status; do not fabricate or modify its status markers.

The bridge uses `scripts/opencode/bridge-runner.py` to consume OpenCode's JSONL event stream, persist the OpenCode session ID and task lifecycle, and maintain a single editable GitHub progress comment. Interrupted tasks resume in the same session; tasks without a safely captured session ID are blocked rather than replayed. Do not delete or fabricate bridge state. For task-file format, queue-index rules, startup, progress semantics, recovery and troubleshooting, read [OpenCode GitHub bridge guide](docs/development/OPENCODE_GITHUB_BRIDGE.md) before creating or diagnosing bridge assignments.
