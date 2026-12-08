import test from "node:test";
import assert from "node:assert/strict";
import {
  DEFAULT_VOLUME_ADMISSION_LIMITS,
  validateVolumeAssetBytes,
  validateVolumeGridMetadata,
} from "../dist/volume-admission.js";

const descriptor = {
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 12,
  volumeEntityId: "volume-cloud-1",
  assetUri: "assets/cloud/cloud.vdb",
  assetSha256: "b".repeat(64),
  gridName: "density",
  fieldType: "float",
  semantic: "density",
  gridClass: "fog-volume",
  boundsWorldMeters: { min: [-2, -1, -2], max: [2, 3, 2] },
  indexToWorld: [
    0.25, 0, 0, 0,
    0, 0.25, 0, 0,
    0, 0, 0.25, 0,
    0, 0, 0, 1,
  ],
  voxelSizeMeters: 0.25,
};
const metadata = {
  assetSha256: "b".repeat(64),
  assetBytes: 1024,
  gridCount: 4,
  gridName: "density",
  fieldType: "float",
  semantic: "density",
  gridClass: "fog-volume",
  activeVoxelCount: 42_000,
  voxelSizeMeters: 0.25,
  indexToWorld: descriptor.indexToWorld,
  boundsWorldMeters: descriptor.boundsWorldMeters,
};

test("admits byte stream only when size, digest and scene revision are current", () => {
  assert.deepEqual(validateVolumeAssetBytes(descriptor, "b".repeat(64), 1024, 12), { accepted: true });
  assert.equal(validateVolumeAssetBytes(descriptor, "b".repeat(64), 1024, 13).reason, "stale-scene-revision");
  assert.equal(validateVolumeAssetBytes(descriptor, "c".repeat(64), 1024, 12).reason, "asset-digest-mismatch");
  assert.equal(validateVolumeAssetBytes(descriptor, "b".repeat(64), 513 * 1024 * 1024, 12).reason, "asset-size-limit");
});

test("admits matching decoded grid metadata within configured resource ceilings", () => {
  assert.deepEqual(validateVolumeGridMetadata(descriptor, metadata, 12), { accepted: true });
  assert.equal(validateVolumeGridMetadata(descriptor, metadata, 13).reason, "stale-scene-revision");
});

test("rejects grid identity/type/class mismatch and excess topology", () => {
  assert.equal(validateVolumeGridMetadata(descriptor, { ...metadata, gridName: "temperature" }, 12).reason, "grid-name-mismatch");
  assert.equal(validateVolumeGridMetadata(descriptor, { ...metadata, fieldType: "vec3f" }, 12).reason, "field-type-mismatch");
  assert.equal(validateVolumeGridMetadata(descriptor, { ...metadata, gridClass: "level-set" }, 12).reason, "grid-class-mismatch");
  assert.equal(validateVolumeGridMetadata(descriptor, { ...metadata, activeVoxelCount: 100_000_001 }, 12).reason, "active-voxel-limit");
  assert.equal(validateVolumeGridMetadata(descriptor, { ...metadata, gridCount: 129 }, 12).reason, "grid-count-limit");
});

test("rejects mismatched transform, bounds and invalid caller limits", () => {
  assert.equal(validateVolumeGridMetadata(descriptor, {
    ...metadata,
    indexToWorld: metadata.indexToWorld.map((v, i) => i === 12 ? 0.5 : v),
  }, 12).reason, "transform-mismatch");
  assert.equal(validateVolumeGridMetadata(descriptor, {
    ...metadata,
    boundsWorldMeters: { min: [-2, -1, -2], max: [2, 4, 2] },
  }, 12).reason, "bounds-mismatch");
  assert.equal(validateVolumeAssetBytes(descriptor, "b".repeat(64), 1024, 12, {
    ...DEFAULT_VOLUME_ADMISSION_LIMITS,
    maxAssetBytes: 0,
  }).reason, "invalid-admission-limits");
});
