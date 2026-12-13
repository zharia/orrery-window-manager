# XWayland menu retest — 2026-12-13

- **Runtime commit reported:** `2b1fef9f`
- **Published repository history:** runtime commit `2b1fef9fb6c68cb84221ff796c9f9d7aaf1cb897` is now present; subsequent published documentation commits are later than this runtime.
- **CI:** run [49146818558](https://github.com/zharia/orrery-window-manager/actions/runs/49146818558) passed for published main.
- **Hardware report:** [issue #90, comment 7677955480](https://github.com/zharia/orrery-window-manager/issues/90#issuecomment-7677955480)
- **Session log:** `/run/user/1000/orrery-logs-1000.qJpb6xdz/launch.log`
- **Exit status:** 0

## Observations

The popup was created as an X11 override-redirect window, associated with a Wayland surface, mapped into the scene, committed with a `454x760` buffer, and rendered. The compositor logged the implicit pointer-grab transfer from the parent surface to the popup. The popup was subsequently unmapped before the button release; the later release hit-tested to the parent.

The pointer location at the relevant focus refresh was approximately `(733.4,66.7)`, while the popup scene origin was `(317,68)`. This places the pointer 1.3 logical pixels above the popup's top edge. This is an observation, not proof that the coordinate discrepancy caused the unmap.

The X11 cycle trace contained only nine lines / 246 bytes and no usable map/unmap popup cycle. It cannot establish the X11 event ordering or identify the party initiating the unmap.

## Established

- The popup is not simply absent from the scene or failing to receive a buffer.
- The popup enters the render path and is subsequently unmapped before the initiating release is dispatched.
- The report's runtime SHA, `2b1fef9f`, is now confirmed in the published repository history.
- The report predates subsequent documentation commits; it is not evidence that those later commits were running on the user's machine.

## Not established

- The precise event or client-side decision that causes the popup to unmap.
- Whether the 1.3-pixel pointer/top-edge discrepancy is causal.
- Whether the tested runtime was the exact `main` head at launch.

## Acceptance checklist

- [ ] Retest from the exact current published `main` head and record that SHA at launch.
- [ ] Menu remains visible after the opening click.
- [ ] Hover and item selection work.
- [ ] Escape and outside-click dismissal work.
- [ ] Parent remains interactive and retains keyboard focus.
- [ ] Right-click context menu remains functional.

## Next action

Build and launch the exact current `main` head, recording its full SHA. If the failure reproduces, repair the capture path first: the prior trace was only nine lines and yielded no popup cycles. Then identify the unmap cause before changing grab or focus behaviour. Do not add another speculative workaround.
