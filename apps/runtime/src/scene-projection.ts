import {
  isSceneMutationResult,
  isSceneSnapshot,
  type SceneId,
  type SceneMutation,
  type SceneRevision,
  type SceneSnapshot,
  type SceneFrameMapping,
} from "@orrery/contracts";
import {
  createSceneProjectionBatch,
  type SceneProjectionPlan,
  WorkspaceRegistry,
  type WorkspaceRegistrySnapshot,
} from "./workspaces.js";

const IDENTITY_SCENE_MATRIX = Object.freeze([
  1, 0, 0, 0,
  0, 1, 0, 0,
  0, 0, 1, 0,
  0, 0, 0, 1,
]) as unknown as SceneSnapshot["nodes"][number]["transform"]["matrix"];

const IDENTITY_SCENE_TRANSFORM = Object.freeze({
  space: "parent-local",
  matrix: IDENTITY_SCENE_MATRIX,
}) as const;

/**
 * Build the complete transport-neutral scene projection from an authoritative
 * Node Workspace snapshot. The supplied scene revision is independent of the
 * Workspace domain revision carried by the registry snapshot.
 */
export function createWorkspaceSceneSnapshot(
  domainSnapshot: WorkspaceRegistrySnapshot,
  sceneId: SceneSnapshot["sceneId"],
  sceneRevision: SceneRevision,
  frameMappings: readonly SceneFrameMapping[] = [],
): SceneSnapshot {
  if (!Number.isSafeInteger(sceneRevision) || sceneRevision < 0) {
    throw new RangeError("Scene snapshot revision must be a non-negative safe integer");
  }

  const workspaces = domainSnapshot.workspaces.map((workspace) => Object.freeze({
    kind: "workspace" as const,
    workspaceId: workspace.workspaceId,
    presentationId: workspace.presentationId,
    transform: IDENTITY_SCENE_TRANSFORM,
    visible: true,
  }));
  const windows = domainSnapshot.windows.map((window) => Object.freeze({
    kind: "window" as const,
    windowId: window.windowId,
    workspaceId: window.workspaceId,
    contextId: window.contextId,
    presentationId: window.presentationId,
    surfaceBindingId: window.surfaceBindingId,
    transform: IDENTITY_SCENE_TRANSFORM,
    visible: true,
  }));

  const immutableFrameMappings = frameMappings.map((mapping) => Object.freeze({
    ...mapping,
    matrix: Object.freeze([...mapping.matrix]) as unknown as SceneFrameMapping["matrix"],
  }));

  const snapshot: SceneSnapshot = Object.freeze({
    contractVersion: 1,
    sceneId,
    revision: sceneRevision,
    coordinateConvention: Object.freeze({
      linearUnit: "meters",
      upAxis: "Y",
      matrixConvention: "openusd-gf-row-major-row-vector",
      handedness: "right",
      worldFrame: "orrery-world-v1",
      surfaceFrame: "wayland-surface-local",
      outputFrame: "wayland-output-logical",
      viewportFrame: "presentation-viewport",
    }),
    layers: Object.freeze([
      Object.freeze({
        layerId: "layer-workspace",
        kind: "workspace",
        ownerId: sceneId,
        writable: true,
        persistent: true,
      }),
      Object.freeze({
        layerId: "layer-runtime",
        kind: "runtime-projection",
        ownerId: sceneId,
        writable: false,
        persistent: false,
      }),
      Object.freeze({
        layerId: "layer-user",
        kind: "user-override",
        ownerId: "user-default",
        writable: true,
        persistent: true,
      }),
      Object.freeze({
        layerId: "layer-session",
        kind: "session",
        ownerId: "session-current",
        writable: true,
        persistent: false,
      }),
    ]),
    nodes: Object.freeze([...workspaces, ...windows]),
    frameMappings: Object.freeze(immutableFrameMappings),
  });
  if (!isSceneSnapshot(snapshot)) {
    throw new TypeError("Workspace registry snapshot cannot form a valid scene snapshot");
  }
  return snapshot;
}

export interface SceneMutationPort {
  /** The transport may reject explicitly or fail with an unknown commit outcome. */
  applyMutation(mutation: SceneMutation): Promise<unknown>;
}

export interface SceneProjectionCursor {
  readonly domainRevision: number;
  readonly sceneRevision: SceneRevision;
}

export type SceneProjectionCoordinatorResult =
  | (SceneProjectionCursor & {
      readonly kind: "idle" | "applied";
      readonly mutationCount: number;
    })
  | (SceneProjectionCursor & {
      readonly kind: "reconciliation-required";
      readonly mutationCount: number;
      readonly reason:
        | "history-gap"
        | "event-gap"
        | "invalid-scene-revision"
        | "transport-outcome-unknown"
        | "invalid-acknowledgement"
        | "scene-rejected";
      readonly rejectedReason?: string;
    })
  | (SceneProjectionCursor & {
      readonly kind: "blocked";
      readonly mutationCount: 0;
    });

