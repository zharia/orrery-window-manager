/* This file is generated from packages/ontology/ontology.json. Do not edit by hand. */
export declare const ORRERY_ONTOLOGY_VERSION: "1.0.0";
export type OntologyTermKind = "entity" | "infrastructure" | "presentation-role" | "protocol-object" | "relationship";
export type OntologyTermStatus = "accepted" | "proposed" | "deprecated" | "superseded";
export type OntologyTermId =
  "orrery:entity/context"
  | "orrery:entity/environment-profile"
  | "orrery:entity/workspace"
  | "orrery:entity/launch-attempt"
  | "orrery:entity/application-instance"
  | "orrery:entity/window"
  | "orrery:role/desktop-component"
  | "orrery:protocol/wayland-surface"
  | "orrery:entity/display-output"
  | "orrery:infrastructure/hyrx-broker"
  | "orrery:infrastructure/context-gateway"
  | "orrery:relation/uses-environment-profile"
  | "orrery:relation/contains-application-instance"
  | "orrery:relation/presents-window"
  | "orrery:relation/owns-window"
  | "orrery:relation/realised-by-surface"
  | "orrery:relation/adjacent-to"
  ;
export interface OntologyTermIdByKind {
  readonly "entity": "orrery:entity/context" | "orrery:entity/environment-profile" | "orrery:entity/workspace" | "orrery:entity/launch-attempt" | "orrery:entity/application-instance" | "orrery:entity/window" | "orrery:entity/display-output";
  readonly "infrastructure": "orrery:infrastructure/hyrx-broker" | "orrery:infrastructure/context-gateway";
  readonly "presentation-role": "orrery:role/desktop-component";
  readonly "protocol-object": "orrery:protocol/wayland-surface";
  readonly "relationship": "orrery:relation/uses-environment-profile" | "orrery:relation/contains-application-instance" | "orrery:relation/presents-window" | "orrery:relation/owns-window" | "orrery:relation/realised-by-surface" | "orrery:relation/adjacent-to";
}
export type OntologyTermIdOfKind<K extends OntologyTermKind> = OntologyTermIdByKind[K];
export interface OntologyMultiplicity { readonly min: number; readonly max: number | null; }
export interface OntologyRelationshipCardinality { readonly domainToRange: OntologyMultiplicity; readonly rangeToDomain: OntologyMultiplicity; }
export interface OntologyRelationshipCardinalityById {
  readonly "orrery:relation/uses-environment-profile": { readonly domainToRange: { readonly min: 1; readonly max: 1; }; readonly rangeToDomain: { readonly min: 0; readonly max: null; }; };
  readonly "orrery:relation/contains-application-instance": { readonly domainToRange: { readonly min: 0; readonly max: null; }; readonly rangeToDomain: { readonly min: 1; readonly max: 1; }; };
  readonly "orrery:relation/presents-window": { readonly domainToRange: { readonly min: 0; readonly max: null; }; readonly rangeToDomain: { readonly min: 1; readonly max: 1; }; };
  readonly "orrery:relation/owns-window": { readonly domainToRange: { readonly min: 0; readonly max: null; }; readonly rangeToDomain: { readonly min: 0; readonly max: 1; }; };
  readonly "orrery:relation/realised-by-surface": { readonly domainToRange: { readonly min: 1; readonly max: 1; }; readonly rangeToDomain: { readonly min: 1; readonly max: 1; }; };
  readonly "orrery:relation/adjacent-to": { readonly domainToRange: { readonly min: 0; readonly max: null; }; readonly rangeToDomain: { readonly min: 0; readonly max: null; }; };
}
export type OntologyRelationshipId = keyof OntologyRelationshipCardinalityById;
export type OntologyRelationshipCardinalityOf<Id extends OntologyRelationshipId> = OntologyRelationshipCardinalityById[Id];
