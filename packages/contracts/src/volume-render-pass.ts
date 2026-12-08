import type { SceneId, SceneMatrix4x4 } from "./scene.js";

export const VOLUME_RENDER_PASS_VERSION = 1 as const;

export interface VolumeRenderPassDescriptor {
  readonly contractVersion: typeof VOLUME_RENDER_PASS_VERSION;
  readonly sceneId: SceneId;
  readonly sceneRevision: number;
  readonly outputId: string;
  readonly viewport: { readonly width: number; readonly height: number };
  /** OpenUSD Gf row-major, row-vector world-to-clip transform. */
  readonly worldToClip: SceneMatrix4x4;
  /** Canonical ORRERY world position in metres. */
  readonly cameraWorldMeters: readonly [number, number, number];
  readonly opaqueDepth: {
    readonly encoding: "linear-camera-space-meters";
    readonly compare: "volume-before-opaque";
    readonly farMeters: number;
  };
  readonly integration: {
    readonly stepSizeMeters: number;
    readonly extinctionPerMeter: number;
    readonly maxSteps: number;
    readonly terminationTransmittance: number;
  };
  /** Linear-light RGB; values above 1 are permitted for HDR. */
  readonly colorLinear: readonly [number, number, number];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFiniteVector(value: unknown, length: number): value is number[] {
  return Array.isArray(value)
    && value.length === length
    && value.every((component) => typeof component === "number" && Number.isFinite(component));
}

function isBoundedInteger(value: unknown, min: number, max: number): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= min && value <= max;
}

/** Validates the renderer-facing frame contract without importing a GPU API. */
export function isVolumeRenderPassDescriptor(value: unknown): value is VolumeRenderPassDescriptor {
  if (!isRecord(value)
    || value.contractVersion !== VOLUME_RENDER_PASS_VERSION
    || typeof value.sceneId !== "string"
    || value.sceneId.length === 0
    || !Number.isSafeInteger(value.sceneRevision)
    || (value.sceneRevision as number) < 0
    || typeof value.outputId !== "string"
    || value.outputId.length === 0
    || !isRecord(value.viewport)
    || !isBoundedInteger(value.viewport.width, 1, 16384)
    || !isBoundedInteger(value.viewport.height, 1, 16384)
    || !isFiniteVector(value.worldToClip, 16)
    || !isFiniteVector(value.cameraWorldMeters, 3)
    || !isRecord(value.opaqueDepth)
    || value.opaqueDepth.encoding !== "linear-camera-space-meters"
    || value.opaqueDepth.compare !== "volume-before-opaque"
    || typeof value.opaqueDepth.farMeters !== "number"
    || !Number.isFinite(value.opaqueDepth.farMeters)
    || value.opaqueDepth.farMeters <= 0
    || !isRecord(value.integration)
    || typeof value.integration.stepSizeMeters !== "number"
    || !Number.isFinite(value.integration.stepSizeMeters)
    || value.integration.stepSizeMeters <= 0
    || typeof value.integration.extinctionPerMeter !== "number"
    || !Number.isFinite(value.integration.extinctionPerMeter)
    || value.integration.extinctionPerMeter < 0
    || !isBoundedInteger(value.integration.maxSteps, 1, 4096)
    || typeof value.integration.terminationTransmittance !== "number"
    || !Number.isFinite(value.integration.terminationTransmittance)
    || value.integration.terminationTransmittance <= 0
    || value.integration.terminationTransmittance > 1
    || !isFiniteVector(value.colorLinear, 3)
    || value.colorLinear.some((component) => component < 0)) return false;

  return true;
}
