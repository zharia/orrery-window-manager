# Desktop Component Model

**Status:** Accepted architectural direction; implementation remains planned.

## Purpose

ORRERY's desktop may include launchers, panels, docks, dashboards, status indicators and similar facilities. The default strategy is to adopt existing applications/services and integrate them through established Wayland protocols and APIs. ORRERY does not intend to recreate these facilities or require them to be rewritten as ORRERY components.

The native compositor is implemented with Rust and Smithay. Smithay supplies the compositor foundation; ORRERY implements only the additional spatial-desktop policy and integration it needs. Prefer established Wayland protocols over bespoke component protocols.

## Ownership

| Responsibility | Owner |
|---|---|
| Native client/surface tracking and compositor lifecycle | Rust/Smithay compositor |
| Native placement, geometry, visibility, stacking, focus and input routing | Rust/Smithay compositor |
| Canonical domain state and privileged/domain operations | Node/TypeScript semantic runtime |
| Application-facing service invocation and event transport | Hyrx |
| Client-side rendering and component interaction | Adopted client's own toolkit/framework |
| ORRERY-specific graphical interfaces | React/TypeScript where appropriate |
| ORRERY-authored terminal interfaces | OpenTUI |

The compositor is authoritative for native desktop presentation. The semantic runtime remains authoritative for domain identity and business state. Hyrx is the standard application-facing service boundary for ORRERY-integrated applications and components.

## Component presentation contract

A desktop-integrated surface is normally an existing Wayland client using a standard protocol understood by the compositor. The compositor tracks native client surfaces and applies placement, geometry, visibility, stacking, output/Workspace policy and focus/input arbitration.

A component does not receive compositor internals or authority merely because it is integrated. It requests ORRERY domain operations through versioned Hyrx contracts. Requests affecting native presentation are authorised by the service layer and delivered to the compositor as bounded asynchronous commands. The compositor reports native facts; it does not accept semantic identity or lifecycle claims from an untrusted UI.

Additional ORRERY-specific component identity or policy is introduced only where standard client roles and protocols cannot express a required behaviour.

## Relationship to applications and Workspaces

Workspace remains the spatial presentation/navigation domain for ordinary application windows. Desktop components may have compositor-defined scope/visibility rules, such as output-wide or Workspace-associated presentation. These rules must be explicit.

Components do not own Contexts, container lifecycle or application process attribution. They use Hyrx for ORRERY-specific services and retain standard Wayland protocols for native surface interaction.

## Relationship to React and OpenTUI

React + TypeScript is an implementation framework for ORRERY-specific graphical content. OpenTUI is the framework for ORRERY-authored terminal applications. Neither framework owns native surface lifecycle, placement, focus or compositor authority.

## Messaging

ORRERY-integrated components MUST use Hyrx for ORRERY service access, commands, queries and asynchronous domain events. Hyrx is not a replacement for Wayland: Wayland continues to handle native surfaces, buffers, input and window-system protocols. Ordinary third-party Wayland clients are not required to implement Hyrx and remain usable without it.

Hyrx requests that require compositor action pass through an authorised adapter and bounded command queue. Rendering, frame scheduling, input dispatch and DRM/KMS processing MUST NOT block on Hyrx, Node, database access or container operations.

## Security and failure boundaries

- Hyrx endpoints authenticate the connecting application/process and establish its Context/session identity where available.
- Service authorisation is enforced by the service owner; UI visibility or client-side filtering is not authorisation.
- Container applications receive only the Hyrx endpoint and service scope explicitly granted to their Context.
- Shared-memory transport MUST define ownership, bounds, lifetime, synchronisation, backpressure and crash cleanup; it is not an implicit privilege grant.
- A component cannot forge compositor facts, process membership or another application's identity.
- Hyrx disconnection degrades ORRERY-specific integration but does not compromise compositor integrity or ordinary Wayland operation.
- Component failure/disconnection must not require restarting the compositor or unrelated services.

## Integration-first rules

1. Adopt existing applications/services when they meet the requirement.
2. Prefer established Wayland protocols or Linux desktop APIs for native desktop interoperability.
3. Use Hyrx for ORRERY-specific service integration.
4. Integrate existing libraries/frameworks behind narrow adapters.
5. Build an ORRERY-specific replacement only for a documented gap.

## Non-goals

- Replacing Wayland protocols with Hyrx.
- Requiring Hyrx for arbitrary third-party Wayland applications.
- Granting arbitrary compositor internals to component clients.
- Routing frame, input or rendering hot paths through Hyrx.
- Treating Hyrx messages as canonical state or durable storage.
- Making every desktop component a separate process or canonical domain entity.

