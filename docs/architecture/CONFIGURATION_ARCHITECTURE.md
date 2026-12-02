# Configuration and User State Architecture

**Status:** Foundational design; implementation deferred to relevant milestones

## Separate configuration from state

Configuration expresses intended behaviour. Session state records what is happening. They have different lifecycles, validation and durability requirements and MUST NOT be conflated.

| Domain | Examples | Owner |
|---|---|---|
| System configuration | Backend selection, output policy, compositor defaults | Deployment configuration and compositor adapter |
| User preferences | Keybindings, theme, accessibility, animation preference | Runtime configuration service |
| Environment configuration | Default spaces, navigation strategy, layout constraints | Runtime |
| Session state | Open contexts, bookmarks, active view, spatial arrangement, camera/view state | Runtime session service |
| Ephemeral state | Hover, drag preview, animation progress, transient selection | UI/compositor in memory |

The database is not the configuration file format. The UI does not write configuration files directly.

## Schema and validation

Every persisted configuration domain has a versioned schema, documented defaults, validation rules and migration path. Reject invalid combinations rather than silently coercing them. Preserve forward-compatible extension fields only where explicitly allowed.

Parse and validate into an immutable candidate snapshot. Validate cross-field and capability constraints. Applying configuration is transactional at the owning subsystem boundary: either the new valid snapshot becomes active, or the previous known-good snapshot remains active.

## Precedence

Define precedence explicitly per setting. Default policy:
1. Compiled safe defaults.
2. System/deployment configuration.
3. User configuration.
4. Explicit session-scoped overrides, only for settings declared session-overridable.

Higher-precedence sources override lower ones only where the schema permits. Secret material is supplied through an OS-appropriate secret mechanism, not committed configuration.

## Reload and failure

Hot reload is an implementation capability, not a requirement for every setting. Classify settings as live, reinitialisation-required or restart-only. Reload validates the complete candidate before activation. Invalid files, partial writes or incompatible versions leave the active snapshot untouched and produce actionable diagnostics. Debounce watcher events; prefer atomic file replacement.

## Schema evolution

Migrations are deterministic, versioned and testable. Keep backups or provide rollback before destructive migrations. Test upgrades from supported prior schemas and reject unsupported downgrade paths explicitly.

## Observability and security

Diagnostics report source, effective value, validation status and provenance without exposing secrets. Never log secret values. Changes affecting keybindings, output topology, trust/capabilities or persistence require an auditable change record.

## Acceptance

Test precedence, defaults, validation, atomic activation, invalid reload rollback, migration, unsupported versions, secret redaction and session/config separation.
