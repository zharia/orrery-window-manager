import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  isSceneDomainProjection,
  isSceneMutation,
  isSceneMutationResult,
  isSceneSnapshot,
} from "../dist/scene.js";

const transform = { space: "parent-local", matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] };
const coordinateConvention = {
  linearUnit: "meters",
  upAxis: "Y",
  matrixConvention: "openusd-gf-row-major-row-vector",
  handedness: "right",
  worldFrame: "orrery-world-v1",
  surfaceFrame: "wayland-surface-local",
  outputFrame: "wayland-output-logical",
  viewportFrame: "presentation-viewport",
  workspaceFrame: "workspace-local",
};
const layers = [
  { layerId: "workspace-main", kind: "workspace", ownerId: "workspace-1", writable: true, persistent: true },
  { layerId: "runtime", kind: "runtime-projection", ownerId: "runtime", writable: false, persistent: false },
  { layerId: "overrides", kind: "user-override", ownerId: "user-1", writable: true, persistent: true },
  { layerId: "session", kind: "session", ownerId: "session-1", writable: true, persistent: false },
];
const defaultView = {
  transform: {
    space: "parent-local",
    matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 5, 1],
  },
  projection: "perspective",
  focalLengthMm: 50,
  horizontalApertureMm: 36,
  verticalApertureMm: 24,
  clippingRangeMeters: [0.1, 10000],
};
const workspace = {
  kind: "workspace",
  workspaceId: "workspace-1",
  presentationId: "presentation-workspace-1",
  transform,
  defaultView,
  visible: true,
};
const windowNode = {
  kind: "window",
  windowId: "window-1",
  workspaceId: "workspace-1",
  contextId: "context-python",
  presentationId: "presentation-window-1",
  surfaceBindingId: "surface-binding-opaque-1",
  transform,
  visible: true,
};
const snapshot = {
  contractVersion: 2,
  sceneId: "scene-main",
  revision: 4,
  coordinateConvention,
  frameMappings: [],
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
  assert.equal(isSceneMutation({
    mutationId: "mutation-move",
    expectedRevision: 4,
    layerId: "layer-runtime",
    operation: "move-window-workspace",
    presentationId: windowNode.presentationId,
    workspaceId: "workspace-2",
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
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{ ...windowNode, contextId: undefined }],
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{ ...windowNode, transform: { ...transform, space: "world" } }],
  }), false);
});


test("rejects windows without a Workspace and duplicate native bindings", () => {
  assert.equal(isSceneSnapshot({ ...snapshot, nodes: [{ ...windowNode, workspaceId: "missing-workspace" }] }), false);
  assert.equal(isSceneSnapshot({ ...snapshot, nodes: [workspace, windowNode, { ...windowNode, windowId: "window-2", presentationId: "presentation-window-2" }] }), false);
});

test("rejects duplicate Workspace and window domain identities", () => {
  assert.equal(isSceneSnapshot({ ...snapshot, nodes: [workspace, { ...workspace, presentationId: "presentation-workspace-2" }] }), false);
  assert.equal(isSceneSnapshot({ ...snapshot, nodes: [workspace, windowNode, { ...windowNode, windowId: windowNode.windowId, presentationId: "presentation-window-2", surfaceBindingId: "surface-binding-2" }] }), false);
});

test("requires durable Workspace and user-override layers", () => {
  assert.equal(isSceneSnapshot({
    ...snapshot,
    layers: layers.map((layer) => layer.kind === "workspace" ? { ...layer, persistent: false } : layer),
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    layers: layers.map((layer) => layer.kind === "user-override" ? { ...layer, persistent: false } : layer),
  }), false);
});

test("successful mutation results advance exactly one revision", () => {
  assert.equal(isSceneMutationResult({
    accepted: true,
    sceneId: "scene-main",
    previousRevision: 4,
    revision: 5,
  }), true);
  assert.equal(isSceneMutationResult({
    accepted: true,
    sceneId: "scene-main",
    previousRevision: 4,
    revision: 6,
  }), false);
});

test("rejected mutation results preserve revision and carry a reason", () => {
  assert.equal(isSceneMutationResult({
    accepted: false,
    sceneId: "scene-main",
    previousRevision: 4,
    revision: 4,
    reason: "revision-conflict",
  }), true);
  assert.equal(isSceneMutationResult({
    accepted: false,
    sceneId: "scene-main",
    previousRevision: 4,
    revision: 5,
    reason: "invalid-mutation",
  }), false);
  assert.equal(isSceneMutationResult({
    accepted: false,
    sceneId: "scene-main",
    previousRevision: 4,
    revision: 4,
  }), false);
});


test("rejects coordinate conventions that diverge from the canonical Y-up OpenUSD matrix convention", () => {
  assert.equal(isSceneSnapshot({
    ...snapshot,
    coordinateConvention: { ...coordinateConvention, upAxis: "Z" },
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    coordinateConvention: { ...coordinateConvention, matrixConvention: "column-major-column-vector" },
  }), false);
});


const openUsdSnapshotFixture = JSON.parse(
  readFileSync(new URL("./fixtures/openusd-scene-v2.json", import.meta.url), "utf8"),
);

