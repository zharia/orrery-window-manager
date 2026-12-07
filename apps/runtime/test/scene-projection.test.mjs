import assert from "node:assert/strict";
import test from "node:test";
import {
  createWorkspaceDomainProjection,
  SceneProjectionCoordinator,
} from "../dist/scene-projection.js";
import { WorkspaceRegistry } from "../dist/workspaces.js";

function createLifecycle(registry) {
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
}

const IDENTITY = [
  1, 0, 0, 0,
  0, 1, 0, 0,
  0, 0, 1, 0,
  0, 0, 0, 1,
];

function sceneSnapshotFor(projection, revision, { omitWindows = false } = {}) {
  const transform = { space: "parent-local", matrix: IDENTITY };
  return {
    contractVersion: 2,
    sceneId: projection.sceneId,
    revision,
    coordinateConvention: {
      linearUnit: "meters",
      upAxis: "Y",
      matrixConvention: "openusd-gf-row-major-row-vector",
      handedness: "right",
      worldFrame: "orrery-world-v1",
      surfaceFrame: "wayland-surface-local",
      outputFrame: "wayland-output-logical",
      viewportFrame: "presentation-viewport",
      workspaceFrame: "workspace-local",
    },
    layers: [
      { layerId: "layer-workspace", kind: "workspace", ownerId: projection.sceneId, writable: true, persistent: true },
      { layerId: "layer-runtime", kind: "runtime-projection", ownerId: projection.sceneId, writable: false, persistent: false },
      { layerId: "layer-user", kind: "user-override", ownerId: "user-default", writable: true, persistent: true },
      { layerId: "layer-session", kind: "session", ownerId: "session-current", writable: true, persistent: false },
    ],
    frameMappings: [],
    nodes: [
      ...projection.workspaces.map((workspace) => ({
        kind: "workspace",
        workspaceId: workspace.workspaceId,
        presentationId: workspace.presentationId,
        transform,
        defaultView: {
          transform: {
            space: "parent-local",
            matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 5, 1],
          },
          projection: "perspective",
          focalLengthMm: 50,
          horizontalApertureMm: 36,
          verticalApertureMm: 24,
          clippingRangeMeters: [0.1, 10000],
        },
        visible: true,
      })),
      ...(omitWindows ? [] : projection.windows.map((window) => ({
        kind: "window",
        windowId: window.windowId,
        workspaceId: window.workspaceId,
        contextId: window.contextId,
        presentationId: window.presentationId,
        surfaceBindingId: window.surfaceBindingId,
        transform,
        visible: true,
      }))),
    ],
  };
}

function acceptingPort(sceneId = "scene-test", initialRevision = 0) {
  let revision = initialRevision;
  const mutations = [];
  return {
    mutations,
    async applyMutation(mutation) {
      mutations.push(mutation);
      const previousRevision = revision;
      revision += 1;
      return { accepted: true, sceneId, previousRevision, revision };
    },
  };
}

test("coordinator applies ordered domain events and advances independent cursors only on acknowledgement", async () => {
  const registry = new WorkspaceRegistry();
  createLifecycle(registry);
  const port = acceptingPort("scene-test", 40);
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 40,
  });

  const result = await coordinator.drain();
  assert.equal(result.kind, "applied");
  assert.equal(result.mutationCount, 6);
  assert.equal(result.domainRevision, 6);
  assert.equal(result.sceneRevision, 46);
  assert.deepEqual(port.mutations.map((mutation) => mutation.operation), [
    "upsert-workspace",
    "upsert-workspace",
    "upsert-window",
    "move-window-workspace",
    "remove-presentation",
    "remove-presentation",
  ]);
  assert.deepEqual(port.mutations.map((mutation) => mutation.expectedRevision), [
    40, 41, 42, 43, 44, 45,
  ]);
  assert.equal((await coordinator.drain()).kind, "idle");
});

test("coordinator stops at explicit scene rejection and requires snapshot reconciliation", async () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 1);
  let revision = 0;
  let calls = 0;
  const port = {
    async applyMutation() {
      calls += 1;
      const previousRevision = revision;
      if (calls === 2) {
        return {
          accepted: false,
          sceneId: "scene-test",
          previousRevision,
          revision,
          reason: "composition-failed",
        };
      }
      revision += 1;
      return { accepted: true, sceneId: "scene-test", previousRevision, revision };
    },
  };
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 0,
  });

  const rejected = await coordinator.drain();
  assert.equal(rejected.kind, "reconciliation-required");
  assert.equal(rejected.reason, "scene-rejected");
  assert.equal(rejected.rejectedReason, "composition-failed");
  assert.equal(rejected.mutationCount, 1);
  assert.equal(rejected.domainRevision, 1);
  assert.equal(rejected.sceneRevision, 1);
  assert.equal((await coordinator.drain()).kind, "blocked");
  assert.equal(calls, 2);

  coordinator.reconcileAfterSnapshot(2, 9);
  const idle = await coordinator.drain();
  assert.equal(idle.kind, "idle");
  assert.equal(idle.domainRevision, 2);
  assert.equal(idle.sceneRevision, 9);
});

