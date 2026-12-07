import test from "node:test";
import assert from "node:assert/strict";
import {
  isSpatialIndexSnapshotDescriptor,
  isSpatialQuery,
  isSpatialQueryRequest,
  isSpatialQueryResponse,
} from "../dist/spatial.js";

const snapshot = {
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 7,
  indexGeneration: 3,
  coordinateFrame: "orrery-world-v1",
  linearUnit: "meters",
  complete: true,
  entityCount: 120,
  pointCount: 24,
  volumeGridCount: 2,
};

const plane = (normal, distanceMeters) => ({ normal, distanceMeters });

test("accepts complete revisioned spatial index descriptors", () => {
  assert.equal(isSpatialIndexSnapshotDescriptor(snapshot), true);
  assert.equal(isSpatialIndexSnapshotDescriptor({ ...snapshot, complete: false }), false);
  assert.equal(isSpatialIndexSnapshotDescriptor({ ...snapshot, indexGeneration: 0 }), false);
  assert.equal(isSpatialIndexSnapshotDescriptor({ ...snapshot, coordinateFrame: "usd-stage" }), false);
});

test("validates bounded AABB and nearest-point queries", () => {
  assert.equal(isSpatialQuery({
    kind: "aabb-range",
    bounds: { min: [-1, -1, -1], max: [1, 1, 1] },
    limit: 64,
  }), true);
  assert.equal(isSpatialQuery({
    kind: "aabb-range",
    bounds: { min: [1, 0, 0], max: [0, 1, 1] },
    limit: 64,
  }), false);
  assert.equal(isSpatialQuery({
    kind: "nearest-points",
    center: [0, 0, 0],
    radiusMeters: 25,
    limit: 16,
  }), true);
  assert.equal(isSpatialQuery({
    kind: "nearest-points",
    center: [0, 0, 0],
    radiusMeters: -1,
    limit: 16,
  }), false);
});

test("validates unit ray directions and six inward frustum planes", () => {
  assert.equal(isSpatialQuery({
    kind: "ray",
    origin: [0, 0, 5],
    direction: [0, 0, -1],
    maxDistanceMeters: 100,
    limit: 32,
  }), true);
  assert.equal(isSpatialQuery({
    kind: "ray",
    origin: [0, 0, 5],
    direction: [0, 0, -2],
    maxDistanceMeters: 100,
    limit: 32,
  }), false);

  const planes = [
    plane([1, 0, 0], 10),
    plane([-1, 0, 0], 10),
    plane([0, 1, 0], 10),
    plane([0, -1, 0], 10),
    plane([0, 0, 1], 10),
    plane([0, 0, -1], 10),
  ];
  assert.equal(isSpatialQuery({ kind: "frustum", planes, limit: 100 }), true);
  assert.equal(isSpatialQuery({ kind: "frustum", planes: planes.slice(1), limit: 100 }), false);
});

test("binds each query to an expected scene revision and index generation", () => {
  assert.equal(isSpatialQueryRequest({
    contractVersion: 1,
    requestId: "query-1",
    sceneId: "scene-main",
    expectedSceneRevision: 7,
    expectedIndexGeneration: 3,
    query: {
      kind: "nearest-points",
      center: [0, 0, 0],
      radiusMeters: 10,
      limit: 8,
    },
  }), true);
  assert.equal(isSpatialQueryRequest({
    contractVersion: 1,
    requestId: "query-2",
    sceneId: "scene-main",
    expectedSceneRevision: 7,
    expectedIndexGeneration: 0,
    query: { kind: "aabb-range", bounds: { min: [0, 0, 0], max: [1, 1, 1] }, limit: 8 },
  }), false);
});

test("rejects duplicate result identities and matches on stale responses", () => {
  const response = {
    contractVersion: 1,
    requestId: "query-1",
    sceneId: "scene-main",
    sceneRevision: 7,
    indexGeneration: 3,
    status: "ok",
    matches: [{ entityId: "window-a" }, { entityId: "window-b", distanceMeters: 2.5 }],
  };
  assert.equal(isSpatialQueryResponse(response), true);
  assert.equal(isSpatialQueryResponse({
    ...response,
    matches: [{ entityId: "window-a" }, { entityId: "window-a" }],
  }), false);
  assert.equal(isSpatialQueryResponse({
    ...response,
    status: "stale-scene",
  }), false);
});
