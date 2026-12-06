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
export interface EnvelopeBase { readonly protocolVersion: typeof PROTOCOL_VERSION; readonly messageId: string; readonly correlationId: string; readonly sequence: number; }
export interface CommandEnvelope<T = unknown> extends EnvelopeBase { readonly kind: "command"; readonly command: string; readonly payload: T; }
export interface EventEnvelope<T = unknown> extends EnvelopeBase { readonly kind: "event"; readonly event: string; readonly payload: T; }
export interface ErrorEnvelope extends EnvelopeBase { readonly kind: "error"; readonly error: { readonly code: string; readonly message: string; readonly retryable: boolean }; }
export function isEnvelope(value: unknown): value is EnvelopeBase & Record<string, unknown> {
  if (typeof value !== "object" || value === null) return false;
  const v = value as Record<string, unknown>;
  return v.protocolVersion === PROTOCOL_VERSION && typeof v.messageId === "string" && typeof v.correlationId === "string" && typeof v.sequence === "number" && Number.isSafeInteger(v.sequence) && v.sequence >= 0 && (v.kind === "command" || v.kind === "event" || v.kind === "error");
}

export * from "./semantic-records.js";
