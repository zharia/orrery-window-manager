# Freedesktop Interoperability Architecture

- Status: Approved architectural direction; implementation deferred behind M001.
- Catalogue baseline: [Freedesktop.org Specification Repository](https://specifications.freedesktop.org/) and [Freedesktop.org specifications overview](https://www.freedesktop.org/specifications/).
- Review date: 2026-12-09.

## 1. Objective

ORRERY is a Linux desktop environment and compositor, not merely a Wayland window manager. It must interoperate with the freedesktop.org ecosystem wherever a specification is relevant to a contemporary desktop session.

The target is broad, deliberate interoperability across the compositor, session services, desktop integration and application-facing utilities. Notifications are one example, not a standalone exception.

This is an architectural requirement and roadmap commitment. It does not expand M001 or justify destabilising the working compositor core.

## 2. Implementation principles

1. **Implement at the correct layer.** A compositor protocol belongs in the compositor; a session-scoped D-Bus API belongs in a session service; file metadata and MIME handling belong in desktop integration components or established system libraries.
2. **Prefer established implementations and libraries.** Reuse maintained freedesktop-compatible components where practical. Do not reimplement parsers, D-Bus infrastructure, MIME databases, icon theme resolution or security policy without a concrete reason.
3. **Preserve native interoperability.** Existing GTK, Qt, Electron, browser, XWayland and command-line applications should use their normal interfaces without ORRERY-specific patches.
4. **Separate protocol conformance from presentation.** A service can be protocol-correct while ORRERY supplies its own visual presentation. Conversely, a visual feature does not count as support if the required API is absent.
5. **Treat security-sensitive interfaces as security boundaries.** Secret Service, PolicyKit, D-Bus activation and privileged operations must delegate to established system trust and policy mechanisms; never create a weaker ORRERY-specific substitute.
6. **Track versions and maturity.** Pin the current published stable version where one exists. Drafts are opt-in compatibility targets; obsolete, withdrawn or superseded specifications are not new implementation targets.
7. **Test real clients.** Each supported interface needs protocol/API tests plus at least one representative application or system integration test. Record unsupported capabilities honestly.

## 3. Specification applicability register

The upstream catalogue is not a uniform list of mandatory compositor features. The following register classifies its entries by ORRERY relevance. It is a living inventory, not a claim that any item is already implemented.

### Base system and filesystem conventions

| Specification | ORRERY disposition | Owning layer |
|---|---|---|
| Desktop base directories (basedir / XDG Base Directory) | Required | Session environment, configuration and state |
| Filesystem Hierarchy Standard (FHS) | Required where applicable | Packaging and installation |
| D-Bus | Required | Session bus integration and service activation |

### Files, MIME, application associations and user data

| Specification | ORRERY disposition | Owning layer |
|---|---|---|
| Shared MIME database | Required | File/application integration |
| MIME Applications | Required | Default application resolution |
| File URIs | Required | File opening, drag-and-drop and client integration |
| Trash | Required | File-management integration |
| Thumbnail management | Required where file previews are offered | File-management service |
| Desktop bookmarks | Required where recent/favourite locations are exposed | File/dialog integration |
| Recent Files | Do not implement as a new parallel format; use the superseding bookmark approach | Compatibility only |
| Extended attributes | Follow applicable conventions; not a desktop service in itself | Filesystem integration |
| XBEL | Support where required by interoperable bookmark/import/export workflows | Data interchange |

### Application metadata, menus, themes and launch

| Specification | ORRERY disposition | Owning layer |
|---|---|---|
| Desktop Entry | Required | Application registry and launcher |
| Desktop Menu | Required when presenting application menus | Application registry and launcher |
| Autostart | Required | Session manager |
| Icon Theme | Required | Theme and asset resolver |
| Icon Naming | Required | Theme and asset resolver |
| Sound Theme and Sound Naming | Required when desktop sound events are provided | Session sound service |
| Help System | Required where application help integration is exposed | Desktop integration |
| AppStream | Adopt for software metadata and catalogue integration where a software centre or application catalogue is provided | Application catalogue |
| Intent Apps | Evaluate for application-intent discovery and routing; implement when the upstream contract and ecosystem maturity justify it | Application integration |
| Terminal Intent | Draft; monitor and prototype only if it becomes relevant to terminal discovery | Application integration |

### Session services and D-Bus APIs

| Specification | ORRERY disposition | Owning layer |
|---|---|---|
| Desktop Notifications | Required | Session notification service and compositor-owned presentation |
| MPRIS | Required | Session media-control integration |
| Secret Service | Required integration; use a trusted provider or implement a compatible service backed by secure storage | Credential service |
| PolicyKit | Required integration for privileged actions; never bypass the system authority | Authentication/policy agent integration |
| StatusNotifierItem | Support as ecosystem adoption warrants; currently draft in the upstream catalogue | Session service and panel/status surface |
| System Tray | Provide compatibility where legacy applications require it; prefer StatusNotifierItem for new integrations | X11/session compatibility |
| File Manager D-Bus interface | Required when ORRERY provides file-manager operations or exposes a file-manager service | File-management integration |

### Display, windowing and input

| Specification | ORRERY disposition | Owning layer |
|---|---|---|
| Wayland protocols (wayland-protocols) | Required, prioritised by client ecosystem and desktop use cases | Compositor |
| Window Manager Specification (EWMH/ICCCM) | Required for XWayland interoperability where applicable | XWayland window-management bridge |
| XSettings | Support where needed for GTK/XWayland and legacy application settings | XWayland/session compatibility |
| Clipboard and Clipboard Extensions | Required | Compositor selection/clipboard manager |
| Startup Notification | Required for launch feedback and startup lifecycle integration | Session manager/compositor |
| Cursor Conventions | Required | Compositor and cursor theme resolver |
| Idle Inhibit | Required | Compositor/session power integration |
| Global Shortcuts | Draft; track and implement the mature protocol/API when stable and relevant | Compositor/session service |
| Shortcuts | Draft; monitor; avoid presenting draft status as stable support | Desktop integration |
| XEmbed | Compatibility only where XWayland applications require it | XWayland bridge |
| XDND / Direct Save | Required for applicable X11/XWayland drag-and-drop interoperability; native Wayland drag-and-drop uses Wayland protocols | XWayland bridge |
| X11 clipboard conventions and UTF8_STRING | Compatibility required for XWayland interoperability | XWayland bridge |
| X11 system tray protocol | Legacy compatibility only; do not make it the native architecture | XWayland bridge |

### Data and media interchange

| Specification | ORRERY disposition | Owning layer |
|---|---|---|
| Free Media Player specifications | Support through relevant media-player/application integrations | Application integration |
| OpenRaster | Interoperate through applications and file/MIME integration; no compositor implementation | File/application integration |

### Historical, withdrawn or superseded entries

Do not implement withdrawn or obsolete proposals as new platform contracts. Examples include the retracted desktop color-scheme proposal, superseded Recent Files format, abandoned DesktopCouch/shared-configuration proposals and other historical entries identified as deprecated by upstream. Preserve compatibility only where a concrete application dependency warrants it.

## 4. Wayland protocol policy

The freedesktop.org catalogue points Wayland protocol development to the wayland-protocols project. ORRERY must therefore maintain a separate Wayland protocol inventory rather than treating the freedesktop.org page as an exhaustive Wayland protocol list.

Protocol adoption is based on:
- stable protocol status and version;
- real client demand and toolkit support;
- whether the protocol belongs in the compositor or a separate privileged/session component;
- security and resource implications;
- test coverage and fallback behaviour.

At minimum, evaluate the stable xdg-shell, layer-shell, fractional scaling, viewporter, output-management, screencopy, data-control/primary-selection, text-input, input-method, relative-pointer, pointer-constraints, tablet, idle-inhibit, presentation-time, explicit-sync, colour-management and decoration protocols against the intended desktop feature set. This list is an evaluation queue, not a claim that every protocol is mandatory or already supported.

## 5. Delivery and acceptance

M001 remains the sole active milestone. No broad protocol or desktop-service expansion is to interrupt its remaining acceptance work.

After M001:
1. Create a versioned conformance matrix from this register, including upstream URL/version, maturity, owner, dependency, implementation status and test evidence.
2. Implement foundational environment and D-Bus integration before higher-level services that depend on them.
3. Deliver the desktop integration stack in coherent slices: application metadata/launch, clipboard and drag-and-drop, notifications, themes, media and status integration, file/MIME services, security integration and XWayland compatibility.
4. Test with representative GTK, Qt, Electron, browser and command-line clients on the target hardware.
5. Publish explicit capability declarations and document deliberate exclusions.

Acceptance is per specification and per relevant version: API/protocol behaviour, error handling, lifecycle, security, user-visible behaviour where applicable, and compatibility tests. A specification is not marked supported merely because a dependency exists or a method stub compiles.

## 6. Upstream references

- [Freedesktop.org specification overview](https://www.freedesktop.org/specifications/)
- [Published specification repository and version index](https://specifications.freedesktop.org/)
- [Desktop Notifications 1.3](https://specifications.freedesktop.org/notification/1.3/)
- [Wayland protocols](https://wayland.freedesktop.org/)
- [wayland-protocols repository](https://gitlab.freedesktop.org/wayland/wayland-protocols)

Upstream catalogues change. Review this register at each desktop-integration planning boundary and record the review date and version changes.
