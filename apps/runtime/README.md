# Information Environment Runtime

Node.js LTS / TypeScript process composition root. This application wires domain packages, exposes the versioned runtime protocol, manages lifecycle and observability, and owns the database connection. It does not implement Wayland, DRM/KMS, input dispatch or frame presentation.

The runtime owns canonical domain state while running. Keep business/domain logic in packages, not in this composition root. See docs/architecture/ARCHITECTURE.md.

**Bootstrap status:** The current entrypoint demonstrates only deterministic start/stop. It does not create Contexts, invoke the Dev Container CLI, enforce isolation, persist domain state or provide IPC.
