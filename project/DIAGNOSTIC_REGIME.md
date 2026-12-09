# ORRERY Unified Hardware Diagnostic Regime

## Purpose

Replace serial operator-driven troubleshooting with one bounded, unattended diagnostic session. The operator must not be asked to run separate probes, copy logs, or reproduce individual hypotheses. The compositor and launcher collect the evidence in one launch and upload one report on exit.

This regime is diagnostic, not an acceptance claim. It must distinguish what software can measure from what only a human can observe.

## Operator contract

1. Update ORRERY from `main`.
2. Run `bash run.sh` once from the active VT.
3. Observe the display if desired; no sequence of key combinations, manual test cases, or log handling is required.
4. Stop the session once with Ctrl+C.
5. The launcher uploads one consolidated GitHub issue.

No follow-up run is requested unless the first report identifies a specific missing measurement or a code change requires a before/after comparison.

## Collection phases

The single session is divided by monotonic timestamps and phase markers.

| Phase | Collection | Diagnostic question |
|---|---|---|
| 0 — Host inventory | DRM node and PCI identity, kernel driver, connector/mode, CRTC and plane properties, EGL vendor/renderer/version, GLES version, GBM formats/modifiers, explicit-sync capabilities | Is the selected graphics stack and KMS path what the compositor expects? |
| 1 — Startup / blank scene | DRM acquisition, renderer initialisation, first modeset, first buffer allocation, first queue and first page-flip completion | Is the initial modeset or first buffer path unusually slow? |
| 2 — Idle baseline | libinput callback-work duration, vblank interval, submitted/completed frame counts, queue/finish/unbind timings, CPU usage where available | Is the compositor blocking or rendering when idle? |
| 3 — Client presentation | One automatically launched Kitty instance, configure/map timestamps, surface-tree import/build, draw, finish, unbind, queue, page-flip completion and frame-callback timing | Which stage stalls when a real SHM client is presented? |
| 4 — Input observation | Physical libinput key/button/motion arrival, event timestamp, compositor dispatch duration, focused surface, forwarding/interception result, input-to-next-frame and input-to-page-flip latency | Does input arrive late, get delayed in the event loop, fail focus, or reach the client without a corresponding presented frame? |
| 5 — Cursor observation | Pointer device discovery, raw motion, clamped output position, cursor draw invocation and bounds, frame submission/completion | Is the pointer event path alive and is a cursor primitive included in completed output frames? |
| 6 — Shutdown | Exit reason, pending frames, callback errors, session/DRM release and process exit status | Does the compositor release the VT and graphics/input resources cleanly? |

The phases are automatic and must not require the operator to trigger a separate test for each one. If Kitty cannot be launched, the report records the failure and continues collecting the remaining host/DRM diagnostics.

## Required aggregate measurements

Per-event logging is forbidden in hot paths. Keep counters and bounded histograms, then emit one summary at phase boundaries and shutdown.

- Frame count: requested, rendered, queued, completed, timed out and failed.
- Frame stages: scene build, draw, finish, unbind, queue and queue-to-page-flip completion.
- For each duration: count, p50, p95, p99 and maximum; retain individual samples only for slow outliers.
- Event loop: dispatch duration p50/p95/p99/max and maximum uninterrupted callback duration.
- Input: counts by event type/device, event-to-dispatch delay, libinput callback-work duration, dispatch-to-next-frame delay, and frame-queue-to-completion delay.
- Keyboard: physical key events, focus target, forwarded events, compositor shortcuts intercepted and dispatch errors.
- Pointer: physical motion/button counts, output extent, final position, cursor rectangle and whether cursor drawing was attempted in each rendered frame.
- Graphics: PCI vendor/device, kernel driver, EGL/GLES identity, buffer fourcc/modifier, plane format support and relevant explicit-fence properties.
- Lifecycle: startup milestones, session pauses/reacquisitions, shutdown path and exit status.

Histograms must be bounded and allocation-free in the render/input hot paths. Use monotonic time for durations. Do not log key values or text content in the final report; event counts and state transitions suffice.

## Explicit-sync investigation

The queue stall must not be labelled an explicit-sync defect from fence exportability alone.