test("ambiguous transport outcome blocks replay until an external snapshot is reconciled", async () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  let calls = 0;
  const port = {
    async applyMutation() {
      calls += 1;
      throw new Error("connection lost after write");
    },
  };
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 7,
  });

  const uncertain = await coordinator.drain();
  assert.equal(uncertain.kind, "reconciliation-required");
  assert.equal(uncertain.reason, "transport-outcome-unknown");
  assert.equal(uncertain.domainRevision, 0);
  assert.equal(uncertain.sceneRevision, 7);
  assert.equal((await coordinator.drain()).kind, "blocked");
  assert.equal(calls, 1);

  coordinator.reconcileAfterSnapshot(1, 8);
  assert.equal((await coordinator.drain()).kind, "idle");
});

test("coordinator refuses to incrementally project a truncated domain journal", async () => {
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
  const port = acceptingPort();
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 0,
  });

  const result = await coordinator.drain();
  assert.equal(result.kind, "reconciliation-required");
  assert.equal(result.reason, "history-gap");
  assert.equal(port.mutations.length, 0);
});


test("authoritative Workspace snapshots produce domain-only projections without inventing scene state", () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 1);
  registry.registerWindow({
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
    workspaceId: "workspace-b",
    contextId: "context-rust",
    surfaceBindingId: "surface-editor",
  }, 2);
  const domainSnapshot = registry.snapshot();
  const projection = createWorkspaceDomainProjection(domainSnapshot, "scene-test");

  assert.equal(projection.domainRevision, 3);
  assert.equal(domainSnapshot.revision, 3);
  assert.equal(projection.workspaces.length, 2);
  assert.equal(projection.windows.length, 1);
  assert.equal(projection.windows[0].workspaceId, "workspace-b");
  assert.equal(projection.windows[0].contextId, "context-rust");
  assert.equal(projection.windows[0].surfaceBindingId, "surface-editor");
  assert.equal("transform" in projection.windows[0], false);
  assert.equal("visible" in projection.windows[0], false);
  assert.equal(Object.isFrozen(projection), true);
  assert.equal(Object.isFrozen(projection.workspaces), true);
  assert.equal(Object.isFrozen(projection.windows[0]), true);
});


test("snapshot reconciliation merges Node domain facts and validates the returned USD snapshot", async () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  registry.registerWindow({
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
    workspaceId: "workspace-a",
    contextId: "context-rust",
    surfaceBindingId: "surface-editor",
  }, 1);
  let receivedProjection;
  const port = {
    async applyMutation() {
      throw new Error("no incremental mutation expected");
    },
    async reconcileDomainProjection(projection) {
      receivedProjection = projection;
      return sceneSnapshotFor(projection, 23);
    },
  };
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 0,
  });

  const result = await coordinator.reconcileFromAuthoritativeSnapshot();
  assert.equal(result.kind, "reconciled");
  assert.equal(result.domainRevision, 2);
  assert.equal(result.sceneRevision, 23);
  assert.equal(receivedProjection.domainRevision, 2);
  assert.equal("transform" in receivedProjection.windows[0], false);
  assert.equal((await coordinator.drain()).kind, "idle");
});

test("snapshot reconciliation rejects a USD snapshot that omits a managed Window", async () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  registry.registerWindow({
    windowId: "window-editor",
    presentationId: "presentation-window-editor",
    workspaceId: "workspace-a",
    contextId: "context-rust",
    surfaceBindingId: "surface-editor",
  }, 1);
  const port = {
    async applyMutation() {
      throw new Error("no incremental mutation expected");
    },
    async reconcileDomainProjection(projection) {
      return sceneSnapshotFor(projection, 9, { omitWindows: true });
    },
  };
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 0,
  });

  const result = await coordinator.reconcileFromAuthoritativeSnapshot();
  assert.equal(result.kind, "reconciliation-required");
  assert.equal(result.reason, "invalid-acknowledgement");
  assert.equal((await coordinator.drain()).kind, "blocked");
});


test("domain events committed during snapshot reconciliation remain available for incremental delivery", async () => {
  const registry = new WorkspaceRegistry();
  registry.createWorkspace("workspace-a", "presentation-workspace-a", "A", 0);
  let sceneRevision = 30;
  const port = {
    async reconcileDomainProjection(projection) {
      registry.createWorkspace("workspace-b", "presentation-workspace-b", "B", 1);
      return sceneSnapshotFor(projection, sceneRevision);
    },
    async applyMutation(mutation) {
      const previousRevision = sceneRevision;
      sceneRevision += 1;
      assert.equal(mutation.expectedRevision, previousRevision);
      return {
        accepted: true,
        sceneId: "scene-test",
        previousRevision,
        revision: sceneRevision,
      };
    },
  };
  const coordinator = new SceneProjectionCoordinator({
    registry,
    port,
    sceneId: "scene-test",
    domainRevision: 0,
    sceneRevision: 0,
  });

  const reconciled = await coordinator.reconcileFromAuthoritativeSnapshot();
  assert.equal(reconciled.kind, "reconciled");
  assert.equal(reconciled.domainRevision, 1);
  assert.equal(registry.revision, 2);

  const drained = await coordinator.drain();
  assert.equal(drained.kind, "applied");
  assert.equal(drained.domainRevision, 2);
  assert.equal(drained.sceneRevision, 31);
});
