# Contextual Interaction Engine

**Status:** Proposed architecture baseline  
**Origin:** Kando Menu research; adapted to ORRERY's broader information-environment objective.

## 1. Purpose and boundary

The Contextual Interaction Engine (CIE) provides short-lived, context-sensitive command surfaces and a common interaction lifecycle. It supports radial/marking menus, contextual palettes, keyboard command navigation, pointer gestures and future input adapters.

A radial menu is an interaction surface—not an information space, ontology, persistent layout, or canonical navigation model. Kando demonstrates useful interaction discipline: nested command menus, directional selection, input separation, overlay lifecycle management and typed action definitions. ORRERY adopts these principles without adopting Kando's product scope or Electron implementation.

The CIE belongs to the Strategic Interface interaction boundary. It resolves user intent and presents available commands; it does not own domain truth or execute privileged native operations itself.

## 2. Components

- **Input adapters:** pointer, keyboard, touch, gamepad and compositor-originated events. Adapters normalise device events into interaction intents; they do not decide semantic meaning.
- **Interaction state machine:** owns arming, preview, commit, cancellation and completion lifecycle.
- **Gesture recogniser:** interprets directional strokes, thresholds, pauses, chords and drag sequences using explicit configurable rules.
- **Context resolver:** gathers selected entity/representation, active Context, the target ApplicationInstance's immutable Context affinity where relevant, active Environment, Workspace, analytical view and supported native operations and runtime policy from runtime/UI state. The active Context is the default destination for new launches; it is not inferred from the focused surface. These concepts remain distinct.
- **Command registry:** exposes typed commands with schemas, applicability predicates, required host-operation support and runtime-policy conditions, risk classification and execution policy.
- **Command surfaces:** radial/marking menu, contextual palette, keyboard-accessible list and other transient presentations of the same command identities.
- **Feedback coordinator:** communicates preview, selection, pending execution, acknowledgement, failure, cancellation and unavailable actions.

These may begin as modules in one application; the boundaries are logical contracts, not a premature microservice decomposition.

## 2.1 Command and input routing

The CIE owns one host-agnostic command-routing model. It does not create a second command registry or treat keyboard shortcuts as the command model. Stable typed command IDs remain the semantic unit; keyboard bindings, pointer gestures, marking-menu sectors, palettes and accessibility actions are input/presentation adapters that resolve to those IDs.

Routing is organised as disposable, ordered binding layers. A layer may be global or scoped to a focus target (exact focus or focus-within ancestry) and may declare priority, applicability conditions, bindings and sequence definitions. The active focus path and current interaction mode determine eligible layers. Precedence MUST be deterministic: higher explicit priority first, then a documented stable registration order. Tree depth alone MUST NOT silently outrank priority. Conflicts and ambiguous bindings are detected at registration/configuration time where possible and surfaced to the user where user-configurable.

The router supports:
- direct event handling for controls that genuinely own raw input (for example text editing);
- local component bindings for behaviour confined to one control;
- routed named commands when the same operation is available through multiple surfaces or scopes;
- bounded multi-stroke sequences with a visible/queryable pending state and reachable continuations;
- active-command/shortcut queries for command palettes, help, discoverability and accessibility.

A focus-path change, target destruction, mode change, interaction cancellation, timeout or invalidating context change clears any pending sequence unless an explicit command policy says otherwise. A sequence prefix MUST NOT leave the interface trapped in an ambiguous state. The router reports whether an event was consumed, passed through or rejected; it does not execute arbitrary shell text.

Focus is not equivalent to the active Context or focused native window. Strategic UI focus, compositor keyboard focus, selected presentation target, active Workspace and default launch Context are distinct inputs to command applicability. Adapters must provide explicit focus/context snapshots rather than infer one from another.

Layer registration returns a disposer. Disposing a layer removes only its own bindings/subscriptions and clears a pending sequence only when that sequence depends on the removed layer. Target destruction automatically invalidates target-scoped layers. Teardown is idempotent.

The initial implementation SHOULD keep this router inside the existing CIE. Do not adopt the OpenTUI keymap package as a dependency: use its host-agnostic layering, focus-path, sequence and query concepts as design evidence, while retaining ORRERY's own command schemas, runtime validation, compositor boundary and lifecycle.

## 3. Interaction lifecycle

Normative lifecycle:

1. **Idle** — no active interaction.
2. **Armed** — invocation recognised; origin, context and initiating input captured.
3. **Preview** — candidate command/target is highlighted; no durable mutation has occurred.
4. **Committed** — user explicitly commits an eligible command.
5. **Pending** — runtime/native execution is in flight and identified by correlation ID.
6. **Completed / Failed** — execution result is acknowledged and surfaced.
7. **Cancelled** — interaction is abandoned without committing.
8. Return to **Idle** after feedback and cleanup.

Transitions must be explicit and testable. A pointer leaving a target, escape, focus loss, output/Workspace change, superseding invocation, timeout or native-operation support or policy revocation may cancel according to policy. The initiating context and selected target are snapshotted; if they become stale before commit, revalidate or reject rather than silently retarget.

Preview is not execution. A command requiring confirmation must not execute merely because the pointer passes over it. Commands that can destroy, overwrite, disclose, or materially rearrange information require an appropriate confirmation or reversible/undo path.

## 4. Typed command contract

Commands have stable semantic IDs independent of menu position, icon, label, renderer node or gesture direction. A command definition includes:

- stable command ID and version;
- input schema and validated arguments;
- target entity/representation references;
- applicability and context requirements;
- required host-operation support and runtime-policy condition;
- risk and confirmation policy;
- idempotency/retry policy;
- execution owner and expected acknowledgement;
- undo/compensation contract where feasible;
- result/error schema and provenance.

Examples include focus-window, move-entity, select-active-context, launch-application-in-context, transform-view, bookmark-context, inspect-relationship, traverse-relationship and restore-region. These are illustrative contracts, not a frozen API. A Context selection command changes the default launch target only; it is not a process migration operation.

The runtime validates semantic commands and owns domain mutation. The compositor reports supported native operations and performs authorised native operations such as focus or output placement. The UI never executes arbitrary shell strings as a default command mechanism. Any future shell/automation facility must be separately permissioned, validated, auditable and clearly distinguished from ordinary commands.

## 5. Context and host-operation resolution

Command availability is a function of the current target, active Context, target instance's Context affinity, Environment, Workspace, analytical view, runtime state and the host operations actually supported and authorised in the current session. Context determines the execution/resource domain of each ApplicationInstance; Environment describes functional composition; Workspace describes spatial presentation. A Workspace may contain instances from several Contexts. The menu may filter or disable commands, but it must explain unavailability when useful and must not treat absence from the current surface as absence from the domain.

Selecting a Context changes the default destination for subsequent application launches. It does not change the Context of existing instances. An explicit launch request may name a different Context; the runtime validates the request and launches a new instance in that Context. Commands targeting an existing application instance must respect that instance's immutable Context affinity.

Native-operation support and applicable runtime policy are explicit and queryable. Examples include focus/move native window, query active window, invoke global shortcut and perform input injection. The compositor reports actual support; the runtime and UI do not assume universal Wayland authority or infer permissions from desktop environment names. This is not an application capability declaration system, a general capability ontology or a Host Capability Broker.

Context resolution must preserve canonical identity. Selecting a renderer object resolves through a revisioned presentation-to-canonical mapping; Three.js Object3D identity, scene hierarchy and menu item identity are never authoritative.

## 6. Marking-menu geometry and motor memory

Common directional actions should occupy stable sectors where practical. Frequently used commands should not jump around merely because contextual relevance changes. Dynamic context may alter availability, emphasis or secondary placement, but must not gratuitously reorder learned directional mappings.

Design tension: stable motor memory versus contextual optimisation. Prefer stable geometry with context-sensitive enablement/highlighting; use secondary layers or explicit expansion for less frequent commands. If a command's direction changes, provide visible labels and avoid relying on gesture-only recall.

Radial interaction is optional. Every command surface must support keyboard navigation and accessible names; touch, pointer and gamepad are adapters to the same command semantics. Do not require precision gesture input for essential operations.

## 7. Overlay and focus lifecycle

Transient command surfaces must define:

- invocation anchor and pointer origin;
- focus capture and restoration;
- activation/deactivation and stacking behaviour;
- multi-output and scale handling;
- Workspace, Environment and Context change handling;
- cancellation and superseding invocation;
- interaction with operational window focus and spatial memory;
- reduced-motion and accessibility behaviour.

A command overlay must not unexpectedly move windows, alter persistent spatial arrangement or steal operational focus after dismissal. Restore focus only if the original target remains valid and policy permits; otherwise use a safe, explicit fallback. Native compositor integration is preferred over copying Kando's Electron window lifecycle.

## 8. Presentation and feedback

Interaction state is separate from canonical domain state and renderer resources. Visual language should distinguish target, focus, hover/preview, selected command, pending operation, success, failure, unavailable native operation and destructive risk. Colour or animation alone must not convey critical state.

Transitions are interruptible and respect reduced-motion settings. The surface must remain legible in 2D, spatial and accessibility-oriented presentation modes.

## 9. Reliability and invariants

- Input/frame callbacks never perform synchronous database access, blocking IPC or expensive semantic traversal.
- Context and target are revalidated at commit.
- A command is not reported successful until an authoritative acknowledgement is received.
- Duplicate delivery is handled according to command idempotency policy.
- Cancellation before commit produces no domain mutation.
- Stale async context/menu results cannot replace a newer invocation.
- Surface teardown releases input/focus capture and restores state safely.
- Loss of required native-operation support or a relevant policy grant during interaction invalidates affected commands.
- Commands retain identity across menu, keyboard, gesture and future surfaces.
- Menu geometry never becomes persistent entity geometry or semantic topology.

## 10. Kando-derived knowledge and deliberate non-adoption

Adopt: separated input/gesture logic; preview-versus-commit; stable marking-menu muscle memory; typed action schemas; explicit overlay lifecycle; explicit host-operation support reporting; feedback and cancellation discipline.

Do not adopt: menu-tree-as-ontology; radial menu as primary persistent desktop; Electron window architecture; unvalidated arbitrary command execution; renderer-specific menu objects as canonical identity; assumptions that all desktop environments expose the same native-operation support.

## 11. Implementation sequencing

M006 should prototype the interaction contract alongside the strategic UI, without making a production radial menu a prerequisite. Begin with deterministic state machine, keyboard-accessible command palette and one radial/marking-menu experiment. Validate focus restoration, stale context, preview/commit/cancel and native-operation support fallback before adding broad command coverage.

## Related documents

- [ORRERY Design Principles](DESIGN_PRINCIPLES.md)
- ADR-0006 — Contextual Interaction and Command Architecture
- Architecture and Separation of Duties
- Presentation Engine
- System Specification
- Testing and Verification Strategy
- M006 Strategic Interface Foundation