## First-party graphical application stack

**Preferred direction:** TypeScript + React DOM, using standard HTML, CSS, SVG and browser APIs. ORRERY-authored graphical applications run as ordinary Wayland clients hosted by the system browser runtime (for example, an installed Chromium- or Firefox-based browser environment). This is an application technology choice, not a compositor dependency.

The default deployment should reuse the system browser installation rather than bundle a separate browser engine with every ORRERY application. The exact launcher, profile/process reuse, application isolation, permissions, kiosk/window mode, GPU acceleration and lifecycle integration are implementation details to validate after the Working Core MVP. Do not assume that a browser runtime can be embedded or shared across processes without measuring its actual process and resource model.

### Rendering and authority boundaries

- React owns application UI state and DOM rendering only.
- The browser engine owns DOM, CSS layout, web APIs and browser-side rendering.
- Wayland owns the client/server protocol boundary and native surface transport.
- Smithay/ORRERY owns native surface lifecycle, geometry, placement, stacking, focus, input routing, output membership and presentation.
- Node/TypeScript owns canonical ORRERY domain state and privileged operations; application access is through versioned, authorised service contracts when those services are implemented.
- Hyrx is an optional ORRERY service-integration transport for ORRERY-aware applications, not a requirement for ordinary web content or third-party Wayland clients.

A React application must not infer compositor facts from its own DOM state or claim authority over native windows. Native presentation requests cross an explicit authorised interface. Rendering, input and DRM/KMS hot paths never synchronously depend on browser JavaScript, Node, Hyrx, persistence or container operations.

### Browser runtime and dependency policy

The preferred default is the system browser runtime as an ordinary Wayland client. This avoids imposing WebKitGTK through a Dioxus Desktop/Wry stack and avoids shipping a full Chromium runtime separately with every application. It does **not** eliminate the browser-engine dependency: a supported browser must be installed and available in the user session.

Do not adopt Electron as the default merely to obtain a desktop window. Electron commonly distributes its own Chromium runtime and therefore carries a materially larger per-application packaging/resource cost. It remains an exception where a concrete requirement justifies its deployment model.

The browser choice is not fixed to WebKit. Chromium- and Firefox-based runtimes may be used subject to compatibility, GPU, Wayland, accessibility, security and resource validation. ORRERY must not couple compositor correctness to browser-specific APIs.

### Framework alternatives

- **Dioxus Desktop:** not selected as the default because its desktop renderer uses a system WebView and introduces a WebView runtime dependency while reducing direct reuse of the standard React/DOM component ecosystem.
- **React Native:** not selected as the Linux desktop foundation. React Native is not equivalent to React DOM; it uses native component primitives and does not directly host arbitrary DOM/CSS components. Linux desktop implementations are not yet a sufficiently mature, standard platform for this project's critical path.
- **React Native Linux / Skia-based implementations:** may be revisited as a future native-rendering experiment if removing the browser engine becomes a demonstrated requirement. They must not become a dependency of the Working Core MVP.
- **Native Rust rendering:** remains available for specialised high-performance or spatial presentation components. It does not require replacing React DOM as the application UI stack.

### Delivery gate

No React application host, browser integration, launcher, strategic interface or browser-specific compositor protocol is part of M001. After the Working Core MVP is accepted on target hardware, define a bounded application-host proof: launch one minimal React DOM application as an ordinary Wayland client, validate input/focus/close and process lifecycle, measure startup and resident memory, verify GPU acceleration and accessibility, and test browser-runtime availability and failure behaviour. Promote the host only on demonstrated end-to-end results.

## Implementation status

This document records accepted architecture, not completed protocol or runtime implementation. Hyrx transport, identity, authorisation, service contracts and compositor adapters require implementation and conformance tests.

## Ontology

The canonical term for a desktop component is a presentation role, not a universal domain entity. Native Wayland surfaces, managed Windows and desktop-component roles remain distinct. See [ORRERY Ontology](../ontology/ORRERY_ONTOLOGY.md) and the [machine-readable registry](../../packages/ontology/ontology.json).

## Related documents

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Messaging Architecture](MESSAGING_ARCHITECTURE.md)
- [Context Execution Model](CONTEXT_EXECUTION_MODEL.md)
- [Integration and Reuse Review](INTEGRATION_REUSE_REVIEW.md)
- [System Specification](SYSTEM_SPECIFICATION.md)
- [ADR-0014: Hyrx Standard Application Messaging](../decisions/ADR-0014-hyrx-standard-application-messaging.md)
