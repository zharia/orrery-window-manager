# M006 — Strategic Interface and Desktop Integration

- Status: Planned
- Dependencies: M001, M002, M003, M004, M008
- Objective: Deliver the first usable ORRERY desktop interface and a coherent, broadly interoperable freedesktop.org desktop session.
- Sprint count: 5

Detailed sprint goals, work items and exit criteria: [Canonical M006 plan](../DELIVERY_PLAN.md#m006--strategic-interface-and-desktop-integration).

Scope: optional React client UI; revisioned renderer-neutral presentation; 2D-first/optional 3D; contextual commands; semantic launcher/gesture adapters; adopted terminal emulator and PTY integration; application metadata/menus/autostart, notifications, MPRIS, Secret Service and PolicyKit integration, status integration, clipboard, startup feedback, themes, MIME/application associations, file URIs, bookmarks, thumbnails, trash and applicable XWayland compatibility. The complete applicability matrix, maturity policy, correct-layer ownership and acceptance requirements are defined in [Freedesktop Interoperability Architecture](../../docs/architecture/FREEDESKTOP_INTEROPERABILITY.md).

Non-goals: React as compositor component model; in-house terminal emulator; replacement of conventional desktop utilities where integration suffices; implementing withdrawn, superseded or irrelevant specifications as new platform contracts. M001 remains the only active milestone; this scope is deferred until its acceptance gate passes.
