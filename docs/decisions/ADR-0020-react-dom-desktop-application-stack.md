# ADR-0020: React DOM as the First-Party Desktop Application Stack

- **Status:** Accepted
- **Date:** 2026-12-08
- **Decision owners:** ORRERY project
- **Scope:** ORRERY-authored graphical applications; not the compositor renderer or arbitrary third-party applications

## Context

ORRERY needs first-party graphical applications such as a launcher, settings interface, Context manager and Workspace controls. The project already uses TypeScript and React, and its integration-first architecture treats graphical applications as independent Wayland clients rather than compositor-owned widgets.

Dioxus Desktop was considered because it offers a Rust-oriented component model. Its desktop path uses a system WebView, however, which introduces a WebView runtime dependency while providing less direct reuse of the existing React DOM ecosystem. React Native was also considered, but it is not React DOM: it uses native component primitives, and a mature, standard Linux/Wayland desktop target is not available as a dependable production foundation.

The project does not require every application to bundle its own browser engine. A system browser can host standard web applications as ordinary Wayland clients, keeping the browser runtime outside the compositor and allowing the project to reuse standard web technologies directly.

## Decision

Adopt **TypeScript + React DOM** as the preferred stack for ORRERY-authored graphical applications.

Applications use standard HTML, CSS, SVG and browser APIs. They run as ordinary Wayland clients hosted by a system browser runtime. The default packaging strategy reuses the user's installed browser rather than bundling a separate browser engine with each application.

This decision is deliberately limited to first-party application UI. It does not make React mandatory for third-party desktop applications, nor does it make the browser engine part of the compositor.

## Authority boundaries

| Concern | Authority |
|---|---|
| Application component tree, local UI state and DOM | React application |
| HTML/CSS layout, browser APIs and browser-side rendering | System browser runtime |
| Client/server surface protocol and buffer transport | Wayland |
| Native surface lifecycle, geometry, placement, stacking, focus, input and output presentation | Rust/Smithay compositor |
| Canonical ORRERY domain state and privileged operations | Node/TypeScript runtime |
| ORRERY-specific service invocation and events | Versioned authorised service contracts; Hyrx where appropriate |

React applications MUST NOT claim native window authority or infer compositor state from their DOM. Any ORRERY-specific privileged operation crosses an explicit authorised service boundary. Compositor frame scheduling, input dispatch and DRM/KMS paths MUST NOT synchronously depend on browser JavaScript, Node, Hyrx, persistence or container operations.

## Runtime and packaging constraints

- The browser runtime is a user-session dependency, not a compositor dependency.
- Chromium- and Firefox-based runtimes may be evaluated; do not mandate WebKitGTK.
- Reuse a system browser installation by default. Do not package a separate Chromium/WebKit engine per application without a concrete, measured requirement.
- Electron is an exception, not the default; its bundled Chromium deployment model carries additional packaging and resource cost.
- Validate browser process reuse/isolation, profile ownership, application lifecycle, GPU acceleration, accessibility, input/focus, security permissions and failure handling before selecting a concrete host mechanism.
- A browser-host failure must not compromise compositor operation or unrelated Wayland clients.

## Alternatives considered

### Dioxus Desktop

Not selected as the default. Its desktop renderer uses a system WebView, so it does not eliminate the browser-engine/runtime dependency. It also does not provide the same direct reuse of existing React DOM components and web tooling.

### React Native

Not selected as the Linux desktop application foundation. React Native uses native component primitives rather than the browser DOM; ordinary React DOM components and CSS cannot be assumed to work unchanged. Linux desktop support is not sufficiently standard and mature for a foundational dependency.

### React Native Linux / Skia

Potential future experiment only. A direct Wayland/Skia implementation could eventually reduce reliance on a browser engine, but its maturity, API coverage, accessibility, tooling, GPU integration and maintenance burden must be demonstrated before adoption.

### Native Rust UI/rendering

Retained for specialised native or spatial rendering where measurements justify it. It is not a reason to replace React DOM for ordinary application interfaces.

## Delivery and acceptance

This decision MUST NOT add work to M001 or delay the Working Core MVP.

After M001 passes target-hardware acceptance, a bounded proof may:

1. Launch one minimal React DOM application as an ordinary Wayland client.
2. Verify actual input, focus, resize/move/close and clean process lifecycle.
3. Measure cold startup, steady-state memory, CPU/GPU use and frame responsiveness.
4. Validate browser availability, GPU acceleration, accessibility, security permissions and failure isolation.
5. Demonstrate that the compositor remains operational if the application or browser process exits.

Only after this proof should the project select a concrete browser-hosting/launcher mechanism and schedule broader first-party application work under M006.

## Consequences

**Positive**
- Preserves standard TypeScript, React DOM, HTML, CSS, SVG and browser APIs.
- Reuses the existing web ecosystem and first-party React expertise.
- Keeps the compositor independent of browser engines and UI frameworks.
- Avoids introducing a second component model without a demonstrated benefit.
- Allows native rendering experiments to proceed independently.

**Costs and limitations**
- A browser engine remains a runtime dependency for graphical web applications.
- Browser process and memory overhead must be measured on target hardware.
- Application hosting, lifecycle, profile isolation, security and system-browser discovery still require implementation.
- DOM-based interfaces are not the chosen substrate for the spatial scene renderer or volumetric presentation.

## References

- [Desktop Component Model](../architecture/DESKTOP_COMPONENT_MODEL.md)
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [Working Core MVP](../../project/WORKING_CORE_MVP.md)
- [Delivery Plan](../../project/DELIVERY_PLAN.md)
- [Dioxus](https://github.com/DioxusLabs/dioxus)
- [React Native](https://reactnative.dev/)
