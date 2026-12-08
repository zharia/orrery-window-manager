/** Versioned transport-neutral protocol envelope. */
import type {
  OntologyMultiplicity,
  OntologyRelationshipCardinality,
  OntologyRelationshipCardinalityById,
  OntologyRelationshipCardinalityOf,
  OntologyRelationshipId,
  OntologyTermId,
  OntologyTermIdOfKind,
  OntologyTermKind,
} from "@orrery/ontology/generated";

export type {
  OntologyMultiplicity,
  OntologyRelationshipCardinality,
  OntologyRelationshipCardinalityById,
  OntologyRelationshipCardinalityOf,
  OntologyRelationshipId,
  OntologyTermId,
  OntologyTermIdOfKind,
  OntologyTermKind,
};
export type ContextTermId = Extract<OntologyTermIdOfKind<"entity">, "orrery:entity/context">;
export type WorkspaceTermId = Extract<OntologyTermIdOfKind<"entity">, "orrery:entity/workspace">;
export const PROTOCOL_VERSION = 1 as const;
export type ContextId = string & { readonly __brand: "ContextId" };
export type WorkspaceId = string & { readonly __brand: "WorkspaceId" };

export interface EnvelopeBase {
  readonly protocolVersion: typeof PROTOCOL_VERSION;
  readonly messageId: string;
  readonly correlationId: string;
  readonly sequence: number;
}

export interface CommandEnvelope<T = unknown> extends EnvelopeBase {
  readonly kind: "command";
  readonly command: string;
  readonly payload: T;
}

export interface QueryEnvelope<T = unknown> extends EnvelopeBase {
  readonly kind: "query";
  readonly query: string;
  readonly payload: T;
}

export interface EventEnvelope<T = unknown> extends EnvelopeBase {
  readonly kind: "event";
  readonly event: string;
  readonly payload: T;
}

export interface AckEnvelope extends EnvelopeBase {
  readonly kind: "ack";
  readonly accepted: boolean;
  readonly duplicate: boolean;
}

export interface ErrorEnvelope extends EnvelopeBase {
  readonly kind: "error";
  readonly error: {
    readonly code: string;
    readonly message: string;
    readonly retryable: boolean;
  };
}

export interface SnapshotEnvelope<T = unknown> extends EnvelopeBase {
  readonly kind: "snapshot";
  readonly snapshotVersion: number;
  readonly payload: T;
}

export type ProtocolEnvelope<T = unknown> =
  | CommandEnvelope<T>
  | QueryEnvelope<T>
  | EventEnvelope<T>
  | AckEnvelope
  | ErrorEnvelope
  | SnapshotEnvelope<T>;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function hasPayload(value: Record<string, unknown>): boolean {
  return Object.prototype.hasOwnProperty.call(value, "payload");
}

/**
 * Validates the common envelope and discriminant-specific structural fields.
 * Payload schemas remain owned by the command/query/event contract that names them.
 */
export function isEnvelope(value: unknown): value is ProtocolEnvelope {
  if (!isRecord(value)
    || value.protocolVersion !== PROTOCOL_VERSION
    || typeof value.messageId !== "string"
    || value.messageId.trim().length === 0
    || typeof value.correlationId !== "string"
    || value.correlationId.trim().length === 0
    || typeof value.sequence !== "number"
    || !Number.isSafeInteger(value.sequence)
    || value.sequence < 0) return false;

  if (value.kind === "command") {
    return typeof value.command === "string" && value.command.trim().length > 0 && hasPayload(value);
  }
  if (value.kind === "query") {
    return typeof value.query === "string" && value.query.trim().length > 0 && hasPayload(value);
  }
  if (value.kind === "event") {
    return typeof value.event === "string" && value.event.trim().length > 0 && hasPayload(value);
  }
  if (value.kind === "ack") {
    return typeof value.accepted === "boolean" && typeof value.duplicate === "boolean";
  }
  if (value.kind === "error") {
    return isRecord(value.error)
      && typeof value.error.code === "string"
      && value.error.code.trim().length > 0
      && typeof value.error.message === "string"
      && typeof value.error.retryable === "boolean";
  }
  if (value.kind === "snapshot") {
    return typeof value.snapshotVersion === "number"
      && Number.isSafeInteger(value.snapshotVersion)
      && value.snapshotVersion > 0
      && hasPayload(value);
  }
  return false;
}


/**
 * Connection bootstrap messages are deliberately separate from normal envelopes:
 * peers must be able to negotiate before either side assumes a protocol version.
 */
export interface ProtocolHello {
  readonly kind: "hello";
  readonly minimumVersion: number;
  readonly maximumVersion: number;
  readonly nonce: string;
}

export interface ProtocolWelcome {
  readonly kind: "welcome";
  readonly selectedVersion: number;
  readonly nonce: string;
}

export type ProtocolHandshake = ProtocolHello | ProtocolWelcome;

export function isProtocolHello(value: unknown): value is ProtocolHello {
  if (!isRecord(value)) return false;
  return value.kind === "hello"
    && Number.isSafeInteger(value.minimumVersion)
    && Number.isSafeInteger(value.maximumVersion)
    && (value.minimumVersion as number) > 0
    && (value.maximumVersion as number) >= (value.minimumVersion as number)
    && typeof value.nonce === "string"
    && value.nonce.length >= 16
    && value.nonce.length <= 128;
}

export function isProtocolWelcome(value: unknown): value is ProtocolWelcome {
  if (!isRecord(value)) return false;
  return value.kind === "welcome"
    && Number.isSafeInteger(value.selectedVersion)
    && (value.selectedVersion as number) > 0
    && typeof value.nonce === "string"
    && value.nonce.length >= 16
    && value.nonce.length <= 128;
}

/** Select the highest mutually supported version, or return undefined. */
export function negotiateProtocolVersion(
  hello: ProtocolHello,
  supportedVersions: readonly number[],
): number | undefined {
  if (!isProtocolHello(hello)) return undefined;
  const candidates = supportedVersions.filter((version) =>
    Number.isSafeInteger(version)
      && version >= hello.minimumVersion
      && version <= hello.maximumVersion,
  );
  return candidates.length === 0 ? undefined : Math.max(...candidates);
}

export * from "./semantic-records.js";

export * from "./scene.js";

export * from "./spatial.js";

export * from "./spatial-surface-geometry.js";

export * from "./volume.js";

export * from "./spatial-scene-feed.js";

export * from "./scene-session.js";

export * from "./volume-admission.js";

export * from "./volume-render-pass.js";