test("accepts the OpenUSD Python adapter snapshot as the shared SceneSnapshot v2 contract", () => {
  assert.equal(isSceneSnapshot(openUsdSnapshotFixture), true);
});


test("rejects Workspace move projections with missing stable identity", () => {
  assert.equal(isSceneMutation({
    mutationId: "mutation-move-invalid",
    expectedRevision: 4,
    layerId: "layer-runtime",
    operation: "move-window-workspace",
    presentationId: windowNode.presentationId,
    workspaceId: "",
  }), false);
});


test("accepts explicit per-output pixel-to-world frame calibration", () => {
  const mapping = {
    mappingId: "frame-map-DP-1",
    ownerId: "output-DP-1",
    sourceFrame: "wayland-output-logical",
    targetFrame: "orrery-world-v1",
    sourceUnitsPerMeter: 1000,
    matrix: [
      0.001, 0, 0, 0,
      0, -0.001, 0, 0,
      0, 0, 1, 0,
      2, 3, 0, 1,
    ],
  };
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [mapping] }), true);
});

test("rejects missing, non-finite or non-positive frame calibration", () => {
  const mapping = {
    mappingId: "frame-map-DP-1",
    ownerId: "output-DP-1",
    sourceFrame: "wayland-output-logical",
    targetFrame: "orrery-world-v1",
    sourceUnitsPerMeter: 0,
    matrix: transform.matrix,
  };
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [mapping] }), false);
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [{ ...mapping, sourceUnitsPerMeter: Number.NaN }] }), false);
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [{ ...mapping, sourceUnitsPerMeter: 1000, matrix: [1, 2] }] }), false);
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [{ ...mapping, sourceUnitsPerMeter: 1000, matrix: transform.matrix }] }), false);
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [{ ...mapping, sourceUnitsPerMeter: Number.MIN_VALUE }] }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    frameMappings: [{
      ...mapping,
      matrix: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    }],
  }), false);
});

test("rejects duplicate frame mapping identities", () => {
  const mapping = {
    mappingId: "frame-map-DP-1",
    ownerId: "output-DP-1",
    sourceFrame: "wayland-output-logical",
    targetFrame: "orrery-world-v1",
    sourceUnitsPerMeter: 1000,
    matrix: transform.matrix,
  };
  assert.equal(isSceneSnapshot({ ...snapshot, frameMappings: [mapping, mapping] }), false);
});


test("requires explicit frameMappings instead of inferring a global pixel scale", () => {
  const { frameMappings: _frameMappings, ...withoutMappings } = snapshot;
  assert.equal(isSceneSnapshot(withoutMappings), false);
});


test("accepts a Window projection whose Context attribution is not yet reliable", () => {
  const { contextId: _contextId, ...unattributedWindow } = windowNode;
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [workspace, unattributedWindow],
  }), true);
});


const sceneDomainProjectionFixture = JSON.parse(
  readFileSync(new URL("./fixtures/scene-domain-projection-v1.json", import.meta.url), "utf8"),
);

test("accepts the shared Node-to-OpenUSD domain projection fixture", () => {
  assert.equal(isSceneDomainProjection(sceneDomainProjectionFixture), true);
});

test("rejects incomplete or inconsistent domain projections", () => {
  assert.equal(isSceneDomainProjection({
    ...sceneDomainProjectionFixture,
    windows: [{
      ...sceneDomainProjectionFixture.windows[0],
      workspaceId: "workspace-missing",
    }],
  }), false);
  assert.equal(isSceneDomainProjection({
    ...sceneDomainProjectionFixture,
    windows: [{
      ...sceneDomainProjectionFixture.windows[0],
      contextId: undefined,
    }],
  }), false);
  assert.equal(isSceneDomainProjection({
    ...sceneDomainProjectionFixture,
    windows: [
      sceneDomainProjectionFixture.windows[0],
      { ...sceneDomainProjectionFixture.windows[0], windowId: "window-2" },
    ],
  }), false);
  assert.equal(isSceneDomainProjection({
    ...sceneDomainProjectionFixture,
    domainRevision: Number.MAX_SAFE_INTEGER + 1,
  }), false);
});


test("rejects Workspace views with invalid camera optics or clipping ranges", () => {
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{ ...workspace, defaultView: { ...defaultView, focalLengthMm: 0 } }, windowNode],
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{ ...workspace, defaultView: { ...defaultView, clippingRangeMeters: [10, 1] } }, windowNode],
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{ ...workspace, defaultView: { ...defaultView, transform: { ...transform, space: "world" } } }, windowNode],
  }), false);
  assert.equal(isSceneSnapshot({
    ...snapshot,
    nodes: [{
      ...workspace,
      defaultView: {
        ...defaultView,
        transform: {
          space: "parent-local",
          matrix: [2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 5, 1],
        },
      },
    }, windowNode],
  }), false);
});

test("rejects coordinate conventions without the Workspace-local frame", () => {
  const { workspaceFrame: _workspaceFrame, ...incomplete } = coordinateConvention;
  assert.equal(isSceneSnapshot({ ...snapshot, coordinateConvention: incomplete }), false);
});
