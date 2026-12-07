import {
  isSceneMutationResult,
  type SceneId,
  type SceneMutation,
  type SceneRevision,
} from "@orrery/contracts";
import {
  createSceneProjectionBatch,
  type SceneProjectionPlan,
  WorkspaceRegistry,
  type WorkspaceRegistrySnapshot,
} from "./workspaces.js";

export interface WorkspaceSceneDomainProjection {
  readonly sceneId: SceneId;
  readonly domainRevision: number;
  readonly workspaces: readonly Pick<
    WorkspaceRegistrySnapshot["workspaces"][number],
    "workspaceId" | "presentationId"
  >[];
  readonly windows: readonly Pick<
    WorkspaceRegistrySnapshot["windows"][number],
    "windowId" | "workspaceId" | "contextId" | "presentationId" | "surfaceBindingId"
  >[];
}

/**
 * Build a domain-only projection from Node's authoritative Workspace snapshot.
 * It deliberately contains no transforms, visibility, frame mappings or USD
 * layer opinions: those belong to the OpenUSD scene service and must survive
 * domain reconciliation rather than being replaced with invented defaults.
 */
export function createWorkspaceDomainProjection(
  domainSnapshot: WorkspaceRegistrySnapshot,
  sceneId: SceneId,
): WorkspaceSceneDomainProjection {
  if (!Number.isSafeInteger(domainSnapshot.revision) || domainSnapshot.revision < 0) {
    throw new RangeError("Workspace domain snapshot revision is invalid");
  }
  return Object.freeze({
    sceneId,
    domainRevision: domainSnapshot.revision,
    workspaces: Object.freeze(domainSnapshot.workspaces.map((workspace) => Object.freeze({
      workspaceId: workspace.workspaceId,
      presentationId: workspace.presentationId,
    }))),
    windows: Object.freeze(domainSnapshot.windows.map((window) => Object.freeze({
      windowId: window.windowId,
      workspaceId: window.workspaceId,
      contextId: window.contextId,
      presentationId: window.presentationId,
      surfaceBindingId: window.surfaceBindingId,
    }))),
  });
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
