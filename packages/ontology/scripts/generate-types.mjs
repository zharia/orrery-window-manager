import { readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { validateOntology } from "../src/index.mjs";

const root = new URL("../", import.meta.url);
const sourcePath = new URL("ontology.json", root);
const outputPath = new URL("src/generated.d.ts", root);

export function renderOntologyTypes(ontology) {
  const errors = validateOntology(ontology);
  if (errors.length) {
    throw new Error(`Cannot generate types from invalid ontology:\n${errors.map(error => `- ${error.path}: ${error.message}`).join("\n")}`);
  }

  const groups = [...new Set(ontology.terms.map(term => term.kind))].sort();
  const lines = [
    "/* This file is generated from packages/ontology/ontology.json. Do not edit by hand. */",
    `export declare const ORRERY_ONTOLOGY_VERSION: ${JSON.stringify(ontology.ontologyVersion)};`,
    "export type OntologyTermKind = " + groups.map(value => JSON.stringify(value)).join(" | ") + ";",
    'export type OntologyTermStatus = "accepted" | "proposed" | "deprecated" | "superseded";',
    "export type OntologyTermId =",
    ...ontology.terms.map((term, index) => `  ${index === 0 ? "" : "| "}${JSON.stringify(term.id)}`),
    "  ;",
    "export interface OntologyTermIdByKind {",
    ...groups.map(kind => {
      const ids = ontology.terms.filter(term => term.kind === kind).map(term => JSON.stringify(term.id));
      return `  readonly ${JSON.stringify(kind)}: ${ids.length ? ids.join(" | ") : "never"};`;
    }),
    "}",
    "export type OntologyTermIdOfKind<K extends OntologyTermKind> = OntologyTermIdByKind[K];",
    "export interface OntologyMultiplicity { readonly min: number; readonly max: number | null; }",
    "export interface OntologyRelationshipCardinality { readonly domainToRange: OntologyMultiplicity; readonly rangeToDomain: OntologyMultiplicity; }",
    "export interface OntologyRelationshipCardinalityById {",
    ...ontology.terms.filter(term => term.kind === "relationship").map(term => {
      const renderMultiplicity = value => `{ readonly min: ${value.min}; readonly max: ${value.max === null ? "null" : value.max}; }`;
      return `  readonly ${JSON.stringify(term.id)}: { readonly domainToRange: ${renderMultiplicity(term.cardinality.domainToRange)}; readonly rangeToDomain: ${renderMultiplicity(term.cardinality.rangeToDomain)}; };`;
    }),
    "}",
    "export type OntologyRelationshipId = keyof OntologyRelationshipCardinalityById;",
    "export type OntologyRelationshipCardinalityOf<Id extends OntologyRelationshipId> = OntologyRelationshipCardinalityById[Id];",
    "",
  ];
  return lines.join("\n");
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const ontology = JSON.parse(await readFile(fileURLToPath(sourcePath), "utf8"));
  const generated = renderOntologyTypes(ontology);
  const check = process.argv.includes("--check");
  
  if (check) {
    let current;
    try {
      current = await readFile(fileURLToPath(outputPath), "utf8");
    } catch {
      current = undefined;
    }
    if (current !== generated) {
      process.stderr.write("Generated ontology types are stale. Run 'pnpm --filter @orrery/ontology generate'.\n");
      process.exitCode = 1;
    } else {
      process.stdout.write("Generated ontology types are current.\n");
    }
  } else {
    await writeFile(fileURLToPath(outputPath), generated, "utf8");
    process.stdout.write(`Generated ontology types for ${ontology.terms.length} terms (v${ontology.ontologyVersion}).\n`);
  }
  
}