/**
 * Delivers the Node-owned Workspace event journal to a scene mutation port.
 *
 * Domain and USD revisions are independent clocks. The coordinator advances
 * each cursor only after the corresponding scene mutation is acknowledged.
 * An ambiguous transport outcome blocks further delivery until an external
 * snapshot reconciliation establishes both cursors again.
 */
export class SceneProjectionCoordinator {
  readonly #registry: WorkspaceRegistry;
  readonly #port: SceneMutationPort;
  readonly #sceneId: SceneId;
  #domainRevision: number;
  #sceneRevision: SceneRevision;
  #reconciliationRequired = false;
  #drainPromise: Promise<SceneProjectionCoordinatorResult> | undefined;

  constructor(options: {
    registry: WorkspaceRegistry;
    port: SceneMutationPort;
    sceneId: SceneId;
    domainRevision: number;
    sceneRevision: SceneRevision;
  }) {
    if (!Number.isSafeInteger(options.domainRevision) || options.domainRevision < 0) {
      throw new RangeError("Initial domain revision must be a non-negative safe integer");
    }
    if (!Number.isSafeInteger(options.sceneRevision) || options.sceneRevision < 0) {
      throw new RangeError("Initial scene revision must be a non-negative safe integer");
    }
    if (options.domainRevision > options.registry.revision) {
      throw new RangeError("Initial domain revision is ahead of the Workspace registry");
    }
    this.#registry = options.registry;
    this.#port = options.port;
    this.#sceneId = options.sceneId;
    this.#domainRevision = options.domainRevision;
    this.#sceneRevision = options.sceneRevision;
  }

  get cursor(): SceneProjectionCursor {
    return Object.freeze({
      domainRevision: this.#domainRevision,
      sceneRevision: this.#sceneRevision,
    });
  }

  drain(): Promise<SceneProjectionCoordinatorResult> {
    if (this.#drainPromise) return this.#drainPromise;
    const operation = this.#drain();
    this.#drainPromise = operation.finally(() => {
      this.#drainPromise = undefined;
    });
    return this.#drainPromise;
  }

  /**
   * Reset the projection cursors only after the caller has reconciled an
   * authoritative Workspace snapshot with an authoritative USD scene snapshot.
   */
  reconcileAfterSnapshot(domainRevision: number, sceneRevision: SceneRevision): void {
    if (this.#drainPromise) {
      throw new Error("Cannot reconcile while scene projection delivery is active");
    }
    if (!Number.isSafeInteger(domainRevision) || domainRevision < 0
      || domainRevision > this.#registry.revision) {
      throw new RangeError("Reconciled domain revision is invalid");
    }
    if (!Number.isSafeInteger(sceneRevision) || sceneRevision < 0) {
      throw new RangeError("Reconciled scene revision is invalid");
    }
    this.#domainRevision = domainRevision;
    this.#sceneRevision = sceneRevision;
    this.#reconciliationRequired = false;
  }

  async #drain(): Promise<SceneProjectionCoordinatorResult> {
    if (this.#reconciliationRequired) {
      return { kind: "blocked", ...this.cursor, mutationCount: 0 };
    }

    const batch = this.#registry.readEvents(this.#domainRevision);
    const plan: SceneProjectionPlan = createSceneProjectionBatch(batch, this.#sceneRevision);
    if (plan.kind === "snapshot-required") {
      this.#reconciliationRequired = true;
      return {
        kind: "reconciliation-required",
        ...this.cursor,
        mutationCount: 0,
        reason: plan.reason,
      };
    }
    if (plan.mutations.length === 0) {
      return { kind: "idle", ...this.cursor, mutationCount: 0 };
    }

    let mutationCount = 0;
    for (let index = 0; index < plan.mutations.length; index += 1) {
      const mutation = plan.mutations[index];
      const event = batch.events[index];
      if (!mutation || !event) {
        this.#reconciliationRequired = true;
        return {
          kind: "reconciliation-required",
          ...this.cursor,
          mutationCount,
          reason: "event-gap",
        };
      }

      let acknowledgement: unknown;
      try {
        acknowledgement = await this.#port.applyMutation(mutation);
      } catch {
        this.#reconciliationRequired = true;
        return {
          kind: "reconciliation-required",
          ...this.cursor,
          mutationCount,
          reason: "transport-outcome-unknown",
        };
      }

      if (
        !isSceneMutationResult(acknowledgement)
        || acknowledgement.sceneId !== this.#sceneId
        || acknowledgement.previousRevision !== this.#sceneRevision
      ) {
        this.#reconciliationRequired = true;
        return {
          kind: "reconciliation-required",
          ...this.cursor,
          mutationCount,
          reason: "invalid-acknowledgement",
        };
      }
      if (!acknowledgement.accepted) {
        this.#reconciliationRequired = true;
        return {
          kind: "reconciliation-required",
          ...this.cursor,
          mutationCount,
          reason: "scene-rejected",
          ...(acknowledgement.reason === undefined
            ? {}
            : { rejectedReason: acknowledgement.reason }),
        };
      }

      this.#sceneRevision = acknowledgement.revision;
      this.#domainRevision = event.revision;
      mutationCount += 1;
    }

    return { kind: "applied", ...this.cursor, mutationCount };
  }
}
