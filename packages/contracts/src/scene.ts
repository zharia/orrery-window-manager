/**
 * Transport-neutral scene-service contracts.
 *
 * These contracts deliberately expose ORRERY identities and immutable data only.
 * USD objects, Sdf paths, handles and binding-specific types stay behind the
 * native scene adapter boundary.
 */

export type SceneRevision = number & { readonly __brand: "SceneRevision" };
export type SceneId = string & { readonly __brand: "SceneId" };
export type PresentationId = string & { readonly __brand: "PresentationId" };
export type WorkspaceId = string & { readonly __brand: "WorkspaceId" };
export type WindowId = string & { readonly __brand: "WindowId" };
export type ContextId = string & { readonly __brand: "ContextId" };

export const SCENE_CONTRACT_VERSION = 2 as const;
export const SCENE_DOMAIN_PROJECTION_VERSION = 1 as const;

export type SceneLayerKind =
  | "workspace"
  | "runtime-projection"
  | "user-override"
  | "session";

export interface SceneLayerDescriptor {
  readonly layerId: string;
  readonly kind: SceneLayerKind;
  readonly ownerId: string;
  readonly writable: boolean;
  readonly persistent: boolean;
}

export interface SceneCoordinateConvention {
  readonly linearUnit: "meters";
  readonly upAxis: "Y";
  readonly matrixConvention: "openusd-gf-row-major-row-vector";
  readonly handedness: "right";
  readonly worldFrame: "orrery-world-v1";
  readonly surfaceFrame: "wayland-surface-local";
  readonly outputFrame: "wayland-output-logical";
  readonly viewportFrame: "presentation-viewport";
  readonly workspaceFrame: "workspace-local";
}

export type SceneMatrix4x4 = readonly [
  number, number, number, number,
  number, number, number, number,
  number, number, number, number,
  number, number, number, number,
];

export interface SceneTransform {
  /** USD xformOp transform relative to the parent prim. */
  readonly space: "parent-local";
  /** OpenUSD Gf-compatible row-major 4x4 affine transform; translation occupies the final row. */
  readonly matrix: SceneMatrix4x4;
}

/**
 * Explicit calibration from one logical-pixel frame into the canonical world.
 * Each output/surface/viewport owner has its own mapping; no global DPI is assumed.
 */
export interface SceneFrameMapping {
  readonly mappingId: string;
  /** Stable output, surface-binding or viewport owner to which calibration applies. */
  readonly ownerId: string;
  readonly sourceFrame:
    | "wayland-surface-local"
    | "wayland-output-logical"
    | "presentation-viewport";
  readonly targetFrame: "orrery-world-v1";
  /** Source logical units per metre; must agree with the affine matrix scale. */
  readonly sourceUnitsPerMeter: number;
  /** Source-frame coordinates to canonical world coordinates. */
  readonly matrix: SceneMatrix4x4;
}

export interface SceneDomainProjection {
  readonly contractVersion: typeof SCENE_DOMAIN_PROJECTION_VERSION;
  readonly sceneId: SceneId;
  readonly domainRevision: number;
  /** Node-owned Workspace identity only; spatial opinions remain in USD. */
  readonly workspaces: readonly {
    readonly workspaceId: WorkspaceId;
    readonly presentationId: PresentationId;
  }[];
  /** Node-owned Window assignment only; no transforms, visibility or layer opinions. */
  readonly windows: readonly {
    readonly windowId: WindowId;
    readonly workspaceId: WorkspaceId;
    readonly contextId: ContextId;
    readonly presentationId: PresentationId;
    readonly surfaceBindingId: string;
  }[];
}

export interface SceneWorkspaceView {
  /** Camera pose relative to the Workspace work-area frame. */
  readonly transform: SceneTransform;
  readonly projection: "perspective" | "orthographic";
  readonly focalLengthMm: number;
  readonly horizontalApertureMm: number;
  readonly verticalApertureMm: number;
  /** Near/far clipping distances in canonical world metres. */
  readonly clippingRangeMeters: readonly [number, number];
}

export interface SceneWorkspaceNode {
  readonly kind: "workspace";
  readonly workspaceId: WorkspaceId;
  readonly presentationId: PresentationId;
  /** Work-area frame relative to its parent in the shared world. */
  readonly transform: SceneTransform;
  /** Durable default view; camera pose is local to this Workspace. */
  readonly defaultView: SceneWorkspaceView;
  readonly visible: boolean;
}

export interface SceneWindowNode {
  readonly kind: "window";
  readonly windowId: WindowId;
  readonly workspaceId: WorkspaceId;
  /** Non-authoritative Context reference; omitted until process attribution is reliable. */
  readonly contextId?: ContextId;
  readonly presentationId: PresentationId;
  /** Opaque runtime-issued binding; never a native Wayland object or file descriptor. */
  readonly surfaceBindingId: string;
  readonly transform: SceneTransform;
  readonly visible: boolean;
}

