# ORRERY System Specification

**ID:** ORR-SPEC-001 | **Status:** Foundational baseline

## 1. Purpose

Deliver a Linux desktop combining Context-based development-environment management with independent spatial Workspaces.

## 2. Canonical domain concepts

**Workspace:** spatial presentation/navigation domain. Every managed native top-level window belongs to exactly one Workspace at a time.

**Context:** persistent shared execution/lifecycle domain. One Context Supervisor owns a process population. Applications launched into it are descendants of the supervisor and inherit the resolved Environment snapshot. Different Contexts have separate supervisors/process populations. Active Context changes future launch defaults only.

**Environment:** reusable configuration profile containing environment variables and optional shared configuration directories. Initial implementation permits one Environment reference per Context. Resolve to an immutable versioned snapshot; running processes retain launch-time configuration. Secrets are separate.

**LaunchAttempt:** durable record of an invocation request and its observable outcome. A request does not prove process creation or Context membership.

**ApplicationInstance:** confirmed invocation whose process membership in a Context supervisor/cgroup is established. It belongs to exactly one Context for its lifetime.

## 3. Core requirements

- Runtime is canonical owner of Context, Environment, LaunchAttempt and ApplicationInstance domain state.
- Workspace presentation/window placement is independent of Context membership.
- Each top-level window has exactly one Workspace assignment; no cloning or simultaneous multi-Workspace placement.
- Context execution is shared among applications launched into that Context.
- Context switching does not migrate running processes.
- Launcher resolves selected application and active/explicit Context.
- Only confirmed process membership creates a Context-bound ApplicationInstance.
- Delegated/unattributed activation is recorded without false Context attribution.
- Environment configuration is validated and resolved before launch.
- Running processes are not silently reconfigured after Environment edits.
- Contexts are operational/lifecycle boundaries, not security sandboxes.
- Basic compositor operation survives runtime failure.

## 4. Subsystem ownership

Rust/Smithay owns Wayland, surfaces, focus, outputs, input, DRM/KMS and frame scheduling. Node/TypeScript owns canonical domain, Context Supervisor orchestration, Environment resolution, launch records, Workspace policy, persistence and protocol coordination. React/TypeScript owns UI composition, interaction, accessibility and presentation orchestration. Renderer adapter owns backend scene and GPU resources. Database is accessed exclusively by Node.

## 5. Context execution contract

Use one long-lived Context Supervisor per active Context, managed by a systemd user service/scope. Launch applications as descendants, passing the immutable Environment snapshot. Group the process population under a Context-owned cgroup v2. Use it for lifecycle/resource accounting and optional limits, not access control.

Initial implementation shares host UID, mount/PID/network/IPC/UTS namespaces, filesystem and desktop-session services. Contexts are not security boundaries. If process supervision/cgroup semantics cannot be established on a host, fail Context-managed launch explicitly. Per-Context namespaces and security sandboxing are deferred pending a threat model and ADR.

## 6. Configuration contract

One Environment reference per Context. No inheritance/composition. Shared configuration directories are read-only by default. Secret material is separate and redacted. Changes affect future launches only.

## 7. Workspace contract

Every managed native top-level window has one Workspace assignment. Moving it explicitly changes the assignment. Switching Workspaces changes visibility/active presentation only. An ApplicationInstance may own multiple windows, each assigned to one Workspace. No window cloning.

## 8. Launch contract

Every invocation request creates a LaunchAttempt with outcomes: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out or unknown. Only confirmed creates an ApplicationInstance. Confirmation requires process membership under the selected Context Supervisor/cgroup. App-specific single-instance and D-Bus activation semantics are not generalised.

## 9. Protocol and recovery

Compositor/runtime protocol is versioned, bounded and asynchronous outside latency-critical compositor paths. Runtime state is authoritative; compositor native facts are reconciled after restart. UI reconnect obtains a revisioned snapshot and resumes event processing. LaunchAttempt and ApplicationInstance recovery must distinguish durable request/outcome records from transient PID/surface handles.

## 10. Acceptance journey

Create/select a Context, resolve its Environment snapshot, launch through its supervisor, confirm process membership, assign the resulting window to one Workspace, switch Workspaces without affecting execution, then launch into a second Context and verify separate supervisors/process populations and unchanged first-application affinity.

## 11. Non-goals

General Resource ontology; application capabilities; Host Capability Broker; universal app-launch compatibility; per-app execution domains; per-Context namespaces/security sandboxing; automatic process migration; multi-Workspace window cloning; Docker/OCI dependency; lifecycle hooks/provisioning features in initial scope.
