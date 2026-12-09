# Frame Lifecycle and Rendering Invariants

**Status:** Foundational architecture requirement  
**Scope:** Native compositor and Strategic Interface; two separate frame pipelines

## Principle

Rendering is a bounded, deadline-sensitive activity. It consumes prepared state; it does not discover domain truth, perform persistence, traverse large semantic graphs or synchronously request runtime work.

ORRERY has two independent frame lifecycles. They exchange versioned state, but neither is a sub-phase of the other.

## Native compositor frame pipeline (Rust)

The compositor owns Wayland presentation and remains operational without Node, database or strategic UI.

1. **Event/input dispatch:** process protocol, device and compositor events; update native state.
2. **State reconciliation:** apply received resolved commands and reconcile surface/output state.
3. **Frame scheduling:** determine affected outputs and deadlines.
4. **Prepare frame:** calculate native scene state, damage, visibility and resource references.
5. **Render:** render prepared native state using the selected backend.
6. **Present and complete:** submit/present, process completion and release resources according to backend/protocol lifecycle.

Exact Smithay/backend callbacks may differ; this conceptual ordering is normative. Do not force a global frame loop where the backend is event-driven.

## Strategic Interface frame pipeline

1. **Ingest:** receive snapshots/events and validate envelope/version.
2. **Reconcile:** update client projection state by revision/sequence.
3. **Resolve view:** select the active information-space representation from prepared runtime view data.
4. **Layout:** compute or consume bounded layout results; schedule expensive work outside render callbacks.
5. **Prepare resources:** upload/update GPU resources, decode assets asynchronously and prepare draw data.
6. **Render:** draw prepared scene without mutating canonical domain state or initiating blocking work.
7. **Submit/observe:** submit frame and record timing, dropped frames and resource pressure.

React scheduling, chosen host and WebGPU lifecycle may impose additional constraints; document them rather than assuming browser semantics.

## Strategic Interface scheduling policy

The Strategic Interface renderer SHOULD be demand-driven. It maintains a dirty state with explicit invalidation reasons and requests a frame only when prepared visual state has changed or a bounded animation requires another frame.

- Multiple invalidations before the next scheduled frame are coalesced into one frame request; their required state changes are retained.
- A frame consumes the latest compatible prepared snapshot, not a queue of obsolete intermediate visual states.
- After presentation, the renderer returns to idle when no visual work remains.
- Continuous rendering is permitted only while a declared animation, transition, live visualisation or other time-dependent presentation is active. Every continuous reason has an owner and termination condition.
- Hidden, occluded or non-presented views SHOULD suspend or reduce visual work where correctness permits; state ingestion and semantic acknowledgements continue independently.
- Input feedback and accessibility-critical state changes are not deferred behind decorative animation.
- Frame scheduling is adapter/host-specific. It must not assume browser requestAnimationFrame semantics where the host is an embedded Linux UI runtime.

The compositor's native frame scheduling remains separately governed by Smithay/backend deadlines and damage. Strategic Interface scheduling MUST NOT drive or replace the compositor's frame loop.

## Scheduling and invalidation

Changes invalidate the smallest necessary scope: data projection, layout, GPU resources or visual frame. A data mutation does not automatically require a full scene rebuild. Coalesce redundant invalidations while preserving domain events and required acknowledgements.

Long-running work MUST be asynchronous, cancellable where meaningful, bounded and tagged with input revisions. Results apply only if source revisions remain compatible with current state. Stale results are discarded or retained only as explicitly labelled cache entries.

## Forbidden work in render-critical phases

No database access, synchronous IPC, network access, ontology validation, unbounded graph traversal, vector search, expensive transformation, blocking asset decode or arbitrary plugin execution in compositor frame/input paths or UI render callbacks.

The UI may perform small bounded presentation calculations. Expensive layout and projection calculations belong in runtime workers or explicitly scheduled UI workers, with immutable inputs and stale-result rejection.

## Multi-output and coordinate invariants

- Domain/information-space coordinates are not physical display coordinates.
- Distinguish world, region, output-logical, output-physical, viewport and surface coordinate frames.
- Every conversion declares source/destination frames, scale, transform and precision.
- Output hotplug, removal, scale/rotation/resolution changes MUST NOT alter entity identity or silently rewrite semantic relationships.
- A view may be reprojected for a new output topology; canonical information-space state remains independent.
- Independent output refresh rates and presentation deadlines must not force unnecessary synchronisation between outputs.

## Instrumentation

Record frame interval, render/submit/present duration where observable, missed deadlines, dropped frames, queue age, layout duration, GPU resource pressure and revision lag. Measurements identify output, backend, host, hardware and workload. A single FPS number is insufficient evidence.

## Acceptance

Tests demonstrate that render callbacks do not perform forbidden work; stale asynchronous results cannot overwrite newer state; runtime/database loss does not stop compositor presentation; output topology changes preserve domain identity; and the UI remains responsive during expensive information-space operations.


## Native compositor presentation continuity

The current DRM/GBM path uses demand-driven scene invalidation and permits only one outstanding page flip per output. Input and Wayland commit invalidations are coalesced by the event loop; after a page flip retires, the latest dirty scene is rendered. The renderer currently clears and repaints the complete output buffer. Partial damage and buffer-age reconstruction are not implemented, so pointer motion is a full-output repaint. Do not introduce partial repaint until buffer age, swapchain preservation and damage coordinate conversion are tested together; an incorrect partial repaint can itself expose stale or undefined buffer regions.

A mapped XDG root's cached render elements are continuity state. A non-empty last-known-good tree MUST survive a transient empty result from render_elements_from_surface_tree. The renderer rejects that empty replacement and does not advance the cached surface revision, allowing a subsequent dirty frame to retry. A new mapped root with no render elements is not cached until its first usable tree arrives. Explicit root unmapping removes the toplevel from the scene and is not blocked by this continuity rule.

This invariant prevents a temporary buffer-import/tree-construction gap from replacing visible client content with the compositor clear colour. It does not prove that all intermittent flicker has one cause; GPU fence, KMS page-flip and driver-level faults remain separate failure classes. Hardware acceptance must inspect actual client presentation and correlate any remaining flashes with frame submit/completion diagnostics.


## COSMIC compositor review: implementation guardrails

The COSMIC reference reinforces the distinction between frame invalidation, preparation, rendering, submission and actual presentation completion. ORRERY must keep these stages separately observable; a successful render/submit is not proof of a displayed frame. Preserve full-output repaint until buffer-age reconstruction, damage transforms, buffer lifetime and synchronization are correct. Input and render-critical callbacks must remain bounded and must not block on GPU, IPC, storage or asset work. See [Lessons from COSMIC Comp](COSMIC_COMP_LESSONS.md).

Where native `IN_FENCE_FD` submission is disabled, the render path performs an affirmative bounded EGL-fence completion wait (currently capped at 16 ms) before queueing the buffer to KMS. A successful wait is required: timeout, EGL wait error or an unsupported unsignalled fence type rejects the frame and enters the compositor's explicit render-failure path. The unsignalled buffer is never submitted, and Smithay's potentially unbounded `SyncPoint::wait()` fallback is never invoked. A missing fence is already signalled. The wait is measured as the `fence_probe` stage; failures increment `fence_wait_failures`. This is fail-closed behaviour: it preserves scanout correctness at the cost of stopping the compositor if GPU completion cannot be established. The wait must never move into input callbacks. Native `IN_FENCE_FD` remains disabled pending measured export-path validation; re-enabling it requires verifying the actual exported fence reaches KMS without an unbounded fallback.
