import test from "node:test";
import assert from "node:assert/strict";
import {
  createSceneProjectionBatch,
  createSceneProjectionMutation,
  WorkspaceRegistry,
} from "../dist/workspaces.js";

function createTwoWorkspaces(registry) {
  assert.equal(registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0).accepted, true);
  assert.equal(registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 1).accepted, true);
}

test("a Window has one canonical Workspace and moving it preserves Context and surface identity", () => {
  const registry = new WorkspaceRegistry();
  createTwoWorkspaces(registry);
  const registered = registry.registerWindow({
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
    workspaceId: "workspace-a",
    contextId: "context-rust",
    surfaceBindingId: "surface-editor",
  }, 2);
  assert.equal(registered.accepted, true);

  const moved = registry.moveWindow("window-editor", "workspace-b", 3);
  assert.equal(moved.accepted, true);
  if (!moved.accepted) return;
  assert.equal(moved.revision, 4);
  assert.equal(moved.value.workspaceId, "workspace-b");
  assert.equal(moved.value.contextId, "context-rust");
  assert.equal(moved.value.surfaceBindingId, "surface-editor");
  assert.deepEqual(moved.event, {
    type: "window-moved",
    revision: 4,
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
    previousWorkspaceId: "workspace-a",
    workspaceId: "workspace-b",
    contextId: "context-rust",
  });

  const projection = createSceneProjectionMutation(
    moved.event,
    12,
    "scene-mutation-window-move",
  );
  assert.deepEqual(projection, {
    mutationId: "scene-mutation-window-move",
    expectedRevision: 12,
    layerId: "layer-runtime",
    operation: "move-window-workspace",
    presentationId: "presentation-window-editor",
    workspaceId: "workspace-b",
  });
  const workspaceCreated = createSceneProjectionMutation({
    type: "workspace-created",
    revision: 5,
    workspaceId: "workspace-a",
    presentationId: "presentation-workspace-a",
  }, 12, "scene-workspace-create");
  assert.equal(workspaceCreated.operation, "upsert-workspace");
  assert.equal(workspaceCreated.layerId, "layer-workspace");
  assert.equal(workspaceCreated.expectedRevision, 12);
  assert.equal(workspaceCreated.node.transform.matrix[15], 1);
  assert.equal(workspaceCreated.node.defaultView.projection, "perspective");
  assert.equal(workspaceCreated.node.defaultView.transform.matrix[14], 5);
  assert.deepEqual(workspaceCreated.node.defaultView.clippingRangeMeters, [0.1, 10000]);

  const windowRegistered = createSceneProjectionMutation({
    type: "window-registered",
    revision: 6,
    windowId: "window-editor",
    workspaceId: "workspace-a",
    presentationId: "presentation-window-editor",
    contextId: "context-rust",
    surfaceBindingId: "surface-editor",
  }, 13, "scene-window-create");
  assert.equal(windowRegistered.operation, "upsert-window");
  assert.equal(windowRegistered.node.contextId, "context-rust");
  assert.equal(windowRegistered.node.surfaceBindingId, "surface-editor");

  const windowRemoved = createSceneProjectionMutation({
    type: "window-unregistered",
    revision: 7,
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
  }, 14, "scene-window-remove");
  assert.equal(windowRemoved.operation, "remove-presentation");
  assert.equal(windowRemoved.layerId, "layer-runtime");

  const workspaceRemoved = createSceneProjectionMutation({
    type: "workspace-removed",
    revision: 8,
    workspaceId: "workspace-a",
    presentationId: "presentation-workspace-a",
  }, 15, "scene-workspace-remove");
  assert.equal(workspaceRemoved.operation, "remove-presentation");
  assert.equal(workspaceRemoved.layerId, "layer-workspace");

  assert.equal(createSceneProjectionMutation({
    type: "workspace-created",
    revision: 5,
    workspaceId: "workspace-a",
    presentationId: "presentation-workspace-a",
  }, -1, "invalid-revision"), undefined);
  assert.equal(createSceneProjectionMutation({
    type: "workspace-created",
    revision: 5,
    workspaceId: "workspace-a",
    presentationId: "presentation-workspace-a",
  }, 12, "invalid mutation id"), undefined);

  const snapshot = registry.snapshot();
  assert.equal(snapshot.windows.length, 1);
  assert.equal(snapshot.windows[0].workspaceId, "workspace-b");
  assert.equal(snapshot.windows[0].contextId, "context-rust");
});

