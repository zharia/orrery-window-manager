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