export type SceneNode = SceneWorkspaceNode | SceneWindowNode;

export interface SceneSnapshot {
  readonly contractVersion: typeof SCENE_CONTRACT_VERSION;
  readonly sceneId: SceneId;
  readonly revision: SceneRevision;
  readonly coordinateConvention: SceneCoordinateConvention;
  readonly frameMappings: readonly SceneFrameMapping[];
  readonly layers: readonly SceneLayerDescriptor[];
  readonly nodes: readonly SceneNode[];
}

export interface SceneMutationBase {
  readonly mutationId: string;
  readonly expectedRevision: SceneRevision;
  readonly layerId: string;
}

export type SceneMutation =
  | (SceneMutationBase & {
      readonly operation: "upsert-workspace";
      readonly node: SceneWorkspaceNode;
    })
  | (SceneMutationBase & {
      readonly operation: "upsert-window";
      readonly node: SceneWindowNode;
    })
  | (SceneMutationBase & {
      readonly operation: "remove-presentation";
      readonly presentationId: PresentationId;
    })
  | (SceneMutationBase & {
      /** Projection of a Workspace move already accepted by the Node domain runtime. */
      readonly operation: "move-window-workspace";
      readonly presentationId: PresentationId;
      readonly workspaceId: WorkspaceId;
    });

export interface SceneMutationResult {
  readonly accepted: boolean;
  readonly sceneId: SceneId;
  readonly previousRevision: SceneRevision;
  readonly revision: SceneRevision;
  readonly reason?: "revision-conflict" | "unauthorised-layer" | "invalid-mutation" | "composition-failed";
}

const ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isId(value: unknown): value is string {
  return typeof value === "string" && ID_PATTERN.test(value);
}

function isMatrix4x4(value: unknown): value is SceneMatrix4x4 {
  return Array.isArray(value)
    && value.length === 16
    && value.every((entry) => typeof entry === "number" && Number.isFinite(entry));
}

function isTransform(value: unknown): value is SceneTransform {
  return isRecord(value)
    && value.space === "parent-local"
    && isMatrix4x4(value.matrix);
}

function isFrameMapping(value: unknown): value is SceneFrameMapping {
  if (!isRecord(value)
    || !isId(value.mappingId)
    || !isId(value.ownerId)
    || ![
      "wayland-surface-local",
      "wayland-output-logical",
      "presentation-viewport",
    ].includes(String(value.sourceFrame))
    || value.targetFrame !== "orrery-world-v1"
    || typeof value.sourceUnitsPerMeter !== "number"
    || !Number.isFinite(value.sourceUnitsPerMeter)
    || value.sourceUnitsPerMeter <= 0
    || !Number.isFinite(1 / value.sourceUnitsPerMeter)
    || 1 / value.sourceUnitsPerMeter <= 0
    || !isMatrix4x4(value.matrix)) return false;

  const matrix = value.matrix;
  // OpenUSD Gf row-vector affine matrix: X/Y basis vectors occupy rows 0/1,
  // translation occupies row 3, and the final column is [0, 0, 0, 1].
  const expectedScale = 1 / value.sourceUnitsPerMeter;
  const xScale = Math.hypot(matrix[0], matrix[1], matrix[2]);
  const yScale = Math.hypot(matrix[4], matrix[5], matrix[6]);
  const xyDot = matrix[0] * matrix[4] + matrix[1] * matrix[5] + matrix[2] * matrix[6];
  const determinant = matrix[0] * (matrix[5] * matrix[10] - matrix[6] * matrix[9])
    - matrix[1] * (matrix[4] * matrix[10] - matrix[6] * matrix[8])
    + matrix[2] * (matrix[4] * matrix[9] - matrix[5] * matrix[8]);
  const tolerance = Math.max(1e-12, expectedScale * 1e-6);
  return Number.isFinite(determinant)
    && Math.abs(determinant) > Number.MIN_VALUE
    && Math.abs(xScale - expectedScale) <= tolerance
    && Math.abs(yScale - expectedScale) <= tolerance
    && Math.abs(xyDot) <= tolerance * expectedScale
    && Math.abs(matrix[3]) <= tolerance
    && Math.abs(matrix[7]) <= tolerance
    && Math.abs(matrix[11]) <= tolerance
    && Math.abs(matrix[15] - 1) <= 1e-12;
}