test("switching Workspace changes navigation only, never assignment or Context", () => {
  const registry = new WorkspaceRegistry();
  createTwoWorkspaces(registry);
  registry.registerWindow({
    windowId: "window-terminal",
    presentationId: "presentation-window-terminal",
    workspaceId: "workspace-a",
    contextId: "context-python",
    surfaceBindingId: "surface-terminal",
  }, 2);
  const revisionBeforeSwitch = registry.revision;

  const switched = registry.switchWorkspace("workspace-b");
  assert.equal(switched.accepted, true);
  assert.equal(switched.changed, true);
  assert.equal(switched.revision, revisionBeforeSwitch);
  assert.equal(switched.navigationRevision, 1);
  assert.equal(registry.snapshot().activeWorkspaceId, "workspace-b");
  assert.equal(registry.snapshot().windows[0].workspaceId, "workspace-a");
  assert.equal(registry.snapshot().windows[0].contextId, "context-python");

  const repeated = registry.switchWorkspace("workspace-b");
  assert.equal(repeated.accepted, true);
  assert.equal(repeated.changed, false);
  assert.equal(repeated.navigationRevision, 1);
});

test("stale revisions, missing Workspaces and duplicate identities are rejected", () => {
  const registry = new WorkspaceRegistry();
  assert.equal(registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0).accepted, true);
  assert.equal(registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 0).reason, "revision-conflict");
  assert.equal(registry.registerWindow({
    windowId: "window-orphan",
    contextId: "context-orphan",
    presentationId: "presentation-window-orphan",
    workspaceId: "workspace-missing",
    surfaceBindingId: "surface-orphan",
  }, 1).reason, "not-found");

  const first = registry.registerWindow({
    windowId: "window-one",
    contextId: "context-one",
    presentationId: "presentation-window-one",
    workspaceId: "workspace-a",
    surfaceBindingId: "surface-one",
  }, 1);
  assert.equal(first.accepted, true);
  assert.equal(registry.registerWindow({
    windowId: "window-two",
    contextId: "context-two",
    presentationId: "presentation-window-two",
    workspaceId: "workspace-a",
    surfaceBindingId: "surface-one",
  }, 2).reason, "already-exists");
  assert.equal(registry.moveWindow("window-one", "workspace-a", 2).reason, "already-assigned");
});

test("Workspace removal is blocked while assigned Windows remain", () => {
  const registry = new WorkspaceRegistry();
  assert.equal(registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0).accepted, true);
  registry.registerWindow({
    windowId: "window-one",
    contextId: "context-one",
    presentationId: "presentation-window-one",
    workspaceId: "workspace-a",
    surfaceBindingId: "surface-one",
  }, 1);
  assert.equal(registry.removeWorkspace("workspace-a", 2).reason, "in-use");

  assert.equal(registry.unregisterWindow("window-one", 2).accepted, true);
  const removed = registry.removeWorkspace("workspace-a", 3);
  assert.equal(removed.accepted, true);
  assert.equal(registry.snapshot().workspaces.length, 0);
});

test("snapshot collections and records are immutable projections", () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  const snapshot = registry.snapshot();
  assert.equal(Object.isFrozen(snapshot), true);
  assert.equal(Object.isFrozen(snapshot.workspaces), true);
  assert.equal(Object.isFrozen(snapshot.workspaces[0]), true);
});


test("domain events are readable in revision order and exclude navigation changes", () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  registry.switchWorkspace("workspace-a");
  registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 1);
  const batch = registry.readEvents(0);
  assert.equal(batch.gap, false);
  assert.equal(batch.oldestAvailableRevision, 1);
  assert.equal(batch.latestRevision, 2);
  assert.deepEqual(batch.events.map((event) => event.type), [
    "workspace-created",
    "workspace-created",
  ]);
  assert.deepEqual(batch.events.map((event) => event.revision), [1, 2]);
  assert.equal(Object.isFrozen(batch), true);
  assert.equal(Object.isFrozen(batch.events), true);
});

