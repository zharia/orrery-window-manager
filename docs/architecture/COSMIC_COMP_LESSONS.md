# Lessons from COSMIC Comp

**Review target:** [pop-os/cosmic-comp](https://github.com/pop-os/cosmic-comp)  
**Review date:** 2026-12-09  
**Purpose:** Extract architectural lessons for ORRERY; this is not a proposal to copy COSMIC wholesale.

## Compatibility and licensing boundary

COSMIC Comp is a useful reference for mature Wayland compositor organisation, input routing, KMS/rendering and multi-backend separation. Its current code uses Smithay 0.7.x and project-specific revisions; ORRERY is pinned to Smithay 0.4.4. Treat its source as an architectural reference, not API-compatible implementation material. COSMIC is GPL-3.0-only; do not copy or adapt code without a deliberate licence-compatibility review.

## Lessons to adopt

### 1. Explicit compositor state and subsystem ownership

COSMIC's central state composes backend, shell, renderer, Wayland protocol state and XWayland state, while subsystems retain distinct responsibilities. ORRERY should converge on the same ownership clarity without making one global state object the dumping ground for all logic.

Target boundaries:

- **Compositor state:** owns shared event-loop/display handles and coordinates lifecycle.
- **Backend/output:** owns DRM/KMS device, output, renderer and presentation completion.
- **Wayland protocol:** owns protocol state and client lifecycle.
- **Input/seat:** owns device-to-seat association, focus/grab policy and delivery.
- **Scene/presentation:** owns prepared scene state and render-element cache.
- **XWayland:** owns X server/XWM lifecycle while sharing the compositor's display, seat, scene and presentation path.

The current ORRERY wayland_server.rs and hardware_probe.rs have become unusually large. Decomposition should be incremental and ownership-driven, not a cosmetic file split. Preserve one authoritative owner for each mutable state domain.

### 2. Seat-centric input routing is a complete pipeline

A device being detected is not equivalent to input reaching a client. ORRERY's input inventory/capability layer must be followed by a coherent pipeline:

1. Device event arrives from libinput/backend.
2. Device is associated with the correct Smithay seat.
3. Compositor shortcuts and grabs are evaluated with explicit precedence.
4. Pointer position/ray and target are resolved against the current scene/view revision.
5. Focus, capture, constraints and activation policy are applied.
6. A correctly ordered event is delivered to the focused/captured Wayland surface.
7. Key/button release and device-removal cleanup are guaranteed.

Keyboard focus, pointer hover, pointer capture and activation target are separate state relationships. Do not conflate them into one “focused window” field. XWayland input grabs and pointer constraints must be handled through the same seat-level policy rather than a parallel ad hoc route.

### 3. Rendering correctness precedes damage optimisation

COSMIC's use of Smithay damage tracking and buffer-age reconstruction is a valuable pattern. ORRERY currently uses correctness-first full-output repainting in its DRM path. Keep that until the buffer preservation contract is demonstrably correct.

Partial damage is safe only when the implementation accounts for:

- damage expressed in the correct coordinate space and output transform;
- buffer age/history and reconstruction of every region not current in the selected buffer;
- swapchain/buffer lifetime and synchronization;
- surface damage aggregation and renderer-specific import/update semantics;
- KMS presentation completion and retry after failed or missed presentation.

A partial repaint without valid buffer-age reconstruction can expose stale or undefined pixels and create flicker. Do not treat “less GPU work” as a correctness improvement by itself.

### 4. Model presentation as distinct stages

Maintain explicit state and diagnostics for:

invalidated → scheduled → prepared → rendered → submitted → presented/completed

These are not interchangeable. A render submission is not proof that KMS displayed the frame. Frame callbacks, presentation feedback and buffer release must follow the actual protocol/backend lifecycle. One outstanding page flip per output is a defensible initial invariant; output deadlines should remain independent where possible.

### 5. Keep the event loop responsive

COSMIC's event-loop architecture and historical reports of blocking buffer work on a shared loop highlight a general hazard: synchronous GPU/buffer operations or large copies can stall input and unrelated outputs.

ORRERY event/input callbacks should perform bounded state transitions and enqueue work. They must not wait on GPU fences, broker calls, database access, blocking asset decode or large CPU copies. If rendering/import work cannot be made nonblocking immediately, measure its duration and isolate it from input and unrelated output dispatch as the architecture evolves.

### 6. XWayland is integrated, not a second desktop

XWayland needs its own server/XWM lifecycle, but its windows are compositor-managed surfaces. It must share the compositor's scene, seat/focus policy, stacking, output selection, damage and presentation path. Chromium's X11 connection failure is not solved by launching a separate X server outside ORRERY; the compositor must start and service XWayland and publish the appropriate DISPLAY/Xauthority environment to launched legacy clients.

### 7. Backend modularity is useful; breadth is not the MVP

COSMIC supports multiple backends. ORRERY should preserve backend interfaces where they reduce coupling, but the MVP remains the explicitly selected hardware DRM/GBM path. Do not add Winit, X11 or software-rendering fallbacks merely to imitate COSMIC's backend matrix. Hardware rendering is a product requirement, not a fallback preference.

## ORRERY-specific implementation consequences

- Keep Smithay 0.4.4 API usage grounded in the pinned version and existing API audit.
- Keep OpenUSD scene composition and semantic/domain policy outside input and frame-critical callbacks.
- Make input delivery observable end-to-end: physical event, dispatch, seat, focus/capture decision, client delivery, and resulting frame/presentation.
- Treat transient empty surface-tree/render-element results as a continuity failure: retain the last-known-good visible tree for a still-mapped root, while allowing explicit unmap/destruction to remove it.
- Diagnose flicker by separating scene/cache discontinuity, renderer/import failure, GPU synchronization, KMS page-flip and driver-level causes. Do not assume one root cause without correlated evidence.
- Do not use software rendering to conceal a broken hardware path.

## Study order

1. [COSMIC state.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/state.rs) — shared state and ownership.
2. [COSMIC input/mod.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/input/mod.rs) — seat/device/focus/grab routing.
3. [COSMIC backend/render/mod.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/render/mod.rs) — render and damage lifecycle.
4. [COSMIC backend/kms/mod.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/kms/mod.rs) and [device.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/kms/device.rs) — output/device ownership.
5. [COSMIC backend/mod.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/mod.rs) — backend boundary.

This review informs ORRERY's architecture and acceptance criteria; it does not assert that the above improvements have already been implemented.
