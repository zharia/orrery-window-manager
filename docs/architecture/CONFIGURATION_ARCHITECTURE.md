# Configuration Architecture

## Purpose

Define the configuration used to construct and operate persistent Context-owned container environments. The Dev Container specification and `devcontainer.json` are the definitive base specification for a Context; an ORRERY Context is a superset. Configuration is not a parallel native schema and is not a general Resource ontology.

| Class | Owner | Lifetime | Examples |
|---|---|---|---|
| System configuration | Deployment | Installation/update | Runtime selection, paths, host integration backends |
| User preferences | User/session profile | Persistent | UI preferences, key bindings |
| Environment profile | User/project configuration | Persistent/versioned | Named reference to a standard Dev Container configuration source; reusable across Contexts |
| Dev Container configuration | Profile/source | Persistent/versioned | Standard `devcontainer.json` fields and native Dev Container semantics |
| ORRERY Context extensions | Context domain | Persistent/versioned | Context identity, lifecycle/persistence policy, isolation and host-integration extensions |
| Resolved Context execution plan | Runtime preparation | Immutable per build/start revision | Upstream-resolved Dev Container configuration plus validated ORRERY policy, secrets references and runtime facts |
| Context persistent data | Context storage | Persistent by explicit policy | Workspace data, selected home/config/state volumes |
| Container runtime state | Runtime | Transient/recreatable | Container ID, namespace handles, supervisor/process handles |
| Session state | Runtime/presentation | As specified | Active Context, Workspace, placements |
| Ephemeral UI state | UI | Transient | Open menu, hover, preview |

## Dev Container base configuration and ORRERY extensions

An Environment profile is a reusable reference to a standard Dev Container configuration source, normally a directory containing `devcontainer.json` and its referenced files. It is not an ORRERY-defined schema. The standard `devcontainer.json` is authoritative for base development-environment configuration; image/build, workspace, mounts, user, environment, Features, lifecycle commands, ports and customizations retain their Dev Container specification semantics.

ORRERY MUST NOT duplicate those concepts in a parallel Environment profile schema. It uses the upstream Dev Container CLI/ecosystem wherever possible. A Context records the Environment profile/source and the revision or resolved source snapshot it has adopted, then combines it with Context-specific, namespaced and versioned metadata/policy for identity, desired lifecycle, data policy, isolation constraints and host integration. Profiles may be shared; Context identity, runtime and persistent-data policy are not shared by virtue of that reference. Publishing a profile revision does not automatically update referencing Contexts; a Context explicitly adopts the revision and rebuilds/restarts according to the change policy.

Source-scoped ORRERY extensions MAY use `customizations.orrery` where appropriate. Per-Context identity, lifecycle, persistent-data, isolation and host-integration policy MUST reside in the ORRERY Context registry, not in a potentially shared Environment profile. Extensions must not shadow standard fields.

The implementation may stage feature support, but must document the supported Dev Container version and feature matrix. Unsupported or policy-denied required configuration is reported and rejected; it is never silently ignored or translated into different semantics.

## Context persistence

Distinguish disposable container filesystem state from explicitly persistent Context data. A container rebuild/recreate MUST NOT delete designated persistent workspace/home/configuration data. Context deletion MUST present and enforce an explicit policy for retained or destroyed data. Mounts are security-sensitive: host paths are never implicitly exposed, and writable host mounts require explicit declaration.

## Secrets

Secrets are not ordinary plaintext configuration values. A provider integration must define resolution, injection, lifetime, redaction, rotation and failure behaviour. Prefer file descriptors or narrowly scoped secret files over broad environment exposure where practical. Never persist resolved secret values in ordinary configuration snapshots or logs.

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

Editing an Environment profile/source or Context-specific ORRERY policy creates a new configuration revision. New container creation/rebuild uses the new resolved execution plan. Existing running containers are not silently mutated. Applying changes requires an explicit restart, rebuild or supported live reconfiguration operation with clear impact and rollback semantics.

## Non-goals

A general Resource/provider/reconciliation ontology; application capability grants; implicit host-home mounts; implicit host session socket sharing; ORRERY-specific profile inheritance/composition or precedence beyond the upstream specification's own mechanisms; plaintext secret storage; automatic destructive rebuilds.