function isRigidTransform(value: unknown): value is SceneTransform {
  if (!isTransform(value)) return false;
  const matrix = value.matrix;
  const epsilon = 1e-5;
  if (Math.abs(matrix[3]!) > epsilon
    || Math.abs(matrix[7]!) > epsilon
    || Math.abs(matrix[11]!) > epsilon
    || Math.abs(matrix[15]! - 1) > epsilon) return false;
  const axes = [
    [matrix[0]!, matrix[1]!, matrix[2]!],
    [matrix[4]!, matrix[5]!, matrix[6]!],
    [matrix[8]!, matrix[9]!, matrix[10]!],
  ] as const;
  const dot = (a: readonly number[], b: readonly number[]) =>
    a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
  if (axes.some((axis) => Math.abs(dot(axis, axis) - 1) > epsilon)) return false;
  if (Math.abs(dot(axes[0], axes[1])) > epsilon
    || Math.abs(dot(axes[0], axes[2])) > epsilon
    || Math.abs(dot(axes[1], axes[2])) > epsilon) return false;
  const [x, y, z] = axes;
  const determinant =
    x[0] * (y[1] * z[2] - y[2] * z[1])
    - x[1] * (y[0] * z[2] - y[2] * z[0])
    + x[2] * (y[0] * z[1] - y[1] * z[0]);
  return Math.abs(determinant - 1) <= epsilon;
}

function isWorkspaceView(value: unknown): value is SceneWorkspaceView {
  if (!isRecord(value)
    || !isRigidTransform(value.transform)
    || !["perspective", "orthographic"].includes(String(value.projection))
    || typeof value.focalLengthMm !== "number"
    || !Number.isFinite(value.focalLengthMm)
    || value.focalLengthMm <= 0
    || typeof value.horizontalApertureMm !== "number"
    || !Number.isFinite(value.horizontalApertureMm)
    || value.horizontalApertureMm <= 0
    || typeof value.verticalApertureMm !== "number"
    || !Number.isFinite(value.verticalApertureMm)
    || value.verticalApertureMm <= 0
    || !Array.isArray(value.clippingRangeMeters)
    || value.clippingRangeMeters.length !== 2) return false;
  const [near, far] = value.clippingRangeMeters;
  return typeof near === "number"
    && Number.isFinite(near)
    && near > 0
    && typeof far === "number"
    && Number.isFinite(far)
    && far > near;
}

function isCoordinateConvention(value: unknown): value is SceneCoordinateConvention {
  return isRecord(value)
    && value.linearUnit === "meters"
    && value.upAxis === "Y"
    && value.matrixConvention === "openusd-gf-row-major-row-vector"
    && value.handedness === "right"
    && value.worldFrame === "orrery-world-v1"
    && value.surfaceFrame === "wayland-surface-local"
    && value.outputFrame === "wayland-output-logical"
    && value.viewportFrame === "presentation-viewport"
    && value.workspaceFrame === "workspace-local";
}

function isLayer(value: unknown): value is SceneLayerDescriptor {
  return isRecord(value)
    && isId(value.layerId)
    && ["workspace", "runtime-projection", "user-override", "session"].includes(String(value.kind))
    && isId(value.ownerId)
    && typeof value.writable === "boolean"
    && typeof value.persistent === "boolean"
    && (value.kind !== "runtime-projection" || (!value.writable && !value.persistent))
    && (value.kind !== "session" || !value.persistent)
    && ((value.kind !== "workspace" && value.kind !== "user-override") || value.persistent);
}

function isNode(value: unknown): value is SceneNode {
  if (!isRecord(value)
    || !isId(value.presentationId)
    || !isTransform(value.transform)
    || typeof value.visible !== "boolean") return false;
  if (value.kind === "workspace") {
    return isId(value.workspaceId) && isWorkspaceView(value.defaultView);
  }
  if (value.kind === "window") {
    return isId(value.windowId)
      && isId(value.workspaceId)
      && (value.contextId === undefined || isId(value.contextId))
      && isId(value.surfaceBindingId);
  }
  return false;
}

/**
 * Structural validation only. Authorisation, Workspace assignment truth,
 * USD composition validity and layer ownership must be checked by the service.
 */
