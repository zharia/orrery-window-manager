# Information Environment Runtime

Node.js LTS / TypeScript process composition root. This application wires domain packages, exposes the versioned runtime protocol, manages lifecycle and observability, and owns the database connection. It does not implement Wayland, DRM/KMS, input dispatch or frame presentation.

The runtime owns canonical domain state while running. Keep business/domain logic in packages, not in this composition root. See docs/architecture/ARCHITECTURE.md.

## Runtime lifecycle

- `Runtime` composes explicitly supplied services and starts them in declaration order.
- Shutdown runs in reverse order. Concurrent start/stop requests are serialised.
- An immutable in-process health snapshot exposes lifecycle state, service count, active services and services requiring cleanup retry.
- Startup failure triggers reverse-order rollback, including cleanup of the service whose startup failed.
- Failed cleanup remains tracked and can be retried; shutdown attempts every active service before reporting aggregate failure.
- A service's `stop()` implementation must therefore tolerate cleanup after partial startup and be safe to retry.
- Structured JSON logs are emitted through the logger abstraction. `ORRERY_LOG_LEVEL` accepts `debug`, `info`, `warn` or `error`; exception messages are not emitted by default.

The current composition root intentionally registers no domain services. The lifecycle coordinator and protocol contracts are foundations, not evidence of a complete service graph.

## Protocol contracts

The contracts package defines versioned command, query, event, error and snapshot envelope variants. The common guard validates protocol version, message/correlation identity, sequence number and discriminant-specific fields. Payload schemas remain specific to the named command/query/event and are not implied by this envelope guard.

## Current limitations

The runtime still does not create Contexts, invoke the Dev Container CLI, enforce isolation, persist domain state or provide compositor IPC.
