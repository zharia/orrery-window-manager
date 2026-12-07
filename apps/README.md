# Applications

Deployable process entrypoints live here. The runtime, graphical Strategic Interface and terminal applications are separate execution concerns. Application packages compose reusable modules; they do not redefine canonical domain semantics.

## Terminal applications

ORRERY-authored terminal applications SHOULD use OpenTUI with TypeScript where its capabilities fit. They are ordinary PTY-based applications, not compositor plugins and not privileged shell scripts. The same application must run in an external terminal emulator or in an ORRERY-managed terminal surface.

Terminal applications invoke versioned ORRERY domain commands/services for management operations. They do not access the canonical database directly or use shell text as an internal privileged API. Terminal emulation is provided by an adopted upstream emulator; ORRERY does not implement its own.

See [Terminal Hosting Architecture](../docs/architecture/TERMINAL_HOSTING_ARCHITECTURE.md) and [ADR-0010](../docs/decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md).