test("bounded event history reports a gap rather than silently omitting mutations", () => {
  const registry = new WorkspaceRegistry();
  let revision = 0;
  for (let index = 0; index < 2049; index += 1) {
    const created = registry.createWorkspace(
      "workspace-reused",
      "presentation-reused",
      "Reusable",
      revision,
    );
    assert.equal(created.accepted, true);
    revision = created.revision;
    const removed = registry.removeWorkspace("workspace-reused", revision);
    assert.equal(removed.accepted, true);
    revision = removed.revision;
  }

  const stale = registry.readEvents(0);
  assert.equal(stale.gap, true);
  assert.equal(stale.events.length, WorkspaceRegistry.EVENT_HISTORY_LIMIT);
  assert.equal(stale.oldestAvailableRevision, 3);
  assert.equal(stale.latestRevision, 4098);

  const current = registry.readEvents(3);
  assert.equal(current.gap, false);
  assert.equal(current.events[0].revision, 4);
  assert.equal(current.events.at(-1).revision, 4098);
});

test("event cursors reject negative, unsafe and future revisions", () => {
  const registry = new WorkspaceRegistry();
  assert.throws(() => registry.readEvents(-1), /non-negative safe integer/);
  assert.throws(() => registry.readEvents(Number.MAX_SAFE_INTEGER + 1), /non-negative safe integer/);
  assert.throws(() => registry.readEvents(1), /ahead of the domain revision/);
});


test("contiguous domain events become ordered scene mutations on an independent revision", () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 1);
  registry.registerWindow({
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
    workspaceId: "workspace-a",
    contextId: "context-rust",
    surfaceBindingId: "surface-editor",
  }, 2);
  registry.moveWindow("window-editor", "workspace-b", 3);
  registry.unregisterWindow("window-editor", 4);
  registry.removeWorkspace("workspace-a", 5);

  const batch = registry.readEvents(0);
  const plan = createSceneProjectionBatch(batch, 20);
  assert.equal(plan.kind, "mutations");
  if (plan.kind !== "mutations") return;
  assert.equal(plan.domainRevision, 6);
  assert.equal(plan.sceneRevision, 20);
  assert.deepEqual(plan.mutations.map((mutation) => mutation.expectedRevision), [
    20, 21, 22, 23, 24, 25,
  ]);
  assert.deepEqual(plan.mutations.map((mutation) => mutation.operation), [
    "upsert-workspace",
    "upsert-workspace",
    "upsert-window",
    "move-window-workspace",
    "remove-presentation",
    "remove-presentation",
  ]);
  assert.equal(plan.mutations[2].node.contextId, "context-rust");
  assert.equal(plan.mutations[3].workspaceId, "workspace-b");
  assert.equal(plan.mutations[5].presentationId, "presentation-workspace-a");
});

test("projection batch requires a full snapshot after a history gap or missing event", () => {
  const registry = new WorkspaceRegistry();
  let revision = 0;
  for (let index = 0; index < 2049; index += 1) {
    const created = registry.createWorkspace(
      "workspace-reused",
      "presentation-reused",
      "Reusable",
      revision,
    );
    revision = created.revision;
    const removed = registry.removeWorkspace("workspace-reused", revision);
    revision = removed.revision;
  }
  const stale = createSceneProjectionBatch(registry.readEvents(0), 100);
  assert.equal(stale.kind, "snapshot-required");
  if (stale.kind === "snapshot-required") assert.equal(stale.reason, "history-gap");

  const retained = registry.readEvents(3);
  const missingEvent = {
    ...retained,
    events: retained.events.slice(1),
  };
  const gap = createSceneProjectionBatch(missingEvent, 100);
  assert.equal(gap.kind, "snapshot-required");
  if (gap.kind === "snapshot-required") assert.equal(gap.reason, "event-gap");
});

test("projection batch rejects unsafe scene revisions", () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  const plan = createSceneProjectionBatch(
    registry.readEvents(0),
    Number.MAX_SAFE_INTEGER,
  );
  assert.equal(plan.kind, "snapshot-required");
  if (plan.kind === "snapshot-required") assert.equal(plan.reason, "invalid-scene-revision");
});
