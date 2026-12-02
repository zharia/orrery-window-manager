# Contextual Interaction Verification

This document supplements the general Testing and Verification Strategy for the Contextual Interaction Engine (CIE).

## State-machine tests

- Every valid transition is accepted and every invalid transition is rejected deterministically.
- Preview never executes or mutates a command.
- Cancel from Armed or Preview returns to Idle with no domain mutation.
- Commit creates one correlated execution request; completion requires an authoritative result.
- A second invocation supersedes the first according to policy and cannot inherit its target.
- Focus loss, output/workspace change, timeout and teardown release captured input and cancel safely.
- Capability revocation between preview and commit blocks execution.
- Stale context/menu-resolution results are discarded by invocation generation and context revision.

## Command contract tests

- Stable command IDs remain the same across keyboard, radial and palette surfaces.
- Invalid arguments and missing target references are rejected by runtime validation.
- Required capabilities are checked at commit, not merely when the menu is rendered.
- Retry/duplicate handling follows the command's declared idempotency policy.
- Destructive or irreversible operations follow confirmation policy.
- Undo/compensation is tested where declared; unsupported reversibility is explicit.
- No success feedback is emitted before acknowledgement.

## Gesture and motor-memory tests

- Directional selection is deterministic under declared dead-zone, threshold and angular-boundary rules.
- Boundary jitter does not cause unintended commit.
- Pointer movement through a sector produces preview only; commit requires the configured release/confirmation.
- Common command sectors remain stable across context changes unless an explicit remapping is shown.
- Keyboard navigation reaches all actions and yields the same command identity.
- Touch/gamepad adapters produce equivalent semantic intents for equivalent interactions.

## Focus and overlay integration

- Invocation records the intended focus target and origin.
- Dismissal restores focus only when the target is still valid and policy allows.
- Overlay never changes persistent window placement without an explicit command.
- Multi-output, scale, rotation, workspace switching and compositor restart are covered.
- UI crash/disconnect releases native input/focus capture.
- Reduced-motion mode preserves selection, destination and pending-state information.

## End-to-end demonstrator

Select an entity in a strategic view; invoke a command surface; preview an action; cancel and verify no mutation; invoke again and commit; verify runtime validation and acknowledgement; inspect the resulting entity/context in another view; dismiss and verify focus/spatial continuity. Repeat through keyboard-only operation and with a capability unavailable.
