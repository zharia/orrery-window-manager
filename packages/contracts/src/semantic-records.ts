import type { OntologyRelationshipId, OntologyTermId } from "@orrery/ontology/generated";

/**
 * Ontology terms classify records; record identifiers identify instances.
 * These are separate namespaces and must never be substituted for one another.
 */
export type OntologyObjectTermId = Exclude<OntologyTermId, OntologyRelationshipId>;

export interface SemanticObjectReference {
  readonly recordId: string;
  readonly termId: OntologyObjectTermId;
}

/** Syntactic endpoint shape before ontology-registry resolution. */
export interface SemanticObjectReferenceEnvelope {
  readonly recordId: string;
  readonly termId: string;
}

export interface SemanticObjectRecord {
  readonly recordType: "object";
  readonly recordId: string;
  readonly ontologyVersion: string;
  readonly termId: OntologyObjectTermId;
  readonly properties: Readonly<Record<string, unknown>>;
}

/** Envelope-level shape; termId is not yet narrowed to a registered term. */
export interface SemanticObjectRecordEnvelope {
  readonly recordType: "object";
  readonly recordId: string;
  readonly ontologyVersion: string;
  readonly termId: string;
  readonly properties: Readonly<Record<string, unknown>>;
}

export interface SemanticRelationshipRecord {
  readonly recordType: "relationship";
  readonly recordId: string;
  readonly ontologyVersion: string;
  readonly relationshipId: OntologyRelationshipId;
  readonly domain: SemanticObjectReference;
  readonly range: SemanticObjectReference;
}

/** Envelope-level shape; IDs are syntax-checked, not registry-resolved. */
export interface SemanticRelationshipRecordEnvelope {
  readonly recordType: "relationship";
  readonly recordId: string;
  readonly ontologyVersion: string;
  readonly relationshipId: string;
  readonly domain: SemanticObjectReferenceEnvelope;
  readonly range: SemanticObjectReferenceEnvelope;
}

export type SemanticRecord = SemanticObjectRecord | SemanticRelationshipRecord;
export type SemanticRecordEnvelope = SemanticObjectRecordEnvelope | SemanticRelationshipRecordEnvelope;

const OBJECT_TERM_ID = /^orrery:(?:entity|role|protocol|infrastructure)\/[a-z0-9][a-z0-9-]*$/;
const RELATIONSHIP_TERM_ID = /^orrery:relation\/[a-z0-9][a-z0-9-]*$/;
const SEMANTIC_VERSION = /^\d+\.\d+\.\d+$/;

function isRecord(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const prototype = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

function isNonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

function isObjectReference(value: unknown): value is SemanticObjectReferenceEnvelope {
  return isRecord(value)
    && isNonEmptyString(value.recordId)
    && typeof value.termId === "string"
    && OBJECT_TERM_ID.test(value.termId);
}

/**
 * Checks only the transport-neutral record envelope. It does not resolve
 * ontology terms, validate property values, or prove graph cardinalities.
 */
export function isSemanticRecordEnvelope(value: unknown): value is SemanticRecordEnvelope {
  if (!isRecord(value)
    || !isNonEmptyString(value.recordId)
    || typeof value.ontologyVersion !== "string"
    || !SEMANTIC_VERSION.test(value.ontologyVersion)) return false;

  if (value.recordType === "object") {
    return typeof value.termId === "string"
      && OBJECT_TERM_ID.test(value.termId)
      && isRecord(value.properties);
  }

  if (value.recordType === "relationship") {
    return typeof value.relationshipId === "string"
      && RELATIONSHIP_TERM_ID.test(value.relationshipId)
      && isObjectReference(value.domain)
      && isObjectReference(value.range);
  }

  return false;
}
