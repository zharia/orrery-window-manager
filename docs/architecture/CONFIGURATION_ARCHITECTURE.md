# Configuration Architecture

## Purpose

Define the declarative configuration used to construct and operate persistent Context-owned container environments. Dev Container concepts are foundational input. Configuration is not limited to dotenv variables and is not a general Resource ontology.

| Class | Owner | Lifetime | Examples |
|---|---|---|---|
| System configuration | Deployment | Installation/update | Runtime selection, paths, host integration backends |
| User preferences | User/session profile | Persistent | UI preferences, key bindings |
| Environment profile | Environment domain | Persistent/versioned | Base image/rootfs, workspace, mounts, user, variables, features, lifecycle, resource policy |
| Context configuration | Context domain | Persistent/versioned | Environment reference, isolation policy, persistence and lifecycle policy |
| Resolved Context specification | Runtime preparation | Immutable per build/start revision | Validated rootfs, mounts, user mapping, variables, secrets references, resource and integration policy |
| Context persistent data | Context storage | Persistent by explicit policy | Workspace data, selected home/config/state volumes |
| Container runtime state | Runtime | Transient/recreatable | Container ID, namespace handles, supervisor/process handles |
| Session state | Runtime/presentation | As specified | Active Context, Workspace, placements |
| Ephemeral UI state | UI | Transient | Open menu, hover, preview |

## Environment profiles

An Environment is a reusable, versioned declarative configuration profile. It may describe:
- Base image or root filesystem source and build inputs.
- Workspace folder and working directory.
- Bind mounts and named/persistent volumes, each with explicit source, destination, mode and lifecycle.
- Container user and user mapping.
- Environment variables and separately managed secret references.
- Features, tools and reproducible provisioning stages.
- Lifecycle commands/hooks with declared execution phase, timeout, idempotence and failure policy.
- Resource limits and container security settings.
- Network policy and explicit port forwarding.
- Requested host integrations/devices, each with an explicit policy and mediation level.

This is deliberately informed by the Dev Container specification. ORRERY may define a native schema and adapter rather than promise complete specification compatibility. Preserve a clear mapping to Dev Container concepts and avoid proprietary semantics where established concepts suffice.

Initially support one Environment reference per Context. This is a cardinality constraint, not a reduction of Environment capability. Inheritance/composition is deferred; no implicit precedence is permitted.

## Context persistence

Distinguish disposable container filesystem state from explicitly persistent Context data. A container rebuild/recreate MUST NOT delete designated persistent workspace/home/configuration data. Context deletion MUST present and enforce an explicit policy for retained or destroyed data. Mounts are security-sensitive: host paths are never implicitly exposed, and writable host mounts require explicit declaration.

## Secrets

Secrets are not ordinary plaintext Environment values. A provider integration must define resolution, injection, lifetime, redaction, rotation and failure behaviour. Prefer file descriptors or narrowly scoped secret files over broad environment exposure where practical. Never persist resolved secret values in ordinary configuration snapshots or logs.

## Validation and activation

- Validate schema and supported version before activation.
- Resolve all references and verify host/runtime capabilities before changing the running Context.
- Produce an immutable, versioned resolved Context specification.
- Reject invalid required configuration without partial activation.
- Retain last-known-good configuration when reload/build fails.
- Redact secret values from logs, diagnostics and UI.
- Record configuration revision/provenance without exposing secret material.
- Required isolation and integration policy fails closed; no silent host-process fallback.

## Change semantics

Editing an Environment creates a new revision. New container creation/rebuild uses the new resolved specification. Existing running containers are not silently mutated. Applying changes requires an explicit restart, rebuild or supported live reconfiguration operation with clear impact and rollback semantics.

## Non-goals

A general Resource/provider/reconciliation ontology; application capability grants; implicit host-home mounts; implicit host session socket sharing; Environment inheritance/composition in the initial schema; plaintext secret storage; automatic destructive rebuilds.
