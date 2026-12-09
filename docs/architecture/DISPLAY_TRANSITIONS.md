# Display Transitions

**Status:** implemented in the native DRM/GBM compositor; target-hardware acceptance remains required. Terminal-image startup handover is a separately documented, unimplemented enhancement.

## Behaviour

ORRERY uses a compositor-owned, full-output transition veil for display lifecycle changes:

- **Startup (current behaviour):** the first compositor-owned frame is rendered fully black. The scene is then revealed. This is the deterministic fallback.
- **Startup (future best-effort enhancement):** if the outgoing VT image can be retained and imported through a supported hardware path, it may be used as the initial background and faded away. This is not implemented; see [Startup Display Handover](STARTUP_DISPLAY_HANDOVER.md). A DRM framebuffer ID alone is not proof that its storage can be exported or retained.
- **VT departure requested through ORRERY:** Ctrl+Alt+F1..F12 starts a fade to black. The libseat VT request is deferred until the final opaque-black frame has completed its DRM page flip. The keyboard chord remains consumed and is not delivered to the focused client.
- **VT return:** after libseat reactivates the retained DRM/GBM/EGL resources, the retained scene is repainted and revealed from black.
- **Unplanned/external VT departure:** the compositor cannot animate before an external owner has already taken the VT. The return transition is still applied.

## Motion curve

The transition uses a symmetric cubic Bézier timing curve:

`cubic-bezier(0.65, 0.0, 0.35, 1.0)`

The implementation solves the Bézier x-coordinate with bounded bisection, then evaluates y. This is a true CSS-style cubic Bézier timing function, not a cubic polynomial applied directly to elapsed time.

Nominal duration is **440 ms**. The curve begins and ends with zero velocity, avoiding an abrupt start/stop. The same timing function is used in both directions.

## Rendering and lifecycle ownership

- The veil is a black, fractional-alpha solid draw composed by Smithay's hardware-backed GLES frame after client surfaces and the system cursor.
- The veil is applied to the final output frame, so windows, wallpaper/background and cursor fade together. Client buffers, surface alpha, focus, input routing and scene identity are not mutated.
- No software renderer, framebuffer readback, blocking sleep or separate animation thread is introduced.
- The calloop dispatch cadence is temporarily raised to approximately 60 Hz while a transition is active; normal event-driven rendering resumes when the reveal completes.
- On VT departure, the compositor waits for the final black frame's page-flip retirement before calling libseat to change VTs. The session's transition clock is stopped while paused.
- On VT activation, the retained scene is repainted and a new fade-in begins.

## Acceptance

CI must compile the Rust compositor. Target hardware must verify:

1. Startup begins black and reveals smoothly without a diagnostic test-pattern flash.
2. Ctrl+Alt+Fn fades to black before the VT changes.
3. Returning to ORRERY fades the retained desktop in without flicker or stale frames.
4. Repeated VT departures/returns remain reliable.
5. Input and Wayland client responsiveness remain intact during transitions.
6. No diagnostic renderer frames are submitted on the interactive compositor path.

A passing CI build does not prove the visual curve, page-flip ordering or GPU presentation behaviour on the target GPU.
