import test from "node:test";
import assert from "node:assert/strict";
import { isSpatialSurfaceGeometrySnapshot } from "../dist/spatial-surface-geometry.js";

const valid = {
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 8,
  surfaceBindingId: "surface-generation-1-sequence-7",
  surfaceRevision: 12,
  mappingId: "mapping-surface-generation-1-sequence-7",
  logicalWidth: 1280,
  logicalHeight: 720,
  surfaceTreeBounds: { x: -12, y: 0, width: 1292, height: 720 },
  committed: true,
};

test("accepts committed, revision-paired logical surface geometry", () => {
  assert.equal(isSpatialSurfaceGeometrySnapshot(valid), true);
});

test("rejects missing dimensions, uncommitted geometry and invalid revisions", () => {
  assert.equal(isSpatialSurfaceGeometrySnapshot({ ...valid, logicalWidth: 0 }), false);
  assert.equal(isSpatialSurfaceGeometrySnapshot({ ...valid, logicalHeight: -1 }), false);
  assert.equal(isSpatialSurfaceGeometrySnapshot({
    ...valid,
    surfaceTreeBounds: { x: 0, y: 0, width: 0, height: 720 },
  }), false);
  assert.equal(isSpatialSurfaceGeometrySnapshot({ ...valid, committed: false }), false);
  assert.equal(isSpatialSurfaceGeometrySnapshot({ ...valid, surfaceRevision: 0 }), false);
  assert.equal(isSpatialSurfaceGeometrySnapshot({ ...valid, sceneRevision: -1 }), false);
});
