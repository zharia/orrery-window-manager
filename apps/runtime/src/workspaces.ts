import type {
  ContextId,
  PresentationId,
  SceneMutation,
  SceneRevision,
  SceneTransform,
  WindowId,
  WorkspaceId,
} from "@orrery/contracts";

export type SurfaceBindingId = string & {
  readonly __brand: "SurfaceBindingId";
};

export interface WorkspaceRecord {
  readonly workspaceId: WorkspaceId;
  readonly presentationId: PresentationId;
  readonly label: string;
}

export interface WindowAssignment {
  readonly windowId: WindowId;
  readonly presentationId: PresentationId;
  readonly workspaceId: WorkspaceId;
  readonly contextId: ContextId;
  readonly surfaceBindingId: SurfaceBindingId;
}

export type WorkspaceDomainEvent =
  | {
      readonly type: "workspace-created";
      readonly revision: number;
      readonly workspaceId: WorkspaceId;
      readonly presentationId: PresentationId;
    }
  | {
      readonly type: "workspace-removed";
      readonly revision: number;
      readonly workspaceId: WorkspaceId;
      readonly presentationId: PresentationId;
    }
  | {
      readonly type: "window-registered";
      readonly revision: number;
      readonly windowId: WindowId;
      readonly workspaceId: WorkspaceId;
      readonly presentationId: PresentationId;
      readonly contextId: ContextId;
      readonly surfaceBindingId: SurfaceBindingId;
    }
  | {
      readonly type: "window-moved";
      readonly revision: number;
      readonly windowId: WindowId;
      readonly presentationId: PresentationId;
      readonly previousWorkspaceId: WorkspaceId;
      readonly workspaceId: WorkspaceId;
      readonly contextId: ContextId;
    }
  | {
      readonly type: "window-unregistered";
      readonly revision: number;
      readonly windowId: WindowId;
      readonly presentationId: PresentationId;
    };

export type WorkspaceCommandFailure =
  | "revision-conflict"
  | "invalid-identity"
  | "already-exists"
  | "not-found"
  | "in-use"
  | "already-assigned";

export type WorkspaceCommandResult<T> =
  | {
      readonly accepted: true;
      readonly revision: number;
      readonly value: T;
      readonly event: WorkspaceDomainEvent;
    }
  | {
      readonly accepted: false;
      readonly revision: number;
      readonly reason: WorkspaceCommandFailure;
    };

export interface WorkspaceEventBatch {
  readonly afterRevision: number;
  /** Events are ordered by domain revision and are never partially returned. */
  readonly events: readonly WorkspaceDomainEvent[];
  readonly oldestAvailableRevision: number;
  readonly latestRevision: number;
  /** A consumer must rebuild from a snapshot before applying events when true. */
  readonly gap: boolean;
}

export interface WorkspaceRegistrySnapshot {
  readonly revision: number;
  readonly navigationRevision: number;
  readonly activeWorkspaceId?: WorkspaceId;
  readonly workspaces: readonly WorkspaceRecord[];
  readonly windows: readonly WindowAssignment[];
}

export interface WorkspaceSwitchResult {
  readonly accepted: boolean;
  readonly revision: number;
  readonly navigationRevision: number;
  readonly activeWorkspaceId?: WorkspaceId;
  readonly changed: boolean;
  readonly reason?: "not-found";
}

const ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$/;

function isId(value: unknown): value is string {
  return typeof value === "string" && ID_PATTERN.test(value);
}

function freezeAssignment(value: WindowAssignment): WindowAssignment {
  return Object.freeze({ ...value });
}

/**
 * Node-owned Workspace identity and assignment registry.
 *
 * This is an in-memory domain service, not a persistence adapter. It owns
 * canonical Workspace assignment; OpenUSD receives revisioned projections
 * only after these domain operations have been accepted.
 */
export class WorkspaceRegistry {
  static readonly EVENT_HISTORY_LIMIT = 4096;
  readonly #workspaces = new Map<WorkspaceId, WorkspaceRecord>();
  readonly #windows = new Map<WindowId, WindowAssignment>();
  readonly #presentationIds = new Set<PresentationId>();
  readonly #surfaceBindings = new Map<SurfaceBindingId, WindowId>();
  readonly #events: WorkspaceDomainEvent[] = [];
  #revision = 0;
  #navigationRevision = 0;
  #activeWorkspaceId: WorkspaceId | undefined;

