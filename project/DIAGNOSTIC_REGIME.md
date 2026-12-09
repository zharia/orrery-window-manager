# ORRERY Diagnostics Policy

## Default development workflow

The standard `bash run.sh` path builds and launches the native hardware compositor. It retains a local launch log under `$XDG_STATE_HOME/orrery/logs` for ordinary failure review.

The normal launch path MUST NOT:
- invoke `strace`, `perf`, eBPF or another runtime profiler;
- automatically capture a framebuffer screenshot;
- upload screenshots, logs, profiles or diagnostic bundles;
- create GitHub issues or otherwise contact GitHub on exit.

This is an intentional change in development posture. The project has moved beyond continuous forensic collection. Profiling and evidence capture impose overhead, create noise and should not be part of every ordinary run.

## Explicit, on-demand diagnostics

The dedicated scripts under `scripts/diagnostics/` may remain available for a specific, documented investigation. They are not called by `run.sh`.

- `run-profiled.sh` and `run-traced.sh` are opt-in tools only. Use them when a concrete performance or syscall hypothesis requires attribution.
- `drm-acquisition.sh` is an opt-in host/DRM inventory tool for acquisition or device-selection failures.
- Screenshot capture is opt-in by setting `ORRERY_SCREENSHOT_PATH` to an explicit local destination before launch. The launcher never uploads it.
- Any external sharing of a log, screenshot or profile requires a deliberate, separate operator action.

Do not ask the operator to run broad exploratory diagnostics when the source can be inspected, the defect can be reproduced in CI, or a focused code-level correction can be made.

## Evidence and acceptance

Keep normal engineering verification proportionate to the change:
- compile and run focused automated tests in CI;
- preserve hardware rendering as a hard requirement;
- distinguish software-observable completion from physical display acceptance;
- request a hardware observation only when the change genuinely depends on the target GPU, KMS, input devices or display.

A diagnostic run must answer a named question and have a bounded collection scope. Remove or retire it when that question is resolved; do not let temporary instrumentation become permanent launch behaviour.