For each rendered frame, record whether the renderer returned a fence, whether it was already signalled, whether it is exportable, and the duration of the GBM queue call. Also record whether the DRM primary plane exposes `IN_FENCE_FD` and whether the kernel/device supports the relevant syncobj timeline operations. Do not export-and-discard a fence merely to test it.

Interpretation:
- No renderer fence: explicit-fence handoff is not available from that frame; inspect the GBM/DRM fallback wait path.
- Fence exists but is not exportable: the renderer cannot provide a native fence FD; inspect the fallback wait path.
- Exportable fence plus no plane input-fence property: KMS cannot consume the fence through that plane property; inspect whether GBM waits synchronously.
- Exportable fence and plane input-fence property: verify that the actual queue path passes the fence rather than merely assuming it does.
- Fast queue with slow page-flip completion: investigate KMS scheduling/display completion, not CPU-side queue submission.
- Slow queue with fast subsequent completion: investigate synchronous work inside GBM queueing, including implicit synchronization and buffer-age/BO handling.

No synchronization workaround is to be merged until the report identifies which branch is occurring.

## Kernel and syscall tracing

The standard `run.sh` path builds the compositor first, then prefers `perf record` sampling of the compositor and inherited client process tree. It records 99 Hz userspace CPU-clock samples with DWARF call stacks and emits a symbol/call-graph report. The binary `perf.data` is retained in the local session trace directory. `perf` is used only when the host permits performance-counter access; otherwise the launcher falls back to `strace -ff`. Compilation is outside either profiler so compiler activity cannot swamp runtime evidence.

The `strace` fallback records epoch timestamps, syscall wall durations, file-descriptor paths and selected syscall classes covering file/memory operations, IPC/networking, futex waits, polling, reads/writes, and ioctls (including DRM interactions). Per-process trace files are retained under the session log directory. The launcher emits the 100 slowest syscalls (threshold 5 ms) into the consolidated session log, which is automatically attached to the GitHub issue. The `perf` report and bounded `strace` summary are included in the consolidated launch log; raw profile/trace data remains local.

Interpretation:
- Long `futex`, `poll` or `epoll_wait` calls identify blocking waits and their duration, but must be correlated with the owning thread and event-loop phase.
- Long `ioctl` calls on DRM/GBM descriptors implicate kernel/driver interaction, not automatically the GPU itself.
- Long `mmap`, `madvise`, `read`, `write` or page-fault-related activity helps distinguish memory/buffer handling and I/O from pure userspace work.
- If the compositor's long surface-import interval contains no correspondingly long syscall, inspect the `perf` call graph for CPU-heavy Mesa/GLES upload, pixel conversion, allocation or copy paths. If samples show scheduler/context-switch effects rather than CPU consumption, use eBPF scheduler tracing as the next targeted step rather than adding more application timers.
- `strace` perturbs syscall-heavy workloads. Treat it as attribution evidence; compare the traced session with existing untraced frame timings and do not treat traced wall-time as a performance benchmark.

## Interpretation and acceptance

The report must separate:
- **Measured fact:** a timestamp, counter, duration, capability or returned error.
- **Inference:** a likely causal explanation supported by multiple measurements.
- **Unverified observation:** anything the compositor cannot sense, including whether a human can see the cursor on the physical panel or whether rendered text is legible.

A cursor draw counter is not proof of visible cursor presentation. A completed page flip is not proof that the pointer is perceptually visible. Physical cursor visibility remains an operator observation, but it must not trigger another bespoke diagnostic run.

The first report should be sufficient to choose the next code change. If a follow-up run is necessary, it must compare a specific before/after metric and must not repeat the entire exploratory process.

## Current status

The current implementation separates scene build, draw, frame finish, renderer unbind, fence inspection, GBM queue and queue-to-page-flip completion durations; tracks frame completion; inventories primary/cursor plane properties including `IN_FENCE_FD`; and records physical keyboard delivery without retaining key values. Input event timestamps are compared with the monotonic clock at callback entry to estimate event-to-dispatch delay. The latest physical input timestamp is carried with the next client frame through queue submission and measured again when that exact frame completes its page flip. Input-to-frame-queue remains a separate measurement. Monotonic phase markers identify initialisation, host inventory completion, compositor readiness, Kitty launch and shutdown. The Issue #27 run showed keyboard delivery to Kitty and a 220–435 ms GBM queue stall while drawing remained around 1 ms.

