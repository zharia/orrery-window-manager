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

test("rejects host paths, URLs, traversal and URI control syntax", () => {
  for (const assetUri of [
    "/etc/passwd",
    "C:/volume.vdb",
    "\\\\server\\\\volume.vdb",
    "assets/../secret.vdb",
    "assets/%2e%2e/secret.vdb",
    "assets/%2Fsecret.vdb",
    "https://example.invalid/volume.vdb",
    "assets/volume.vdb?download=1",
    "assets/volume.vdb#grid",
    "assets\\\\fog\\\\volume.vdb",
    "assets/volume%00.vdb",
    "assets//volume.vdb",
  ]) {
    assert.equal(isVolumeAssetDescriptor({ ...descriptor, assetUri }), false, assetUri);
  }
});

test("rejects malformed bounds, singular transforms and incompatible velocity type", () => {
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

test("requires declared isotropic voxel size and rejects shear", () => {
  assert.equal(isVolumeAssetDescriptor({
    ...descriptor,
    voxelSizeMeters: 0.5,
  }), false);
  assert.equal(isVolumeAssetDescriptor({
    ...descriptor,
    indexToWorld: [
      0.25, 0.1, 0, 0,
      0, 0.25, 0, 0,
      0, 0, 0.25, 0,
      0, 0, 0, 1,
    ],
  }), false);
});

test("accepts a rotated isotropic voxel basis", () => {
  const s = 0.25 / Math.sqrt(2);
  assert.equal(isVolumeAssetDescriptor({
    ...descriptor,
    indexToWorld: [
      s, s, 0, 0,
      -s, s, 0, 0,
      0, 0, 0.25, 0,
      0, 0, 0, 1,
    ],
  }), true);
});
