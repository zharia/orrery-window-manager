# Configuration Architecture

## 1. Purpose

Separate system/user settings from reusable Environment profiles applied to Contexts. Configuration is not a general Resource ontology.

## 2. Configuration classes

| Class | Owner | Lifetime | Examples |
|---|---|---|---|
| System configuration | Deployment | Installation/update | Paths, endpoints, backend selection |
| User preferences | User/session profile | Persistent | UI preferences, key bindings |
| Environment profile | Environment domain | Persistent/versioned | Variables, shared config directories |
| Context configuration | Context domain | Persistent/versioned | Execution policy, Environment reference |
| Resolved Environment snapshot | Runtime launch preparation | Immutable per launch revision | Resolved variables and directory inputs |
| Session state | Runtime/presentation | As specified | Active Context, Workspace, placements |
| Ephemeral UI state | UI | Transient | Open menu, hover, preview |

## 3. Environment profiles

An Environment is a reusable, versioned configuration profile. It may contain environment-variable assignments, optional shared configuration directory declarations and references to separately managed secrets.

Initial implementation should support one Environment reference per Context unless the first end-to-end journey demonstrates a need for composition. Inheritance is deferred. No implicit precedence is permitted.

If multiple profiles are later introduced, define explicit ordering, variable precedence, collision handling, directory merge semantics, snapshot provenance and atomic failure.

Shared configuration directories are read-only by default. Writable use requires explicit declaration and documented persistence semantics. This is not a generic mount/resource sharing system.

Secrets are not ordinary plaintext Environment values. A future secret-provider integration must define resolution, access, lifetime, redaction and failure behaviour.

## 4. Validation and activation

- Validate schema and supported version before activation.
- Resolve Environment references before launch.
- Produce an immutable resolved snapshot.
- Reject invalid required configuration without partial activation.
- Retain last-known-good active configuration when reload fails.
- Redact secret values from logs, diagnostics and UI.
- Record configuration revision/provenance without exposing secret material.

## 5. Change semantics

Changing an Environment creates a new revision. New launches use the newly resolved snapshot. Existing processes are not silently rewritten. Applying changes to an existing application requires explicit restart/recreation or an application-specific reconfiguration mechanism.

Changing Context execution policy may require Context recreation. Policy changes must not silently alter the security properties of existing processes.

## 6. Non-goals

General Resource/provider/reconciliation model; application capability configuration or grants; generic Host Capability Broker; Environment inheritance in initial implementation; lifecycle hooks/provisioning in initial implementation; plaintext secret storage.
