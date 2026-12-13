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

The contracts package contains versioned command, query, event, error and snapshot envelope foundations. These types and validators are transport-neutral contract material; they do not authorise a second ORRERY-specific wire protocol. ADR-0001 selects Hyrx as the sole IPC/messaging substrate between separately executing ORRERY-owned components. The existing bespoke UDS client/server is migration evidence only and must not be extended as a production transport.

## Current limitations

The runtime still does not create Contexts, invoke the Dev Container CLI, enforce isolation, persist domain state or provide compositor IPC.


## Workspace domain registry — S004-01

`src/workspaces.ts` now provides an in-memory Node-owned Workspace registry. It enforces one Workspace assignment per managed Window, stable presentation IDs distinct from Workspace/Window IDs, unique native surface-binding identities, and rejects Workspace deletion while assigned Windows remain.

- Workspace creation/removal, Window registration/unregistration and Window moves advance the domain revision.
- A move changes only the Window's Workspace assignment; its Context and opaque surface-binding identity remain unchanged.
- Workspace switching advances a separate navigation revision only. It does not change domain revision, Window assignments, Context membership or process lifecycle.
- **Current boundary:** the registry records the active navigation destination. The scene projection now emits a default Workspace camera view, and SceneSnapshot v2 carries it; the OpenUSD Python evaluation adapter authors and snapshots a durable `UsdGeomCamera`. The Node registry does not own the camera view. Continuous camera interpolation, interruption and live renderer/session-state integration are not implemented. ADR-0019 defines the target semantics.
- Commands carry an expected domain revision and reject stale writes.
- The immutable registry snapshot is a domain projection, not a USD object graph. `createSceneProjectionMutation` maps an accepted `window-moved` domain event to the typed `move-window-workspace` scene mutation. `createSceneProjectionBatch` converts a contiguous retained event batch into ordered scene mutations for Workspace/Window creation, movement and removal, using the OpenUSD scene revision independently from the Node domain revision. A history gap or missing event requires a full snapshot rebuild rather than partial replay. Transport delivery and acknowledgement from the OpenUSD service are not wired yet.

This registry is currently in-memory. Durable Workspace/window state and integration into the runtime service graph belong to later S004/M011 work; no persistence is implied.


The Workspace registry also retains a bounded in-memory event journal (4,096 domain events). `readEvents(afterRevision)` returns events in revision order and explicitly reports a history gap when a consumer's cursor has fallen behind retention. Navigation-only Workspace switches do not enter the domain journal. A consumer encountering a gap must rebuild from the current registry snapshot before resuming incremental projection. The journal is not durable; crash recovery and the production scene-service transport remain future work.


### Workspace-to-scene projection coordinator

`src/scene-projection.ts` provides an acknowledged delivery coordinator over the bounded Workspace event journal and a `SceneMutationPort`. It applies the ordered mutation plan one item at a time and advances the Node domain cursor only after a valid acknowledgement for the expected scene ID and prior USD revision. The Node domain revision and USD scene revision remain independent. A journal gap, explicit scene rejection, malformed acknowledgement or ambiguous transport outcome blocks further incremental delivery until the caller has reconciled authoritative Workspace and USD snapshots and calls `reconcileAfterSnapshot`. `createWorkspaceDomainProjection` builds an immutable domain-only projection from an authoritative registry snapshot. It deliberately omits transforms, visibility, frame mappings and USD layer opinions so reconciliation cannot overwrite spatial state owned by OpenUSD. `UnixSceneMutationPort` implements the port over the existing framed Unix-socket IPC client. The Python OpenUSD evaluation process accepts mutations, domain-projection reconciliation and snapshot queries. This is an end-to-end evaluation path; production service selection, Runtime process supervision and durable recovery remain future work.


The Node-to-Python IPC path is exercised in `spikes/openusd-python/test_node_service.mjs`, not in the ordinary runtime unit suite, because the latter intentionally does not depend on the OpenUSD Python wheel.
