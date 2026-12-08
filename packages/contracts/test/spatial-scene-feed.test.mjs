import assert from "node:assert/strict";
import test from "node:test";
import { isSpatialSceneFeedSnapshot } from "../dist/spatial-scene-feed.js";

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
