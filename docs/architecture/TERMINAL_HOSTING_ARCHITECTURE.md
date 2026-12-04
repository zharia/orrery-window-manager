# Terminal Hosting Architecture

**Status:** Normative architectural direction; embedded backend is not yet selected  
**Related decision:** [ADR-0010](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)

## 1. Purpose

ORRERY provides terminal applications as a portable application form and makes those applications available both in ordinary external terminal emulators and as native terminal surfaces within the ORRERY desktop.

ORRERY does not build a terminal emulator. It adopts an existing implementation and provides the integration required to make terminal sessions participate in Context execution and Workspace presentation.

## 2. Governing principles

- Reuse an existing, maintained terminal emulator. Do not create an ORRERY VT parser, terminal screen model, glyph renderer or terminal graphics implementation.
- Treat terminal applications as ordinary PTY-based applications.
- OpenTUI is the preferred framework for ORRERY-authored TypeScript terminal applications. It is not the Strategic Interface renderer, the compositor UI toolkit or the spatial presentation engine.
- Keep external terminal use a first-class supported mode. Ghostty, Kitty and other compatible terminal emulators may host the same applications outside ORRERY.
- Provide an ORRERY-managed native terminal surface for embedded use in Workspaces, management panels, configuration interfaces and desktop components.
- Keep terminal-emulator implementation details behind an ORRERY-owned adapter.
- Do not make terminal applications depend on ORRERY-specific protocols for their core functionality.

## 3. Three independent concerns

### Terminal application

The application owns its purpose, domain operations, application state and user interaction model. An OpenTUI application uses ordinary terminal input/output and should run in any terminal that satisfies its declared capability requirements.

ORRERY management applications MUST call versioned domain commands/services for privileged operations. They MUST NOT treat shell commands, terminal escape sequences or direct database access as the internal management API.

### Terminal emulator and host

The adopted emulator owns terminal protocol interpretation, terminal screen state, text/glyph rendering, terminal input semantics, scrollback and supported terminal graphics/selection behaviour.

An external emulator runs as an ordinary Wayland client or in another terminal environment. An embedded backend exposes equivalent terminal functionality through an upstream-supported embedding interface or other maintained integration mechanism.

The ORRERY adapter MUST NOT reimplement terminal-emulator functionality to compensate for a missing backend feature. Backend limitations must be surfaced explicitly.

### ORRERY desktop

ORRERY owns the native desktop surface, compositor integration, keyboard focus, placement, Workspace assignment, visibility and interaction with the rest of the desktop.

The terminal surface is not a React component and is not part of the canonical semantic graph. It is a native presentation surface with an explicit association to its terminal session and, where applicable, the Context-owned process/ApplicationInstance.

React may provide surrounding controls, labels, toolbars, status, configuration forms or panel chrome. Terminal cells and terminal rendering remain the responsibility of the adopted emulator.

## 4. Ownership model

| Concern | Canonical owner |
|---|---|
| Context identity, container and process lifecycle | Context / domain runtime |
| LaunchAttempt and confirmed ApplicationInstance | Domain runtime |
| PTY allocation and terminal-session coordination | ORRERY terminal integration |
| Terminal protocol state and terminal rendering | Adopted terminal emulator |
| Native surface, focus, input routing and Workspace placement | Compositor / presentation system |
| Application behaviour and application-specific state | Terminal application |
| Surrounding graphical desktop controls | Strategic Interface |

A terminal session is a runtime integration resource, not a new canonical domain authority over Contexts or Workspaces. Its lifecycle and process association must be reconciled with the Context runtime. A terminal emulator must not silently move a process between Contexts or weaken Context isolation.

## 5. Execution and presentation flows

### External terminal

1. User launches an ORRERY terminal application in an external terminal emulator.
2. The application communicates through the PTY and ordinary terminal I/O.
3. If launched through ORRERY into a Context, the runtime verifies process membership and records the normal LaunchAttempt/ApplicationInstance lifecycle.
4. The external terminal appears to ORRERY as a normal Wayland client window where applicable.

### ORRERY-managed terminal surface

1. User requests a terminal application or shell in a selected Context.
2. Runtime resolves the launch target and Context policy; the Context owns the resulting process lifecycle.
3. Terminal integration creates or attaches a PTY-facing terminal session using the selected emulator backend.
4. The emulator renders the terminal session through the supported native integration path.
5. The compositor presents the terminal as a native surface. Workspace policy controls placement, geometry and visibility.
6. The application remains independent of whether it is hosted externally or inside ORRERY.

Moving the surface between Workspaces changes presentation assignment only. It does not change Context membership or restart the process.

## 6. Terminal host boundary