  get revision(): number {
    return this.#revision;
  }

  get navigationRevision(): number {
    return this.#navigationRevision;
  }

  createWorkspace(
    workspaceId: WorkspaceId,
    presentationId: PresentationId,
    label: string,
    expectedRevision: number,
  ): WorkspaceCommandResult<WorkspaceRecord> {
    const conflict = this.#checkRevision(expectedRevision);
    if (conflict) return conflict;
    if (
      !isId(workspaceId)
      || !isId(presentationId)
      || typeof label !== "string"
      || label.trim().length === 0
    ) return this.#reject("invalid-identity");
    if (this.#workspaces.has(workspaceId) || this.#presentationIds.has(presentationId)) {
      return this.#reject("already-exists");
    }

    const workspace = Object.freeze({ workspaceId, presentationId, label: label.trim() });
    this.#workspaces.set(workspaceId, workspace);
    this.#presentationIds.add(presentationId);
    this.#revision += 1;
    return this.#accept(workspace, {
      type: "workspace-created",
      revision: this.#revision,
      workspaceId,
      presentationId,
    });
  }

  removeWorkspace(
    workspaceId: WorkspaceId,
    expectedRevision: number,
  ): WorkspaceCommandResult<WorkspaceId> {
    const conflict = this.#checkRevision(expectedRevision);
    if (conflict) return conflict;
    if (!isId(workspaceId)) return this.#reject("invalid-identity");
    const workspace = this.#workspaces.get(workspaceId);
    if (!workspace) return this.#reject("not-found");
    if ([...this.#windows.values()].some((window) => window.workspaceId === workspaceId)) {
      return this.#reject("in-use");
    }

    this.#workspaces.delete(workspaceId);
    this.#presentationIds.delete(workspace.presentationId);
    this.#revision += 1;
    if (this.#activeWorkspaceId === workspaceId) {
      this.#activeWorkspaceId = undefined;
      this.#navigationRevision += 1;
    }
    return this.#accept(workspaceId, {
      type: "workspace-removed",
      revision: this.#revision,
      workspaceId,
      presentationId: workspace.presentationId,
    });
  }

  registerWindow(
    assignment: WindowAssignment,
    expectedRevision: number,
  ): WorkspaceCommandResult<WindowAssignment> {
    const conflict = this.#checkRevision(expectedRevision);
    if (conflict) return conflict;
    if (
      !assignment
      || !isId(assignment.windowId)
      || !isId(assignment.presentationId)
      || !isId(assignment.workspaceId)
      || !isId(assignment.surfaceBindingId)
      || !isId(assignment.contextId)
    ) return this.#reject("invalid-identity");
    if (!this.#workspaces.has(assignment.workspaceId)) return this.#reject("not-found");
    if (
      this.#windows.has(assignment.windowId)
      || this.#presentationIds.has(assignment.presentationId)
      || this.#surfaceBindings.has(assignment.surfaceBindingId)
    ) return this.#reject("already-exists");

    const frozen = freezeAssignment(assignment);
    this.#windows.set(frozen.windowId, frozen);
    this.#presentationIds.add(frozen.presentationId);
    this.#surfaceBindings.set(frozen.surfaceBindingId, frozen.windowId);
    this.#revision += 1;
    return this.#accept(frozen, {
      type: "window-registered",
      revision: this.#revision,
      windowId: frozen.windowId,
      workspaceId: frozen.workspaceId,
      presentationId: frozen.presentationId,
      contextId: frozen.contextId,
      surfaceBindingId: frozen.surfaceBindingId,
    });
  }

  moveWindow(
    windowId: WindowId,
    targetWorkspaceId: WorkspaceId,
    expectedRevision: number,
  ): WorkspaceCommandResult<WindowAssignment> {
    const conflict = this.#checkRevision(expectedRevision);
    if (conflict) return conflict;
    if (!isId(windowId) || !isId(targetWorkspaceId)) {
      return this.#reject("invalid-identity");
    }
    const current = this.#windows.get(windowId);
    if (!current || !this.#workspaces.has(targetWorkspaceId)) {
      return this.#reject("not-found");
    }
    if (current.workspaceId === targetWorkspaceId) return this.#reject("already-assigned");

    const moved = freezeAssignment({ ...current, workspaceId: targetWorkspaceId });
    this.#windows.set(windowId, moved);
    this.#revision += 1;
    return this.#accept(moved, {
      type: "window-moved",
      revision: this.#revision,
      windowId,
      presentationId: current.presentationId,
      previousWorkspaceId: current.workspaceId,
      workspaceId: targetWorkspaceId,
      contextId: current.contextId,
    });
  }

  unregisterWindow(
    windowId: WindowId,
    expectedRevision: number,
  ): WorkspaceCommandResult<WindowAssignment> {
    const conflict = this.#checkRevision(expectedRevision);
    if (conflict) return conflict;
    if (!isId(windowId)) return this.#reject("invalid-identity");
    const current = this.#windows.get(windowId);
    if (!current) return this.#reject("not-found");

    this.#windows.delete(windowId);
    this.#presentationIds.delete(current.presentationId);
    this.#surfaceBindings.delete(current.surfaceBindingId);
    this.#revision += 1;
    return this.#accept(current, {
      type: "window-unregistered",
      revision: this.#revision,
      windowId,
      presentationId: current.presentationId,
    });
  }

  /**
   * Navigation is deliberately orthogonal to domain assignment and revision.
   * Switching Workspace cannot move windows or alter Context membership.
   */
  switchWorkspace(workspaceId: WorkspaceId): WorkspaceSwitchResult {
    if (!isId(workspaceId) || !this.#workspaces.has(workspaceId)) {
      return {
        accepted: false,
        revision: this.#revision,
        navigationRevision: this.#navigationRevision,
        ...(this.#activeWorkspaceId === undefined
          ? {}
          : { activeWorkspaceId: this.#activeWorkspaceId }),
        changed: false,
        reason: "not-found",
      };
    }
    if (this.#activeWorkspaceId === workspaceId) {
      return {
        accepted: true,
        revision: this.#revision,
        navigationRevision: this.#navigationRevision,
        activeWorkspaceId: workspaceId,
        changed: false,
      };
    }

    this.#activeWorkspaceId = workspaceId;
    this.#navigationRevision += 1;
    return {
      accepted: true,
      revision: this.#revision,
      navigationRevision: this.#navigationRevision,
      activeWorkspaceId: workspaceId,
      changed: true,
    };
  }

  /**
   * Read the bounded in-memory domain event journal after a known revision.
   *
   * A gap means the requested cursor predates retained history. Consumers
   * must discard incremental assumptions and rebuild from snapshot().
   */
  readEvents(afterRevision: number): WorkspaceEventBatch {
    if (!Number.isSafeInteger(afterRevision) || afterRevision < 0) {
      throw new RangeError("Workspace event cursor must be a non-negative safe integer");
    }
    if (afterRevision > this.#revision) {
      throw new RangeError("Workspace event cursor is ahead of the domain revision");
    }
    const oldestAvailableRevision = this.#events[0]?.revision ?? this.#revision + 1;
    const events = this.#events.filter((event) => event.revision > afterRevision);
    return Object.freeze({
      afterRevision,
      events: Object.freeze(events),
      oldestAvailableRevision,
      latestRevision: this.#revision,
      gap: afterRevision < oldestAvailableRevision - 1,
    });
  }

  snapshot(): WorkspaceRegistrySnapshot {
    const workspaces = [...this.#workspaces.values()]
      .sort((left, right) => left.workspaceId.localeCompare(right.workspaceId));
    const windows = [...this.#windows.values()]
      .sort((left, right) => left.windowId.localeCompare(right.windowId));
    return Object.freeze({
      revision: this.#revision,
      navigationRevision: this.#navigationRevision,
      ...(this.#activeWorkspaceId === undefined
        ? {}
        : { activeWorkspaceId: this.#activeWorkspaceId }),
      workspaces: Object.freeze(workspaces),
      windows: Object.freeze(windows),
    });
  }

  #checkRevision(expectedRevision: number): WorkspaceCommandResult<never> | undefined {
    if (!Number.isSafeInteger(expectedRevision) || expectedRevision < 0) {
      return this.#reject("invalid-identity");
    }
    if (expectedRevision !== this.#revision) return this.#reject("revision-conflict");
    return undefined;
  }

  #reject<T = never>(reason: WorkspaceCommandFailure): WorkspaceCommandResult<T> {
    return { accepted: false, revision: this.#revision, reason };
  }

  #accept<T>(
    value: T,
    event: WorkspaceDomainEvent,
  ): WorkspaceCommandResult<T> {
    const immutableEvent = Object.freeze(event);
    this.#events.push(immutableEvent);
    if (this.#events.length > WorkspaceRegistry.EVENT_HISTORY_LIMIT) {
      this.#events.splice(0, this.#events.length - WorkspaceRegistry.EVENT_HISTORY_LIMIT);
    }
    return { accepted: true, revision: this.#revision, value, event: immutableEvent };
  }
}


/**
 * Convert an accepted Node domain event into one scene-service projection.
 * The scene revision is supplied independently; domain and USD revisions
 * are distinct clocks and must never be conflated.
 */
export function createSceneProjectionMutation(
  event: WorkspaceDomainEvent,
  sceneRevision: SceneRevision,
  mutationId: string,
): SceneMutation | undefined {
  if (
    !isId(mutationId)
    || !Number.isSafeInteger(sceneRevision)
    || sceneRevision < 0
  ) return undefined;

  const base = { mutationId, expectedRevision: sceneRevision };

  switch (event.type) {
    case "workspace-created":
      return {
        ...base,
        layerId: "layer-workspace",
        operation: "upsert-workspace",
        node: {
          kind: "workspace",
          workspaceId: event.workspaceId,
          presentationId: event.presentationId,
          transform: IDENTITY_SCENE_TRANSFORM,
          defaultView: DEFAULT_WORKSPACE_VIEW,
          visible: true,
        },
      };
    case "workspace-removed":
      return {
        ...base,
        layerId: "layer-workspace",
        operation: "remove-presentation",
        presentationId: event.presentationId,
      };
    case "window-registered":
      return {
        ...base,
        layerId: "layer-runtime",
        operation: "upsert-window",
        node: {
          kind: "window",
          windowId: event.windowId,
          workspaceId: event.workspaceId,
          contextId: event.contextId,
          presentationId: event.presentationId,
          surfaceBindingId: event.surfaceBindingId,
          transform: IDENTITY_SCENE_TRANSFORM,
          visible: true,
        },
      };
    case "window-moved":
      return {
        ...base,
        layerId: "layer-runtime",
        operation: "move-window-workspace",
        presentationId: event.presentationId,
        workspaceId: event.workspaceId,
      };
    case "window-unregistered":
      return {
        ...base,
        layerId: "layer-runtime",
        operation: "remove-presentation",
        presentationId: event.presentationId,
      };
  }
}

const DEFAULT_WORKSPACE_VIEW = Object.freeze({
  transform: Object.freeze({
    space: "parent-local",
    matrix: Object.freeze([
      1, 0, 0, 0,
      0, 1, 0, 0,
      0, 0, 1, 0,
      0, 0, 5, 1,
    ]) as SceneTransform["matrix"],
  }),
  projection: "perspective",
  focalLengthMm: 50,
  horizontalApertureMm: 36,
  verticalApertureMm: 24,
  clippingRangeMeters: Object.freeze([0.1, 10000]) as readonly [number, number],
} as const);

const IDENTITY_SCENE_TRANSFORM = Object.freeze({
  space: "parent-local",
  matrix: Object.freeze([
    1, 0, 0, 0,
    0, 1, 0, 0,
    0, 0, 1, 0,
    0, 0, 0, 1,
  ]) as unknown as SceneTransform["matrix"],
}) satisfies SceneTransform;


export type SceneProjectionPlan =
  | {
      readonly kind: "mutations";
      readonly domainRevision: number;
      readonly sceneRevision: SceneRevision;
      readonly mutations: readonly SceneMutation[];
    }
  | {
      readonly kind: "snapshot-required";
      readonly domainRevision: number;
      readonly sceneRevision: SceneRevision;
      readonly reason: "history-gap" | "event-gap" | "invalid-scene-revision";
    };

const IDENTITY_SCENE_MATRIX = [
  1, 0, 0, 0,
  0, 1, 0, 0,
  0, 0, 1, 0,
  0, 0, 0, 1,
] as const;

/**
 * Turn a contiguous retained domain-event batch into ordered scene mutations.
 * A gap or an unrecognised event sequence requires full snapshot reconciliation.
 * The caller supplies the independent current USD scene revision.
 */
export function createSceneProjectionBatch(
  batch: WorkspaceEventBatch,
  sceneRevision: SceneRevision,
): SceneProjectionPlan {
  if (!Number.isSafeInteger(sceneRevision) || sceneRevision < 0) {
    return {
      kind: "snapshot-required",
      domainRevision: batch.latestRevision,
      sceneRevision,
      reason: "invalid-scene-revision",
    };
  }
  if (batch.gap) {
    return {
      kind: "snapshot-required",
      domainRevision: batch.latestRevision,
      sceneRevision,
      reason: "history-gap",
    };
  }

  let expectedDomainRevision = batch.afterRevision + 1;
  for (const event of batch.events) {
    if (event.revision !== expectedDomainRevision) {
      return {
        kind: "snapshot-required",
        domainRevision: batch.latestRevision,
        sceneRevision,
        reason: "event-gap",
      };
    }
    expectedDomainRevision += 1;
  }
  if (
    (batch.events.length === 0 && batch.latestRevision !== batch.afterRevision)
    || (batch.events.length > 0
      && batch.events[batch.events.length - 1]?.revision !== batch.latestRevision)
  ) {
    return {
      kind: "snapshot-required",
      domainRevision: batch.latestRevision,
      sceneRevision,
      reason: "event-gap",
    };
  }
  if (!Number.isSafeInteger(sceneRevision + batch.events.length)) {
    return {
      kind: "snapshot-required",
      domainRevision: batch.latestRevision,
      sceneRevision,
      reason: "invalid-scene-revision",
    };
  }

  const mutations: SceneMutation[] = [];
  batch.events.forEach((event, index) => {
    const expectedRevision = (sceneRevision + index) as SceneRevision;
    const mutationId = `domain-${event.revision}-${event.type}`;
    switch (event.type) {
      case "workspace-created":
        mutations.push({
          mutationId,
          expectedRevision,
          layerId: "layer-workspace",
          operation: "upsert-workspace",
          node: {
            kind: "workspace",
            workspaceId: event.workspaceId,
            presentationId: event.presentationId,
            transform: { space: "parent-local", matrix: IDENTITY_SCENE_MATRIX },
            defaultView: DEFAULT_WORKSPACE_VIEW,
            visible: true,
          },
        });
        break;
      case "workspace-removed":
        mutations.push({
          mutationId,
          expectedRevision,
          layerId: "layer-workspace",
          operation: "remove-presentation",
          presentationId: event.presentationId,
        });
        break;
      case "window-registered":
        mutations.push({
          mutationId,
          expectedRevision,
          layerId: "layer-runtime",
          operation: "upsert-window",
          node: {
            kind: "window",
            windowId: event.windowId,
            workspaceId: event.workspaceId,
            presentationId: event.presentationId,
            surfaceBindingId: event.surfaceBindingId,
            ...(event.contextId === undefined ? {} : { contextId: event.contextId }),
            transform: { space: "parent-local", matrix: IDENTITY_SCENE_MATRIX },
            visible: true,
          },
        });
        break;
      case "window-moved":
        mutations.push({
          mutationId,
          expectedRevision,
          layerId: "layer-runtime",
          operation: "move-window-workspace",
          presentationId: event.presentationId,
          workspaceId: event.workspaceId,
        });
        break;
      case "window-unregistered":
        mutations.push({
          mutationId,
          expectedRevision,
          layerId: "layer-runtime",
          operation: "remove-presentation",
          presentationId: event.presentationId,
        });
        break;
    }
  });

  return {
    kind: "mutations",
    domainRevision: batch.latestRevision,
    sceneRevision,
    mutations: Object.freeze(mutations),
  };
}