Commits `28c7344`, `4699a17`, `6c80d7f`, `308b809` and `3260124` implement the first consolidated regime increment: bounded, allocation-free duration histograms for client-frame scene build, draw, finish, unbind, fence inspection, GBM queue and queue-to-page-flip completion; one aggregate summary at shutdown; and automatic launch of exactly one Kitty diagnostic client after the Wayland output is published. If Kitty is unavailable, collection continues and records the launch failure. Commits `ff30f7f` and `8b6c4cb` replace per-key logging with privacy-preserving keyboard counters (received, forwarded, intercepted and unavailable). Fence presence, signalled state and exportability are recorded without exporting and immediately discarding the fence.

Still outstanding: a bounded automatic stop option and duration instrumentation for non-libinput calloop callbacks. The libinput source callback now has its own bounded, allocation-free work-duration histogram (count, average, p50, p95 and maximum). `calloop`'s blocking `dispatch(timeout)` duration is deliberately not misreported as callback execution time. The launcher now writes a versioned JSON summary beside the full local log and embeds that JSON in the automatically created GitHub issue, alongside the bounded log tail. The JSON contains session metadata, monotonic phase markers, aggregate diagnostic lines and parsed key/value metrics; it deliberately excludes raw per-event input records and key values. Cursor draw invocation is counted per rendered frame; this remains a software-side inclusion measurement, not proof of physical visibility. The physical cursor's perceptual visibility remains an observation that software cannot independently certify. The present work is a consolidated unattended collection increment, not the complete regime. The operator should not be asked to perform another run until the outstanding collection is integrated.

## Issue #39 interpretation and next profile

Issue #39 reports 11 measured surface imports with a mean of 47.41 ms but a median bucket of at most 1 ms; the maximum was 374.99 ms. Therefore the mean is dominated by a small number of severe outliers and must not be described as a constant 47 ms import cost. Scene-tree construction remained at 0.03 ms mean and drawing at 0.86 ms mean. GBM queue averaged 0.47 ms, and queue-to-flip averaged 12.65 ms. The next investigation must attribute the rare long import calls to userspace stacks rather than infer a general throughput problem.

The runtime launcher now attempts an inherited 99 Hz `perf` CPU-clock profile with DWARF call stacks. The generated text report is included in the automatically uploaded issue; raw `perf.data` remains in the local trace directory. If the host denies performance-counter access or lacks `perf`, the launcher transparently falls back to the existing `strace` process-tree trace. This is an attribution increment, not a rendering fix. The `Error: No directories to watch provided` line remains unassigned and must be traced independently.


## Issue #40 findings — software-rendered Kitty and unresolved import outliers

Issue #40 (session `20261208T213018Z`, commit `0420b31`) completed normally and produced a usable CPU profile.

Measured facts:
- The profiler attributes samples to the `kitty` process and its `llvmpipe` worker threads. The sampled client stack enters Mesa `llvmpipe_draw_vbo`, and its presentation path includes `dri2_wl_swrast_swap_buffers`, `dri2_wl_swrast_get_image` and `memcpy`. This establishes that **Kitty used Mesa's software rasteriser during this session**.
- This does **not** establish that ORRERY's GBM-backed GLES renderer used llvmpipe. The two renderers are separate and the report does not yet print the compositor EGL vendor/renderer/version.
- Surface import averaged 88.87 ms across eight samples, with p50 at most 8 ms and maximum 252.44 ms. Scene build averaged 88.92 ms and closely tracks surface import; surface-tree construction itself averaged 0.04 ms. This points to the import interval as the measured cost, but the average is dominated by rare outliers.
- Compositor drawing averaged 0.44 ms; surface drawing 0.12 ms; cursor drawing 0.03 ms; GBM queue 0.24 ms; queue-to-flip 8.04 ms. Nine submitted frames completed over the session.
- Eight keyboard events were received and forwarded. Input-to-frame-queue and input-to-page-flip both had zero correlated samples. The report therefore does not prove client-side text delivery.
- Cursor drawing was invoked eight times. This does not prove that the cursor was visible on the physical display.
- The process exited with status zero. The report does not establish that the earlier `No directories to watch provided` message was resolved.