The ORRERY-owned adapter should expose a narrow contract for:
- Creating, attaching to and detaching from terminal sessions.
- PTY input/output and process/session status.
- Terminal geometry and resize notifications.
- Keyboard input, focus transitions and terminal capability negotiation.
- Rendering-surface creation, presentation and teardown.
- Clipboard/selection integration where supported.
- Backend capability discovery and explicit unsupported-feature reporting.
- Cancellation, crash handling and deterministic cleanup.

The contract should be expressed in ORRERY-owned types. Do not leak Ghostty, Kitty, Zig, C, GPU renderer or emulator-internal types into domain packages or public domain contracts.

Do not assume an embedded emulator library automatically produces a Wayland surface. The selected integration path must be proven: it may involve an upstream embedding library integrated with the compositor's rendering path, or an upstream terminal client managed as a normal Wayland surface. ORRERY must not invent a second terminal renderer.

## 7. Geometry, resize and multi-view

A PTY-backed terminal has one effective rows/columns geometry at a time. The terminal host must receive coherent resize events and report the resulting geometry.

Initial implementation should support one interactive presentation attachment per terminal session. This avoids ambiguous keyboard focus and competing resize requests. Multi-view attachment is deferred until ORRERY defines:
- Which view owns or negotiates PTY dimensions.
- How input focus is arbitrated.
- Whether read-only mirrors are supported.
- How scrollback and selection state are shared.
- What happens when a view disappears or changes Workspace.

Workspace movement is not a second attachment and must not restart the session.

## 8. Security and lifecycle

- Context remains the execution and isolation boundary. A terminal surface is not a security boundary.
- The PTY and terminal integration must not grant broader host access than the Context policy permits.
- Administrative applications use authenticated, versioned ORRERY service contracts for privileged operations.
- A terminal shell is an explicit user-facing facility, not an internal privileged RPC mechanism.
- Host/emulator crash, UI restart, compositor restart and Context stop must have defined session outcomes.
- Emulator resources and terminal state must be released deterministically; terminal cleanup must restore external terminal state where applicable.
- The compositor must not block on Node, container operations, terminal parsing or renderer work.

## 9. Backend evaluation

Ghostty/libghostty is the initial candidate for embedded terminal functionality. It is not a mandatory dependency until a feasibility spike validates:
- Upstream embedding API maturity and support expectations.
- Licence and redistribution implications.
- Zig/C ABI and build/packaging integration.
- Rendering and GPU resource interoperability with the Smithay/compositor design.
- Input, focus, clipboard, selection, resize, accessibility and terminal capability coverage.
- Process/PTY lifecycle, cancellation, crash recovery and resource cleanup.
- Performance, memory and startup cost on supported Linux systems.

Kitty is an external terminal-host compatibility target. Do not assume its executable or protocol makes it an in-process embeddable terminal library.

If libghostty is unsuitable, evaluate other maintained upstream-supported embedding mechanisms or manage an upstream terminal emulator as an ordinary Wayland client. Do not fork or reimplement terminal emulation as the default response.

## 10. OpenTUI application framework

OpenTUI is intended for ORRERY-authored terminal applications such as:
- Context Manager.
- System Administration.
- Process and Application Manager.
- Operations Console.
- Workspace Manager.

These are independently launchable applications, not merely tabs in one monolithic administrative UI. They share domain contracts and services, not necessarily presentation state.

The Strategic Interface remains a separate React/TypeScript graphical client. OpenTUI React is a terminal renderer and is not interchangeable with React DOM or browser component libraries. Domain types, validation, command contracts and business logic may be shared; renderer-specific components are not.

## 11. Failure behaviour

- External terminal unavailable: report launch failure; do not silently substitute a different execution target.
- Embedded backend unavailable: allow external-terminal use where configured; do not claim embedded support.
- Backend feature unsupported: report capability limitation; do not silently implement a private approximation.
- Terminal host exits: apply explicit detach/terminate policy; do not infer that Context should stop.
- Context stops: terminate or detach its terminal sessions according to declared lifecycle policy, and reconcile process membership.
- Terminal UI exits: runtime and compositor continue; terminal session follows its explicit persistence/termination policy.
- Terminal integration unavailable: normal non-terminal desktop functionality remains operational.

## 12. Related documents

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Context Execution Model](CONTEXT_EXECUTION_MODEL.md)
- [Presentation Engine](PRESENTATION_ENGINE.md)
- [Contextual Interaction Engine](CONTEXTUAL_INTERACTION_ENGINE.md)
- [ADR-0010: Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)
- [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](../decisions/ADR-0008-presentation-input-and-rendering-clarifications.md)
