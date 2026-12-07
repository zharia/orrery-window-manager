import test from "node:test";
import assert from "node:assert/strict";
import { createSceneProjectionMutation, WorkspaceRegistry } from "../dist/workspaces.js";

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
  assert.equal(createSceneProjectionMutation({
    type: "workspace-created",
    revision: 5,
    workspaceId: "workspace-a",
    presentationId: "presentation-workspace-a",
  }, 12, "not-a-move"), undefined);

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
    presentationId: "presentation-window-orphan",
    workspaceId: "workspace-missing",
    surfaceBindingId: "surface-orphan",
  }, 1).reason, "not-found");

  const first = registry.registerWindow({
    windowId: "window-one",
    presentationId: "presentation-window-one",
    workspaceId: "workspace-a",
    surfaceBindingId: "surface-one",
  }, 1);
  assert.equal(first.accepted, true);
  assert.equal(registry.registerWindow({
    windowId: "window-two",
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