Interpretation:
1. Kitty's software renderer is a concrete client-side inefficiency and a plausible contributor to sluggish terminal presentation. Do not attribute it to ORRERY's compositor renderer without independent EGL identity.
2. The import outliers remain unresolved. The call graph excerpt is dominated by Kitty's software rendering and does not yet isolate the compositor's import call stack. Do not change surface-import architecture based on this profile alone.
3. Input forwarding and cursor drawing remain software-side observations, not end-to-end acceptance evidence.

Next diagnostic increment:
- The launcher now records only graphics-selection environment overrides that are inherited by both the compositor and its automatically launched Kitty client: `LIBGL_ALWAYS_SOFTWARE`, `MESA_LOADER_DRIVER_OVERRIDE`, `DRI_PRIME`, `__GLX_VENDOR_LIBRARY_NAME`, `__EGL_VENDOR_LIBRARY_FILENAMES`, `GBM_BACKEND` and `EGL_PLATFORM`.
- Add explicit EGL vendor/renderer/version reporting for the compositor's GBM-created EGL display and an independent client-side GL identity probe. Keep the identities separate.
- Split CPU profiling by process role or provide a compositor-only profile around the surface-import path, so client rendering cannot obscure compositor attribution.
- Add a client-side acknowledgement for a deterministic keyboard probe and correlate it to the compositor's focused surface; do not log typed content.
- Verify cursor pixels in a captured output frame or equivalent renderer-level test. A draw invocation counter is insufficient.

Issue #40 is diagnostic evidence, not a performance fix and not completion of the input/cursor acceptance criteria.


## Compositor framebuffer screenshots

The compositor supports a one-shot output screenshot through `ORRERY_SCREENSHOT_PATH`. When set, the first successfully rendered client frame is read back from the currently bound GBM framebuffer **after** the mapped Wayland surfaces and compositor cursor have been drawn, and before the target is unbound. The capture therefore records the compositor's actual composed output, not a client window image or a separate cursor-draw counter.

- Output is a top-down 32-bit BMP with the physical output dimensions.
- The screenshot is captured once; subsequent frames do not incur readback or synchronization overhead.
- Readback is deliberately a diagnostic/test operation and may synchronously wait for GPU completion.
- The standard `run.sh` diagnostic session automatically sets the path to the session trace directory's `output.bmp` and includes its path and byte size in the uploaded issue report.
- If no client frame is rendered, or readback fails, the issue report explicitly records that no screenshot was captured. A missing image must not be silently treated as a passing screenshot test.
- Rust unit tests verify BMP header/dimensions, RGBA-to-BGRA conversion, framebuffer row orientation and rejection of incomplete pixel buffers.

This is a real framebuffer capture of the compositor's rendered scene. It does not prove that the physical monitor successfully displayed the captured frame; that remains a separate KMS/presentation question.


## Cursor rendering and 4K frame-cost evidence

The 2026-12-09 14:39 UTC target run (issue #74, commit `17852c4`) captured a 3840×2160 compositor framebuffer over a 117.7-second session. It completed 2,937 submitted/presented frames and recorded 70 keyboard events (68 forwarded, 2 compositor shortcuts, 0 unavailable). This establishes sustained compositor operation and software-side keyboard forwarding, not Chromium/XWayland acceptance or proof of physical display quality.

The measured cursor-draw stage averaged 5.30 ms per frame (maximum 18.96 ms), dominating the measured draw stage's 5.51 ms average. The SVG cursor was being emitted as one GLES clear operation per horizontal scanline run. The renderer now coalesces identical runs across adjacent rows into larger rectangles, preserving the raster while reducing driver calls. Each startup reports `visible_rectangles`; the next target run must compare that count and the `cursor_draw` average against this baseline before claiming a performance improvement.

The same diagnostic run combined `strace` and `perf` instrumentation. Its long-tail input event and frame-queue latency maxima are therefore not clean production measurements. Input callback work averaged 0.04 ms, but maxima and tail latency must be re-measured without syscall tracing before attributing them to compositor code.
