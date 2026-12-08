import {
  DEFAULT_VOLUME_ADMISSION_LIMITS,
  validateVolumeAssetBytes,
  validateVolumeGridMetadata,
  type VolumeAdmissionLimits,
  type VolumeAssetDescriptor,
  type VolumeGridMetadata,
} from "@orrery/contracts";
import { resolveVerifiedVolumeAsset, type VolumeResolverOptions } from "@orrery/volume-resolver";

export interface DecodedVolume<T> {
  readonly metadata: VolumeGridMetadata;
  readonly value: T;
  dispose(): void | Promise<void>;
}
export interface VolumeDecoder<T> {
  decode(stagedPath: string, signal?: AbortSignal): Promise<DecodedVolume<T>>;
}
export interface VolumeSnapshot<T> {
  readonly sceneId: string;
  readonly sceneRevision: number;
  readonly volumeEntityId: string;
  readonly descriptor: Readonly<VolumeAssetDescriptor>;
  readonly metadata: Readonly<VolumeGridMetadata>;
  readonly value: T;
  dispose(): Promise<void>;
}
export type VolumeLoadFailure = "stale-scene-revision" | "byte-admission-rejected" | "grid-admission-rejected" | "aborted";
export class VolumeLoadError extends Error {
  constructor(readonly code: VolumeLoadFailure, message: string) {
    super(message);
    this.name = "VolumeLoadError";
  }
}
export interface LoadVolumeSnapshotOptions<T> {
  readonly descriptor: VolumeAssetDescriptor;
  readonly resolver: Omit<VolumeResolverOptions, "signal">;
  readonly decoder: VolumeDecoder<T>;
  readonly currentSceneRevision: () => number;
  readonly signal?: AbortSignal;
  readonly limits?: VolumeAdmissionLimits;
}
function assertCurrent(descriptor: VolumeAssetDescriptor, currentSceneRevision: () => number): void {
  if (currentSceneRevision() !== descriptor.sceneRevision) {
    throw new VolumeLoadError("stale-scene-revision", "Volume decode belongs to a superseded scene revision");
  }
}
function immutableCopy<T>(value: T): T {
  const copy = structuredClone(value);
  const freeze = (candidate: unknown): void => {
    if (candidate === null || typeof candidate !== "object" || Object.isFrozen(candidate)) return;
    for (const child of Object.values(candidate as Record<string, unknown>)) freeze(child);
    Object.freeze(candidate);
  };
  freeze(copy);
  return copy;
}
/** Verify bytes, gate before decode, validate grid metadata, and transfer native ownership only for a current revision. */
export async function loadVolumeSnapshot<T>(options: LoadVolumeSnapshotOptions<T>): Promise<VolumeSnapshot<T>> {
  const { descriptor, decoder, currentSceneRevision, signal } = options;
  const limits = options.limits ?? DEFAULT_VOLUME_ADMISSION_LIMITS;
  assertCurrent(descriptor, currentSceneRevision);
  if (signal?.aborted) throw new VolumeLoadError("aborted", "Volume load was cancelled");

  const staged = await resolveVerifiedVolumeAsset(descriptor, { ...options.resolver, ...(signal ? { signal } : {}) });
  let decoded: DecodedVolume<T> | undefined;
  let transferred = false;
  try {
    const byteResult = validateVolumeAssetBytes(descriptor, staged.sha256, staged.bytes, currentSceneRevision(), limits);
    if (!byteResult.accepted) throw new VolumeLoadError("byte-admission-rejected", byteResult.reason);
    assertCurrent(descriptor, currentSceneRevision);
    if (signal?.aborted) throw new VolumeLoadError("aborted", "Volume load was cancelled");

    decoded = await decoder.decode(staged.path, signal);
    assertCurrent(descriptor, currentSceneRevision);
    if (signal?.aborted) throw new VolumeLoadError("aborted", "Volume load was cancelled");
    const gridResult = validateVolumeGridMetadata(descriptor, decoded.metadata, currentSceneRevision(), limits);
    if (!gridResult.accepted) throw new VolumeLoadError("grid-admission-rejected", gridResult.reason);
    assertCurrent(descriptor, currentSceneRevision);
    if (signal?.aborted) throw new VolumeLoadError("aborted", "Volume load was cancelled");

    let disposed = false;
    const nativeGrid = decoded;
    const snapshot: VolumeSnapshot<T> = Object.freeze({
      sceneId: descriptor.sceneId,
      sceneRevision: descriptor.sceneRevision,
      volumeEntityId: descriptor.volumeEntityId,
      descriptor: immutableCopy(descriptor),
      metadata: immutableCopy(decoded.metadata),
      value: decoded.value,
      async dispose() {
        if (disposed) return;
        disposed = true;
        await nativeGrid.dispose();
      },
    });
    try {
      await staged.dispose();
    } catch (error) {
      decoded = undefined;
      await snapshot.dispose();
      throw error;
    }
    transferred = true;
    decoded = undefined;
    return snapshot;
  } finally {
    if (!transferred && decoded) await decoded.dispose();
    await staged.dispose();
  }
}

export { adaptOpenVdbMetadata, OpenVdbMetadataError, type VerifiedVolumeIdentity } from "./openvdb-metadata.js";