export function isSceneSnapshot(value: unknown): value is SceneSnapshot {
  if (!isRecord(value)
    || value.contractVersion !== SCENE_CONTRACT_VERSION
    || !isId(value.sceneId)
    || !Number.isSafeInteger(value.revision)
    || (value.revision as number) < 0
    || !isCoordinateConvention(value.coordinateConvention)
    || !Array.isArray(value.frameMappings)
    || !value.frameMappings.every(isFrameMapping)
    || !Array.isArray(value.layers)
    || !Array.isArray(value.nodes)
    || !value.layers.every(isLayer)
    || !value.nodes.every(isNode)) return false;

  const nodes = value.nodes as SceneNode[];
  const workspaces = nodes.filter((node): node is SceneWorkspaceNode => node.kind === "workspace");
  const windows = nodes.filter((node): node is SceneWindowNode => node.kind === "window");
  const layerIds = value.layers.map((layer) => (layer as SceneLayerDescriptor).layerId);
  const mappingIds = value.frameMappings.map((mapping) => (mapping as SceneFrameMapping).mappingId);
  const presentationIds = nodes.map((node) => node.presentationId);
  const workspaceIds = workspaces.map((node) => node.workspaceId);
  const windowIds = windows.map((node) => node.windowId);
  const surfaceBindingIds = windows.map((node) => node.surfaceBindingId);
  const knownWorkspaceIds = new Set(workspaceIds);

  return new Set(layerIds).size === layerIds.length
    && new Set(mappingIds).size === mappingIds.length
    && new Set(presentationIds).size === presentationIds.length
    && new Set(workspaceIds).size === workspaceIds.length
    && new Set(windowIds).size === windowIds.length
    && new Set(surfaceBindingIds).size === surfaceBindingIds.length
    && windows.every((window) => knownWorkspaceIds.has(window.workspaceId));
}

/**
 * Structural guard for Node-to-scene domain reconciliation. This deliberately
 * validates identity/assignment only; USD transforms and layer opinions are
 * not part of this payload.
 */
export function isSceneDomainProjection(value: unknown): value is SceneDomainProjection {
  if (!isRecord(value)
    || value.contractVersion !== SCENE_DOMAIN_PROJECTION_VERSION
    || !isId(value.sceneId)
    || !Number.isSafeInteger(value.domainRevision)
    || (value.domainRevision as number) < 0
    || !Array.isArray(value.workspaces)
    || !Array.isArray(value.windows)) return false;

  const workspaces = value.workspaces;
  const windows = value.windows;
  if (!workspaces.every((workspace) => isRecord(workspace)
    && isId(workspace.workspaceId)
    && isId(workspace.presentationId))) return false;
  if (!windows.every((window) => isRecord(window)
    && isId(window.windowId)
    && isId(window.workspaceId)
    && isId(window.contextId)
    && isId(window.presentationId)
    && isId(window.surfaceBindingId))) return false;

  const workspaceIds = workspaces.map((workspace) => (workspace as Record<string, unknown>).workspaceId);
  const presentationIds = [
    ...workspaces.map((workspace) => (workspace as Record<string, unknown>).presentationId),
    ...windows.map((window) => (window as Record<string, unknown>).presentationId),
  ];
  const windowIds = windows.map((window) => (window as Record<string, unknown>).windowId);
  const surfaceBindingIds = windows.map((window) => (window as Record<string, unknown>).surfaceBindingId);
  const knownWorkspaceIds = new Set(workspaceIds);
  return new Set(workspaceIds).size === workspaceIds.length
    && new Set(presentationIds).size === presentationIds.length
    && new Set(windowIds).size === windowIds.length
    && new Set(surfaceBindingIds).size === surfaceBindingIds.length
    && windows.every((window) =>
      knownWorkspaceIds.has((window as Record<string, unknown>).workspaceId));
}

export function isSceneMutation(value: unknown): value is SceneMutation {
  if (!isRecord(value)
    || !isId(value.mutationId)
    || !isId(value.layerId)
    || !Number.isSafeInteger(value.expectedRevision)
    || (value.expectedRevision as number) < 0) return false;

  if (value.operation === "upsert-workspace") {
    return isNode(value.node) && value.node.kind === "workspace";
  }
  if (value.operation === "upsert-window") {
    return isNode(value.node) && value.node.kind === "window";
  }
  if (value.operation === "remove-presentation") {
    return isId(value.presentationId);
  }
  if (value.operation === "move-window-workspace") {
    return isId(value.presentationId) && isId(value.workspaceId);
  }
  return false;
}

/**
 * A successful mutation advances the scene exactly one revision. A rejected
 * mutation leaves the revision unchanged and supplies a machine-readable reason.
 */
export function isSceneMutationResult(value: unknown): value is SceneMutationResult {
  if (!isRecord(value)
    || typeof value.accepted !== "boolean"
    || !isId(value.sceneId)
    || !Number.isSafeInteger(value.previousRevision)
    || !Number.isSafeInteger(value.revision)
    || (value.previousRevision as number) < 0
    || (value.revision as number) < 0) return false;

  if (value.accepted) {
    return value.reason === undefined
      && (value.revision as number) === (value.previousRevision as number) + 1;
  }

  return value.revision === value.previousRevision
    && ["revision-conflict", "unauthorised-layer", "invalid-mutation", "composition-failed"].includes(String(value.reason));
}
