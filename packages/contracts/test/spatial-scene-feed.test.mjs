import assert from "node:assert/strict";
import test from "node:test";
import { createSpatialSceneIndexBuildInput, isSpatialSceneFeedConsistent, isSpatialSceneFeedSnapshot } from "../dist/spatial-scene-feed.js";

const valid = {
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 12,
  feedSequence: 4,
  complete: true,
  entities: [
    {
      entityId: "window-1",
      bounds: { min: [0, 0, 0], max: [1.2, 0.8, 0.01] },
      visible: true,
      surface: { bindingId: "surface-1", surfaceRevision: 8, mappingId: "map-1" },
    },
    {
      entityId: "usd-entity-1",
      bounds: { min: [-2, -1, -3], max: [2, 1, 3] },
      visible: false,
    },
  ],
};

test("accepts a complete revision-coherent spatial scene feed", () => {
  assert.equal(isSpatialSceneFeedSnapshot(valid), true);
});

test("rejects incomplete feeds and unsafe sequence values", () => {
  assert.equal(isSpatialSceneFeedSnapshot({ ...valid, complete: false }), false);
  assert.equal(isSpatialSceneFeedSnapshot({ ...valid, feedSequence: 0 }), false);
  assert.equal(isSpatialSceneFeedSnapshot({ ...valid, sceneRevision: Number.MAX_SAFE_INTEGER + 1 }), false);
});

test("rejects duplicate entity identities and surface bindings", () => {
  assert.equal(isSpatialSceneFeedSnapshot({
    ...valid, entities: [valid.entities[0], valid.entities[0]],
  }), false);
  assert.equal(isSpatialSceneFeedSnapshot({
    ...valid,
    entities: [
      valid.entities[0],
      { ...valid.entities[1], surface: valid.entities[0].surface },
    ],
  }), false);
});

test("rejects malformed bounds and malformed surface revision pairs", () => {
  assert.equal(isSpatialSceneFeedSnapshot({
    ...valid, entities: [{ ...valid.entities[0], bounds: { min: [2, 0, 0], max: [1, 1, 1] } }],
  }), false);
  assert.equal(isSpatialSceneFeedSnapshot({
    ...valid,
    entities: [{ ...valid.entities[0], surface: { ...valid.entities[0].surface, surfaceRevision: 0 } }],
  }), false);
  assert.equal(isSpatialSceneFeedSnapshot({
    ...valid, entities: [{ ...valid.entities[0], bounds: { min: [0, 0, NaN], max: [1, 1, 1] } }],
  }), false);
});


const matchingScene = {
  sceneId: "scene-main",
  revision: 12,
  frameMappings: [{
    mappingId: "map-1",
    ownerId: "surface-1",
    sourceFrame: "wayland-surface-local",
    targetFrame: "orrery-world-v1",
    sourceUnitsPerMeter: 1000,
    matrix: [0.001, 0, 0, 0, 0, -0.001, 0, 0, 0, 0, 0.001, 0, 0, 0, 0, 1],
  }],
  nodes: [{ kind: "window", surfaceBindingId: "surface-1" }],
};

const matchingGeometry = [{
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 12,
  surfaceBindingId: "surface-1",
  surfaceRevision: 8,
  mappingId: "map-1",
  logicalWidth: 1200,
  logicalHeight: 800,
  surfaceTreeBounds: { x: -4, y: 0, width: 1204, height: 800 },
  committed: true,
}];

test("joins feed, scene mapping and committed surface geometry at one revision", () => {
  assert.equal(isSpatialSceneFeedConsistent(valid, matchingScene, matchingGeometry), true);
});

test("rejects stale scene, wrong mapping owner and mismatched surface revision", () => {
  assert.equal(isSpatialSceneFeedConsistent(valid, { ...matchingScene, revision: 11 }, matchingGeometry), false);
  const wrongOwner = {
    ...matchingScene,
    frameMappings: [{ ...matchingScene.frameMappings[0], ownerId: "another-surface" }],
  };
  assert.equal(isSpatialSceneFeedConsistent(valid, wrongOwner, matchingGeometry), false);
  const staleGeometry = [{ ...matchingGeometry[0], surfaceRevision: 7 }];
  assert.equal(isSpatialSceneFeedConsistent(valid, matchingScene, staleGeometry), false);
});

test("rejects a surface binding not present in the composed window projection", () => {
  assert.equal(isSpatialSceneFeedConsistent(valid, { ...matchingScene, nodes: [] }, matchingGeometry), false);
});


test("creates deterministic native build input from a coherent feed", () => {
  const input = createSpatialSceneIndexBuildInput(valid, matchingScene, matchingGeometry);
  assert.deepEqual(input, {
    sceneId: "scene-main",
    sceneRevision: 12,
    indexGeneration: 4,
    records: [{
      entityId: "window-1",
      min: [0, 0, 0],
      max: [1.2, 0.8, 0.01],
    }],
  });
  assert.equal(Object.isFrozen(input), true);
  assert.equal(Object.isFrozen(input.records), true);
  assert.equal(Object.isFrozen(input.records[0].min), true);
  assert.equal(createSpatialSceneIndexBuildInput(valid, { ...matchingScene, revision: 11 }, matchingGeometry), undefined);
});

test("does not index invisible entities but preserves their canonical source", () => {
  const hiddenOnly = {
    ...valid,
    entities: [{ ...valid.entities[1] }],
  };
  const input = createSpatialSceneIndexBuildInput(hiddenOnly, matchingScene, matchingGeometry);
  assert.equal(input.indexGeneration, 4);
  assert.deepEqual(input.records, []);
});
