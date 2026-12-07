import test from "node:test";
import assert from "node:assert/strict";
import { isSceneMutation, isSceneSnapshot } from "../dist/scene.js";

const transform = { matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] };
const coordinateConvention = {
  linearUnit: "meters",
  upAxis: "Y",
  handedness: "right",
  worldFrame: "orrery-world-v1",
  surfaceFrame: "wayland-surface-local",
  outputFrame: "wayland-output-logical",
  viewportFrame: "presentation-viewport",
};
const layers = [
  { layerId: "workspace-main", kind: "workspace", ownerId: "workspace-1", writable: true, persistent: true },
  { layerId: "runtime", kind: "runtime-projection", ownerId: "runtime", writable: false, persistent: false },
  { layerId: "overrides", kind: "user-override", ownerId: "user-1", writable: true, persistent: true },
  { layerId: "session", kind: "session", ownerId: "session-1", writable: true, persistent: false },
];
const workspace = {
  kind: "workspace",
  workspaceId: "workspace-1",
  presentationId: "presentation-workspace-1",
  transform,
  visible: true,
};
const windowNode = {
  kind: "window",
  windowId: "window-1",
  workspaceId: "workspace-1",
  presentationId: "presentation-window-1",
  surfaceBindingId: "surface-binding-opaque-1",
  transform,
  visible: true,
};
const snapshot = {
  contractVersion: 1,
  sceneId: "scene-main",
  revision: 4,
  coordinateConvention,
  layers,
  nodes: [workspace, windowNode],
};

test("accepts a revisioned scene snapshot with explicit layer and frame policy", () => {
  assert.equal(isSceneSnapshot(snapshot), true);
});

test("rejects duplicate stable presentation IDs", () => {
  assert.equal(isSceneSnapshot({ ...snapshot, nodes: [workspace, { ...windowNode, presentationId: workspace.presentationId }] }), false);
});

test("rejects runtime projection layers that can be persisted or edited", () => {
  assert.equal(isSceneSnapshot({
    ...snapshot,
    layers: layers.map((layer) => layer.kind === "runtime-projection" ? { ...layer, writable: true } : layer),
  }), false);
});

test("rejects coordinate conventions that omit the declared surface frame", () => {
  assert.equal(isSceneSnapshot({
    ...snapshot,
    coordinateConvention: { ...coordinateConvention, surfaceFrame: "world" },
  }), false);
});

test("accepts typed upsert and removal mutations with expected revision", () => {
  assert.equal(isSceneMutation({
    mutationId: "mutation-1",
    expectedRevision: 4,
    layerId: "workspace-main",
    operation: "upsert-window",
    node: windowNode,
  }), true);
  assert.equal(isSceneMutation({
    mutationId: "mutation-2",
    expectedRevision: 4,
    layerId: "workspace-main",
    operation: "remove-presentation",
    presentationId: windowNode.presentationId,
  }), true);
});

test("rejects malformed matrices, negative revisions and mismatched node variants", () => {
  assert.equal(isSceneMutation({
    mutationId: "mutation-3",
    expectedRevision: -1,
    layerId: "workspace-main",
    operation: "upsert-window",
    node: windowNode,
  }), false);
  assert.equal(isSceneMutation({
    mutationId: "mutation-4",
    expectedRevision: 4,
    layerId: "workspace-main",
    operation: "upsert-workspace",
    node: windowNode,
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{ ...windowNode, transform: { matrix: [1, 2] } }],
  }), false);
});
