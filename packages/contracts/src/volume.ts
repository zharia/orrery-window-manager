/**
 * Versioned scene-to-asset descriptor for sparse volumetric fields.
 *
 * This describes a resolved field without exposing OpenVDB native objects.
 * Loading policy (URI resolver, byte/voxel ceilings and cancellation) remains
 * a service concern and must be applied before materialising a grid.
 */
import type { SceneId, SceneMatrix4x4, SceneRevision } from "./scene.js";
import type { SpatialAabb } from "./spatial.js";

export const VOLUME_ASSET_CONTRACT_VERSION = 1 as const;

export type VolumeFieldType = "float" | "vec3f";
export type VolumeFieldSemantic =
  | "density"
  | "extinction"
  | "temperature"
  | "velocity"
  | "level-set"
  | "occupancy"
  | "emission"
  | "custom";
export type VolumeGridClass = "fog-volume" | "level-set" | "staggered" | "unknown";

export interface VolumeAssetDescriptor {
  readonly contractVersion: typeof VOLUME_ASSET_CONTRACT_VERSION;
  readonly sceneId: SceneId;
  readonly sceneRevision: SceneRevision;
  readonly volumeEntityId: string;
  /** Resolver-relative asset URI; native absolute filesystem paths are forbidden. */
  readonly assetUri: string;
  /** Content-addressed cache identity supplied by the asset resolver. */
  readonly assetSha256: string;
  readonly gridName: string;
  readonly fieldType: VolumeFieldType;
  readonly semantic: VolumeFieldSemantic;
  readonly gridClass: VolumeGridClass;
  readonly boundsWorldMeters: SpatialAabb;
  /** Affine OpenUSD Gf row-vector matrix mapping grid index to world metres. */
  readonly indexToWorld: SceneMatrix4x4;
  /** Isotropic voxel edge length in world metres. */
  readonly voxelSizeMeters: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isId(value: unknown): value is string {
  return typeof value === "string"
    && value.length > 0
    && value.length <= 128
    && value.trim() === value
    && /^[A-Za-z0-9][A-Za-z0-9._:-]*$/.test(value);
}

function isBounds(value: unknown): value is SpatialAabb {
  if (!isRecord(value)
    || !Array.isArray(value.min)
    || !Array.isArray(value.max)
    || value.min.length !== 3
    || value.max.length !== 3
    || !value.min.every((n) => typeof n === "number" && Number.isFinite(n))
    || !value.max.every((n) => typeof n === "number" && Number.isFinite(n))) return false;
  return value.min[0] <= value.max[0]
    && value.min[1] <= value.max[1]
    && value.min[2] <= value.max[2];
}

/**
 * Asset identifiers are resolver-relative POSIX paths, not URLs or host paths.
 * Decode each segment before checking it so percent-encoded traversal cannot
 * bypass the lexical guard. The resolver must still enforce its own root.
 */
function isResolverRelativeAssetUri(value: unknown): value is string {
  if (typeof value !== "string"
    || value.length === 0
    || value.length > 2048
    || value.trim() !== value
    || value.startsWith("/")
    || value.includes("\\")
    || /^[A-Za-z][A-Za-z0-9+.-]*:/.test(value)
    || value.includes("?")
    || value.includes("#")
    || /[\u0000-\u001f\u007f]/.test(value)) return false;

  const segments = value.split("/");
  if (segments.some((segment) => segment.length === 0)) return false;
  try {
    return segments.every((segment) => {
      const decoded = decodeURIComponent(segment);
      return decoded !== "."
        && decoded !== ".."
        && !decoded.includes("/")
        && !decoded.includes("\\")
        && !/[\u0000-\u001f\u007f]/.test(decoded);
    });
  } catch {
    return false;
  }
}

function isAffineVoxelTransform(value: unknown, voxelSizeMeters: number): value is SceneMatrix4x4 {
  if (!Array.isArray(value)
    || value.length !== 16
    || !value.every((n) => typeof n === "number" && Number.isFinite(n))) return false;
  if (Math.abs(value[3]) > 1e-9
    || Math.abs(value[7]) > 1e-9
    || Math.abs(value[11]) > 1e-9
    || Math.abs(value[15] - 1) > 1e-9) return false;

  // Under the ORRERY Gf row-vector convention, the first three rows are
  // transformed grid basis vectors. The descriptor declares one isotropic
  // voxel size, so reject shear and anisotropic scale rather than mislabel it.
  type Vec3 = [number, number, number];
  const basis: [Vec3, Vec3, Vec3] = [
    [value[0] as number, value[1] as number, value[2] as number],
    [value[4] as number, value[5] as number, value[6] as number],
    [value[8] as number, value[9] as number, value[10] as number],
  ];
  const tolerance = Math.max(1e-8, voxelSizeMeters * 1e-5);
  const lengths = basis.map((row) => Math.hypot(row[0], row[1], row[2]));
  if (lengths.some((length) => Math.abs(length - voxelSizeMeters) > tolerance)) return false;

  const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  return Math.abs(dot(basis[0], basis[1])) <= tolerance * voxelSizeMeters
    && Math.abs(dot(basis[0], basis[2])) <= tolerance * voxelSizeMeters
    && Math.abs(dot(basis[1], basis[2])) <= tolerance * voxelSizeMeters;
}

export function isVolumeAssetDescriptor(value: unknown): value is VolumeAssetDescriptor {
  if (!isRecord(value)
    || value.contractVersion !== VOLUME_ASSET_CONTRACT_VERSION
    || !isId(value.sceneId)
    || !Number.isSafeInteger(value.sceneRevision)
    || (value.sceneRevision as number) < 0
    || !isId(value.volumeEntityId)
    || !isResolverRelativeAssetUri(value.assetUri)
    || typeof value.assetSha256 !== "string"
    || !/^[a-f0-9]{64}$/.test(value.assetSha256)
    || !isId(value.gridName)
    || !["float", "vec3f"].includes(String(value.fieldType))
    || !["density", "extinction", "temperature", "velocity", "level-set", "occupancy", "emission", "custom"].includes(String(value.semantic))
    || !["fog-volume", "level-set", "staggered", "unknown"].includes(String(value.gridClass))
    || !isBounds(value.boundsWorldMeters)
    || typeof value.voxelSizeMeters !== "number"
    || !Number.isFinite(value.voxelSizeMeters)
    || value.voxelSizeMeters <= 0
    || !isAffineVoxelTransform(value.indexToWorld, value.voxelSizeMeters)) return false;

  if (value.semantic === "velocity") return value.fieldType === "vec3f";
  return value.fieldType === "float" || value.fieldType === "vec3f";
}
