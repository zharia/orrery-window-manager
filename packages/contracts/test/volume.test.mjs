import test from "node:test";
import assert from "node:assert/strict";
import { isVolumeAssetDescriptor } from "../dist/volume.js";

const descriptor = {
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 4,
  volumeEntityId: "volume-fog-1",
  assetUri: "assets/fog/fog.vdb",
  assetSha256: "a".repeat(64),
  gridName: "density",
  fieldType: "float",
  semantic: "density",
  gridClass: "fog-volume",
  boundsWorldMeters: { min: [-2, -2, -2], max: [2, 2, 2] },
  indexToWorld: [
    0.25, 0, 0, 0,
    0, 0.25, 0, 0,
    0, 0, 0.25, 0,
    0, 0, 0, 1,
  ],
  voxelSizeMeters: 0.25,
};

test("accepts content-addressed sparse volume descriptors", () => {
  assert.equal(isVolumeAssetDescriptor(descriptor), true);
});

test("rejects unsafe paths, malformed bounds, singular transforms and invalid velocity type", () => {
  assert.equal(isVolumeAssetDescriptor({ ...descriptor, assetUri: "/etc/passwd" }), false);
  assert.equal(isVolumeAssetDescriptor({ ...descriptor, assetUri: "assets/../secret.vdb" }), false);
  assert.equal(isVolumeAssetDescriptor({
    ...descriptor,
    boundsWorldMeters: { min: [1, 0, 0], max: [0, 1, 1] },
  }), false);
  assert.equal(isVolumeAssetDescriptor({
    ...descriptor,
    indexToWorld: [
      0, 0, 0, 0,
      0, 0, 0, 0,
      0, 0, 0, 0,
      0, 0, 0, 1,
    ],
  }), false);
  assert.equal(isVolumeAssetDescriptor({ ...descriptor, semantic: "velocity" }), false);
});
