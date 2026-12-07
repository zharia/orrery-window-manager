# ADR-0010: Adopt Existing Terminal Emulation and Provide Native Terminal Surfaces

- **Status:** Accepted architectural direction; embedded backend selection remains subject to technical validation
- **Date:** 2026-12-04
- **Decision owners:** ORRERY architecture
- **Supersedes:** No prior decision; clarifies the application of ADR-0008 to terminal applications

## Context

ORRERY requires terminal-based administrative and configuration applications, including applications built with OpenTUI. These applications should be usable as ordinary terminal programs outside ORRERY and should also be presentable inside ORRERY workspaces as desktop components, management panels and configuration surfaces.

Implementing a terminal emulator would duplicate a mature and technically extensive body of work: terminal protocol parsing and state, text shaping and glyph rendering, input translation, scrollback, terminal graphics, selection, clipboard integration, accessibility and performance optimisation. This is not a differentiating responsibility of ORRERY.

The architectural requirement is therefore to reuse an established terminal emulator and integrate it with ORRERY's native desktop presentation model.

## Decision

1. **Do not build a terminal emulator.** ORRERY MUST adopt and leverage an existing terminal emulator implementation. It MUST NOT independently implement VT/terminal emulation, terminal protocol parsing, terminal screen-state machinery, glyph rendering or terminal graphics protocols.
2. **OpenTUI is for terminal applications.** OpenTUI is the preferred framework for ORRERY-authored TypeScript terminal applications. It is not the renderer for the compositor, the Strategic Interface or the spatial Presentation Engine.
3. **Applications remain ordinary terminal applications.** An OpenTUI application MUST be usable through a conventional PTY and standard terminal I/O. It MUST NOT require ORRERY, a particular terminal emulator or an ORRERY-only terminal protocol to perform its core function.
4. **Provide a first-class ORRERY terminal surface.** ORRERY SHOULD support presenting an existing terminal-emulator session inside a native compositor-managed surface. Such surfaces may be arranged as workspace windows, panels, management consoles, configuration interfaces or other desktop components.
5. **Support external terminal hosts.** Users MUST be able to launch the same terminal applications in external terminal emulators, including Ghostty, Kitty and other compatible terminals. External terminal compatibility is based on ordinary terminal interfaces, not on ORRERY-specific embedding.
6. **Keep the host implementation replaceable.** ORRERY MUST define a narrow terminal-host integration boundary. The terminal emulator is an implementation dependency behind that boundary, not an ORRERY domain authority. Ghostty/libghostty is the initial embedded-backend candidate for investigation; this ADR does not mandate it or assert that embedding is already technically proven. Kitty is an external-host compatibility target, not an assumed embeddable library.
7. **Do not couple terminal presentation to React.** An embedded terminal is a native compositor/presentation surface, not a React DOM component or a canvas reimplementation of terminal output. React may compose surrounding controls, panels and application chrome.
8. **Keep process and presentation ownership separate.** Context owns the execution environment and process lifecycle. The terminal integration manages the PTY-facing session and terminal-host lifecycle. The emulator owns terminal emulation and rendering. The compositor and Workspace presentation system own native surface placement, focus and spatial presentation. The terminal application owns its business functionality.
9. **Rehosting must not imply process restart.** A terminal session and its attached process should be separable from its presentation host where the selected backend permits it. Moving or re-presenting a terminal surface MUST NOT implicitly restart the application or change its Context membership.
10. **One interactive attachment initially.** A terminal session has one effective terminal geometry. Initial implementation SHOULD permit one interactive presentation attachment per session. Multiple simultaneous views, each with independent dimensions or input focus, are deferred until explicit resize, input and ownership semantics are designed.
11. **No privileged shell-as-API.** Administrative applications MUST use defined ORRERY domain commands/services for management operations. A shell may be offered as an explicit user-facing diagnostic or command-line facility, but terminal text input is not the privileged internal API.
12. **Validate before selecting an embedded backend.** The embedded candidate must be evaluated for API stability, licence, packaging, renderer/GPU integration, input and clipboard behaviour, resize semantics, accessibility, lifecycle/cleanup, security boundary, performance and compatibility with Smithay and ORRERY's rendering architecture. If a library integration is unsuitable, use an upstream-supported external Wayland terminal client as a managed native window rather than implementing a new emulator or maintaining a private emulator fork.

## Ownership boundaries

| Concern | Owner |
|---|---|
| Context identity, container and application process lifecycle | ORRERY domain runtime / Context |
| PTY allocation, attachment and session coordination | ORRERY terminal integration, subject to Context/runtime contracts |
| VT/terminal protocol interpretation, terminal screen state, glyphs and terminal rendering | Adopted terminal emulator |
| Terminal input/output and terminal capability behaviour | PTY + adopted terminal emulator |
| Native surface lifecycle, focus, placement and Workspace membership | Compositor and presentation system |
| Application function, commands and application state | Terminal application |
| Surrounding desktop chrome and non-terminal controls | Strategic Interface |

The terminal-host boundary MUST expose only the operations required for session creation/attachment, input/output, geometry, focus, lifecycle, capability reporting and error propagation. It MUST NOT expose emulator-internal objects as canonical ORRERY domain entities.

## Consequences

- ORRERY can deliver a coherent family of terminal applications without owning a terminal emulator.
- The same application can run externally or as an ORRERY-managed desktop component.
- Terminal rendering remains independent of React and of the spatial scene graph's semantic identity.
- The native terminal surface participates in ordinary compositor focus, input routing, geometry and Workspace rules.
- A mature upstream emulator becomes a dependency whose lifecycle, API and licensing must be evaluated and tracked.
- Terminal-session reattachment and multi-view behaviour require explicit PTY, resize and input semantics; they are not assumed by this decision.

## Rejected alternatives

- **Build an ORRERY terminal emulator:** rejected as duplicative and outside the project's differentiating scope.
- **Render terminal output with React/OpenTUI inside the Strategic Interface:** rejected because it would conflate terminal emulation with desktop UI rendering and duplicate emulator responsibilities.
- **Require ORRERY-specific support from terminal applications:** rejected because it would destroy external terminal portability.
- **Treat Kitty as an embeddable library without evidence:** rejected; external terminal support and in-process embedding are different integration models.
- **Make Ghostty/libghostty mandatory before a Smithay integration spike:** rejected; it remains a candidate pending evidence.

## Validation gates

Before adopting an embedded backend, demonstrate:
- Build and packaging on the supported Linux target(s), with dependency and licence review.
- A terminal surface rendered through the intended compositor path without a second independent terminal implementation.
- Correct PTY input/output, key handling, focus, resize and terminal cleanup on normal exit, crash and cancellation.
- Correct execution and process attribution when the application runs inside a selected Context.
- Clipboard, selection, scrollback, font/rendering and accessibility behaviour or documented limitations.
- Stable behaviour across Workspace movement and presentation changes.
- No blocking work or terminal rendering in latency-critical compositor paths.
- Headless tests for session/host lifecycle and integration tests against the actual emulator backend.

## References

- [OpenTUI](https://github.com/anomalyco/opentui) — terminal application framework.
- [Ghostty](https://github.com/ghostty-org/ghostty) — terminal emulator and embedded-library candidate.
- [Kitty](https://github.com/kovidgoyal/kitty) — external terminal emulator compatibility target.
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [Terminal Hosting Architecture](../architecture/TERMINAL_HOSTING_ARCHITECTURE.md)
- [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](ADR-0008-presentation-input-and-rendering-clarifications.md)
