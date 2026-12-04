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
