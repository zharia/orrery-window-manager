# Launcher Gesture Verification

**Status:** Planned verification specification  
**Related:** Contextual Interaction Engine; Gesture-Driven Application Launcher; M006 S006-04

This document defines test obligations. It does not claim implementation or test execution.

## 1. Recogniser tests

- [ ] Direction quantisation is deterministic at sector boundaries.
- [ ] Configured minimum displacement prevents stationary jitter from becoming a mark.
- [ ] Sampling-rate variation and modest path noise preserve expected recognition within declared tolerances.
- [ ] Threshold, dwell, pause, handedness and cancellation configuration are covered.
- [ ] Trace replay produces the same recognition result for the same recogniser/profile version.
- [ ] Low-confidence and ambiguous traces return non-invoking outcomes.

## 2. Mapping/profile tests

- [ ] Mapping resolves to stable command IDs, not menu index, label, sector index or renderer node.
- [ ] Duplicate gestures and ambiguous prefixes are rejected or explicitly disambiguated.
- [ ] Every enabled command is reachable through the declared grammar.
- [ ] Profile import/export round-trips without changing semantic IDs.
- [ ] Profile migration reports changed mappings and conflicts.
- [ ] Contextual availability does not silently change a learned gesture's meaning.
- [ ] Visible and learned modes use the same versioned mapping.

## 3. Lifecycle and execution tests

- [ ] Activation enters Armed; no invocation occurs before explicit commit.
- [ ] Preview has no domain or native side effect.
- [ ] Release before commit, Escape, focus loss and teardown cancel safely.
- [ ] Commit revalidates target, context and capability.
- [ ] Stale target/context rejects or requests renewed selection; it never silently retargets.
- [ ] Executor acknowledgement is correlated to the invocation.
- [ ] Pending, success, partial success and failure are distinct user-visible states.
- [ ] Retry behaviour follows command idempotency policy.
- [ ] Composite application/context/placement request reports unsupported steps and partial completion accurately.

## 4. Modality/accessibility tests

- [ ] Keyboard-only user can search, navigate, invoke, go back and cancel.
- [ ] Essential operations expose accessible names, roles and focus order.
- [ ] D-pad/switch scanning can traverse the same semantic command set.
- [ ] Touch and pen adapters do not bypass commit/cancellation policy.
- [ ] Voice ambiguity or low confidence cannot silently commit high-impact commands.
- [ ] Reduced-motion mode retains selection, focus and destination feedback.

## 5. Host integration and usability

- [ ] Focus and input capture restore on every terminal lifecycle path.
- [ ] Multi-output invocation anchors and dismisses correctly.
- [ ] Superseding invocation cancels or safely replaces the earlier interaction.
- [ ] Capability revocation during preview or pending execution is handled.
- [ ] Real hardware tests are performed on the target Linux host.
- [ ] Usability study records false activation, recognition error, task completion time, discoverability and learning curve.
- [ ] Results distinguish simulator findings from hardware observations.

## Evidence record

For each test run record: implementation commit, test command, OS/host/input device, recogniser and profile versions, trace corpus version, expected/actual outcomes, failures and follow-up issue. Mark a criterion complete only with reproducible evidence.
