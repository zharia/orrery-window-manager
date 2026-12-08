/**
 * Two-stage admission gate for untrusted OpenVDB assets.
 *
 * The resolver verifies size and digest before native decoding. The OpenVDB
 * adapter then extracts metadata and calls the grid gate before publishing a
 * grid to a scene snapshot or renderer. This module intentionally performs no
 * file I/O and owns no OpenVDB/native objects.
 */
import type { VolumeAssetDescriptor, VolumeFieldType, VolumeFieldSemantic, VolumeGridClass } from "./volume.js";
import type { SpatialAabb } from "./spatial.js";

export interface VolumeAdmissionLimits {
  readonly maxAssetBytes: number;
  readonly maxGridCount: number;
  readonly maxActiveVoxels: number;
}

export const DEFAULT_VOLUME_ADMISSION_LIMITS: VolumeAdmissionLimits = Object.freeze({
  maxAssetBytes: 512 * 1024 * 1024,
  maxGridCount: 128,
  maxActiveVoxels: 100_000_000,
});

export type VolumeAdmissionFailure =
  | "stale-scene-revision"
  | "invalid-admission-limits"
  | "invalid-asset-size"
  | "asset-size-limit"
  | "asset-digest-mismatch"
  | "invalid-grid-count"
  | "grid-count-limit"
  | "grid-name-mismatch"
  | "field-type-mismatch"
  | "semantic-mismatch"
  | "grid-class-mismatch"
  | "active-voxel-limit"
  | "voxel-size-mismatch"
  | "transform-mismatch"
  | "bounds-mismatch";

export type VolumeAdmissionResult =
  | { readonly accepted: true }
  | { readonly accepted: false; readonly reason: VolumeAdmissionFailure };

export interface VolumeGridMetadata {
  /** SHA-256 of the exact file bytes, verified by the resolver before decode. */
  readonly assetSha256: string;
  readonly assetBytes: number;
  readonly gridCount: number;
  readonly gridName: string;
  readonly fieldType: VolumeFieldType;
  readonly semantic: VolumeFieldSemantic;
  readonly gridClass: VolumeGridClass;
  readonly activeVoxelCount: number;
  readonly voxelSizeMeters: number;
  readonly indexToWorld: readonly number[];
  readonly boundsWorldMeters: SpatialAabb;
}

const ACCEPT: VolumeAdmissionResult = Object.freeze({ accepted: true });

function reject(reason: VolumeAdmissionFailure): VolumeAdmissionResult {
  return { accepted: false, reason };
}

function validLimit(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value > 0;
}

function validLimits(limits: VolumeAdmissionLimits): boolean {
  return validLimit(limits.maxAssetBytes)
    && validLimit(limits.maxGridCount)
    && validLimit(limits.maxActiveVoxels);
}

function validNonNegativeSafeInteger(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

/** Gate the byte stream before passing it to a native decoder. */
export function validateVolumeAssetBytes(
  descriptor: VolumeAssetDescriptor,
  verifiedSha256: string,
  assetBytes: number,
  currentSceneRevision: number,
  limits: VolumeAdmissionLimits = DEFAULT_VOLUME_ADMISSION_LIMITS,
): VolumeAdmissionResult {
  if (!validLimits(limits)) return reject("invalid-admission-limits");
  if (!Number.isSafeInteger(currentSceneRevision)
    || currentSceneRevision < 0
    || descriptor.sceneRevision !== currentSceneRevision) return reject("stale-scene-revision");
  if (!validNonNegativeSafeInteger(assetBytes) || assetBytes === 0) return reject("invalid-asset-size");
  if (assetBytes > limits.maxAssetBytes) return reject("asset-size-limit");
  if (!/^[a-f0-9]{64}$/.test(verifiedSha256)
    || verifiedSha256 !== descriptor.assetSha256) return reject("asset-digest-mismatch");
  return ACCEPT;
}

function nearlyEqual(a: number, b: number, tolerance = 1e-6): boolean {
  return Number.isFinite(a) && Number.isFinite(b)
    && Math.abs(a - b) <= tolerance * Math.max(1, Math.abs(a), Math.abs(b));
}

function sameBounds(a: SpatialAabb, b: SpatialAabb): boolean {
  return a.min.length === 3 && a.max.length === 3
    && b.min.length === 3 && b.max.length === 3
    && a.min.every((value, i) => nearlyEqual(value, b.min[i] as number))
    && a.max.every((value, i) => nearlyEqual(value, b.max[i] as number));
}

/** Gate decoded grid metadata before the immutable grid enters a scene snapshot. */
export function validateVolumeGridMetadata(
  descriptor: VolumeAssetDescriptor,
  metadata: VolumeGridMetadata,
  currentSceneRevision: number,
  limits: VolumeAdmissionLimits = DEFAULT_VOLUME_ADMISSION_LIMITS,
): VolumeAdmissionResult {
  const byteResult = validateVolumeAssetBytes(
    descriptor, metadata.assetSha256, metadata.assetBytes, currentSceneRevision, limits,
  );
  if (!byteResult.accepted) return byteResult;
  if (!validNonNegativeSafeInteger(metadata.gridCount) || metadata.gridCount === 0) {
    return reject("invalid-grid-count");
  }
  if (metadata.gridCount > limits.maxGridCount) return reject("grid-count-limit");
  if (metadata.gridName !== descriptor.gridName) return reject("grid-name-mismatch");
  if (metadata.fieldType !== descriptor.fieldType) return reject("field-type-mismatch");
  if (metadata.semantic !== descriptor.semantic) return reject("semantic-mismatch");
  if (metadata.gridClass !== descriptor.gridClass) return reject("grid-class-mismatch");
  if (!validNonNegativeSafeInteger(metadata.activeVoxelCount)) return reject("invalid-grid-count");
  if (metadata.activeVoxelCount > limits.maxActiveVoxels) return reject("active-voxel-limit");
  if (!nearlyEqual(metadata.voxelSizeMeters, descriptor.voxelSizeMeters)) {
    return reject("voxel-size-mismatch");
  }
  if (!Array.isArray(metadata.indexToWorld)
    || metadata.indexToWorld.length !== 16
    || !metadata.indexToWorld.every((value, index) =>
      nearlyEqual(value, descriptor.indexToWorld[index] as number))) {
    return reject("transform-mismatch");
  }
  if (!sameBounds(metadata.boundsWorldMeters, descriptor.boundsWorldMeters)) {
    return reject("bounds-mismatch");
  }
  return ACCEPT;
}
