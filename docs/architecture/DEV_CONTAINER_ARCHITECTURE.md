# Dev Container Architecture

**Status:** Foundational architectural reference  
**Scope:** Declarative development environments, Context construction and lifecycle, compatibility boundaries.

## 1. Decision

Dev Container architecture is a foundational design reference for ORRERY. It informs the user-facing and declarative model for creating reproducible development environments. It is not merely an optional inspiration for environment variables.

A Context owns a containerised execution environment. An Environment is the declarative specification used to construct and configure that environment. This separation is deliberate: Context identity and lifecycle remain stable while the container can be rebuilt or replaced from a versioned specification.

ORRERY does not currently promise full Dev Container specification compatibility. Docker and OCI are not mandatory domain dependencies. Runtime and specification adapters remain implementation choices.

## 2. Concepts to adopt

The Environment model MUST account for the following Dev Container concepts, whether directly compatible or mapped into an ORRERY-native schema:

| Dev Container concept | ORRERY responsibility |
|---|---|
| Image / Dockerfile / build configuration | Select or construct the Context root filesystem and toolchain |
| `workspaceFolder` / workspace mount | Define the project directory visible inside the Context and its persistence |
| `mounts` | Explicit host/volume-to-container mappings, access mode and lifecycle |
| `remoteUser` / container user | Define user identity and rootless/user-namespace mapping |
| `containerEnv` / `remoteEnv` | Define container-level and application/session environment |
| Features | Reusable, versioned provisioning units with supply-chain controls |
| Lifecycle scripts | Explicit create/start/update/post-start operations with timeout and failure semantics |
| `forwardPorts` / `portsAttributes` | Explicit port exposure, forwarding, binding and lifetime policy |
| `runArgs` / security options | Map supported runtime policy through a validated adapter; reject unsafe/unknown settings |
| Rebuild/reopen | Recreate container execution state while preserving explicitly persistent Context data |
| Dev Container metadata | Preserve provenance, source revision and reproducibility inputs |

The schema must distinguish build-time inputs, container-creation policy, runtime environment and host-integration requests. These are not interchangeable.

## 3. Context and Environment lifecycle

1. User creates or selects a persistent Context.
2. Context references a versioned Environment.
3. ORRERY validates schema, sources, feature versions, mounts, secrets and host/runtime capabilities.
4. ORRERY resolves an immutable build/create specification.
5. Container image/rootfs is prepared reproducibly.
6. Container is created with required isolation and explicit host integrations.
7. Workspace/project data is mounted according to declared persistence and access policy.
8. Context-local services and lifecycle operations execute under bounded policy.
9. Applications are launched inside the running Context container.
10. Rebuild/recreate produces a new container instance while retaining Context identity and designated persistent data.

Invalid or unsupported required configuration fails before launch. Unsupported fields must never be silently ignored.

## 4. Persistence model

Distinguish:
- Immutable or content-addressed image/build layers.
- Disposable container writable layer.
- Persistent project/workspace data.
- Optional persistent Context home/configuration/state.
- Secrets and credentials, managed separately.

Rebuild MUST NOT silently destroy data declared persistent. Context deletion must make the data-retention/destruction choice explicit. Host paths are never mounted implicitly; writable mounts require explicit user-authorised configuration.

## 5. Lifecycle and features

Lifecycle operations and reusable provisioning/features belong in the architectural model. Initial implementation may stage their delivery, but should preserve the schema and lifecycle boundaries needed to add them without redesigning Context.

Each operation needs:
- A defined lifecycle phase.
- Explicit execution identity and working directory.
- Bounded timeout and cancellation.
- Idempotence/retry semantics or an explicit non-idempotent declaration.
- Output capture with secret redaction.
- Failure policy: required/fatal or optional/degraded.
- Provenance and version pinning.

Feature installation is a supply-chain boundary. Pin versions/digests where possible, validate sources and avoid executing arbitrary remote scripts with ambient host authority.

## 6. Runtime architecture

The container runtime is behind an ORRERY-owned adapter. The adapter exposes capabilities, create/start/stop/rebuild/delete, process attribution, filesystem/mount policy, resource controls and host integration. A specific runtime (including an OCI-compatible runtime) may be selected after a technical spike. The domain model must not be coupled to Docker CLI, a particular daemon or a specific container manager.

A supervisor/systemd scope/cgroup can assist lifecycle and resource governance but cannot replace the container boundary. Required isolation failure is fail-closed; there is no host-process fallback.

## 7. Desktop integration

Dev Container concepts do not by themselves solve desktop integration. ORRERY must explicitly design mediation for Wayland, file/document portals, PipeWire, clipboard, D-Bus, notifications, GPU/devices, network and port forwarding. Do not expose the host home, unrestricted session sockets or device tree by default.

## 8. Compatibility policy

- Full Dev Container specification compliance is not currently promised.
- Prefer established field semantics and interoperable concepts over gratuitous reinvention.
- Define an explicit supported subset and version.
- Reject or report unsupported fields; never silently drop them.
- Keep parsing/schema compatibility separate from runtime capability support.
- A future compatibility claim requires conformance tests and a documented supported-feature matrix.

## 9. Non-negotiable invariants

1. Context owns a containerised execution environment.
2. Environment is declarative configuration for that environment, not merely dotenv.
3. Different Contexts have distinct execution domains by default.
4. Container recreation preserves Context identity and declared persistent data.
5. Required isolation and configuration fail closed.
6. No silent host execution or implicit host resource exposure.
7. Dev Container concepts remain visible in specifications, milestones and implementation planning.
