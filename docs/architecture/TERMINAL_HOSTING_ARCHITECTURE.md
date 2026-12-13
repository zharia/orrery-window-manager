# Terminal Hosting Architecture

**Status:** Normative architectural direction; embedded backend is not yet selected  
**Related decision:** [ADR-0010](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)

## 1. Purpose

ORRERY provides terminal applications as a portable application form and makes those applications available both in ordinary external terminal emulators and as native terminal surfaces within the ORRERY desktop.

ORRERY does not build a terminal emulator. It adopts an existing implementation and provides the integration required to make terminal sessions participate in Context execution and Workspace presentation.

## 2. Governing principles

- Reuse an existing, maintained terminal emulator.
- Treat terminal applications as ordinary PTY-based applications.
- OpenTUI is the preferred framework for ORRERY-authored TypeScript terminal applications, not the Strategic Interface or compositor UI toolkit.
- Keep external terminal use a first-class supported mode.
- ORRERY-integrated terminal applications use Hyrx for ORRERY service access; ordinary portable terminal applications retain their independence.
- Provide an ORRERY-managed native terminal surface through an adopted emulator backend.
- Do not make core terminal interaction depend on ORRERY-specific protocols.

## 3. Three independent concerns

### Terminal application

The application owns its purpose, domain operations, application state and interaction model. An OpenTUI application uses ordinary terminal input/output and should run in any terminal satisfying its declared terminal capabilities.

An ORRERY-integrated application MUST use Hyrx for ORRERY-specific service commands, queries and events. It MUST NOT treat shell commands, terminal escape sequences or direct database access as the management API. Core terminal functionality remains ordinary PTY/terminal I/O and does not require Hyrx.

### Terminal emulator and host

The adopted emulator owns terminal protocol interpretation, screen state, text/glyph rendering, input semantics, scrollback and terminal graphics. An external emulator runs as an ordinary Wayland client or in another terminal environment.

### ORRERY desktop

ORRERY owns native surface, focus, placement, Workspace assignment and terminal-session coordination. Terminal cells and glyph rendering remain the emulator's responsibility.

## 4. Ownership model

| Concern | Canonical owner |
|---|---|
| Context identity, container and process lifecycle | Context / domain runtime |
| LaunchAttempt and confirmed ApplicationInstance | Domain runtime |
| PTY allocation and terminal-session coordination | ORRERY terminal integration |
| Terminal protocol state and rendering | Adopted terminal emulator |
| Native surface, focus, input routing and Workspace placement | Compositor / presentation system |
| Application behaviour and application-specific state | Terminal application |
| ORRERY service access | Hyrx client contract |

## 5. Execution and presentation

Applications may run in an external terminal or an ORRERY-managed native terminal surface. If launched into a Context, runtime verifies process membership and records LaunchAttempt/ApplicationInstance state. The terminal remains a presentation attachment; moving it between Workspaces does not migrate its process or change Context membership.

## 6. Terminal host boundary

The adapter supports session creation/attachment/detachment, PTY I/O, geometry/resize, focus, rendering-surface lifecycle, clipboard/selection where supported, capability discovery, cancellation and cleanup. Its contracts use ORRERY-owned types and do not leak emulator internals.

## 7. Geometry and multi-view

A PTY-backed terminal has one effective rows/columns geometry at a time. Initial implementation supports one interactive presentation attachment per session. Multi-view requires explicit dimension negotiation, input focus and read-only mirror semantics.

## 8. Security and lifecycle

- Context remains the execution and isolation boundary.
- Terminal integration does not grant broader host access than Context policy permits.
- Hyrx service access is separately scoped and authorised; possessing a terminal session is not service authority.
- A terminal shell is an explicit user facility, not an internal privileged RPC mechanism.
- Emulator/UI/compositor failure and Context stop have defined, independent lifecycle outcomes.
- The compositor never blocks on Node, Hyrx, container operations or terminal parsing.

## 9. OpenTUI application framework

OpenTUI is intended for ORRERY-authored terminal applications such as Context Manager, System Administration, Process and Application Manager, Operations Console, Workspace Manager and Settings. These are independently launchable applications sharing typed Hyrx contracts and common presentation packages, not necessarily presentation state.

The Strategic Interface remains a separate React/TypeScript graphical client. OpenTUI React is a terminal renderer, not React DOM. Domain types and service contracts may be shared; renderer-specific components are not.

## 10. Failure behaviour

- External terminal unavailable: report launch failure; do not silently change execution target.
- Embedded backend unavailable: allow configured external-terminal use; do not claim embedded support.
- Hyrx unavailable: ordinary terminal interaction continues, while ORRERY-specific operations fail explicitly and retry/reconnect according to contract.
- Context stops: apply declared terminal-session policy and reconcile process membership.
- Terminal UI exits: session follows explicit persistence/termination policy.
- Terminal integration unavailable: ordinary desktop functionality remains operational.

## 11. Visual integration

The terminal is a first-class desktop surface and a central part of ORRERY's visual identity, but its content remains the adopted emulator's responsibility. The shared design system may provide palette values, typography preferences where supported, cursor/selection colours and surrounding surface/focus treatment. The terminal grid and glyphs remain crisp, aligned and rectangular; do not curve, extrude or perspective-distort terminal text. Theme changes must not alter terminal protocol behaviour or semantic status meaning.

Kitty is currently launched as an ordinary Wayland client in M001; it is not embedded. A Kitty configuration exporter is the initial way to align its appearance with ORRERY. M006 S006-05 may evaluate libghostty behind the replaceable host boundary, but no embedded backend is selected by this document. See [Art Direction](../design/ART_DIRECTION.md).

## 12. Related documents

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Context Execution Model](CONTEXT_EXECUTION_MODEL.md)
- [Messaging Architecture](MESSAGING_ARCHITECTURE.md)
- [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md)
- [ADR-0010: Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)
- [ADR-0014: Hyrx Standard Application Messaging](../decisions/ADR-0014-hyrx-standard-application-messaging.md)
