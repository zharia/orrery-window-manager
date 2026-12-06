import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { loadOntology, validateOntology } from "../src/index.mjs";
import { renderOntologyTypes } from "../scripts/generate-types.mjs";

test("canonical ontology is valid", async () => {
  const ontology = await loadOntology();
  assert.equal(ontology.ontology, "orrery");
  assert.equal(ontology.ontologyVersion, "1.0.0");
  assert.equal(ontology.terms.length, 17);
});

test("term identifiers are unique", async () => {
  const ontology = await loadOntology();
  const ids = ontology.terms.map(term => term.id);
  assert.equal(new Set(ids).size, ids.length);
});

test("every relationship reference resolves", async () => {
  const ontology = await loadOntology();
  const ids = new Set(ontology.terms.map(term => term.id));
  for (const term of ontology.terms.filter(term => term.kind === "relationship")) {
    for (const field of ["domain", "range"]) {
      if (term[field]) assert.ok(ids.has(term[field]), `${term.id} has unresolved ${field}`);
    }
  }
});

test("duplicate identifiers are rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  ontology.terms.push(structuredClone(ontology.terms[0]));
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Duplicate term ID")));
});

test("identifier namespace must agree with term kind", async () => {
  const ontology = structuredClone(await loadOntology());
  ontology.terms[0].id = "orrery:protocol/context";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("does not match term kind")));
});

test("unresolved relationship references are rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.kind === "relationship");
  relation.domain = "orrery:entity/does-not-exist";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Unresolved term reference")));
});

test("relationship endpoints must be declared by term or kind", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.kind === "relationship");
  delete relation.domain;
  delete relation.domainKind;
  assert.ok(validateOntology(ontology).some(error => error.path.endsWith(".domain")));
});

test("relationship endpoint kinds must match referenced terms", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.id === "orrery:relation/realised-by-surface");
  relation.rangeKind = "entity";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("does not match rangeKind")));
});

test("relationship cardinality requires both directions", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.kind === "relationship");
  delete relation.cardinality.rangeToDomain;
  assert.ok(validateOntology(ontology).some(error => error.message.includes("domainToRange and rangeToDomain")));
});

test("relationship cardinality rejects max less than min", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.id === "orrery:relation/presents-window");
  relation.cardinality.domainToRange = { min: 2, max: 1 };
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Maximum multiplicity cannot be less than minimum")));
});

test("symmetric relationships require symmetric multiplicities", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.id === "orrery:relation/adjacent-to");
  relation.cardinality.rangeToDomain.max = 3;
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Symmetric relationships")));
});

test("invalid property cardinality is rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  ontology.terms[0].properties.identity.cardinality = "many-ish";
  assert.ok(validateOntology(ontology).some(error => error.path.endsWith(".properties.identity")));
});

test("missing term ownership is rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  delete ontology.terms[0].owner;
  assert.ok(validateOntology(ontology).some(error => error.path.endsWith(".owner")));
});

test("duplicate controlled values are rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  ontology.controlledValues["launch-outcome"].push("requested");
  assert.ok(validateOntology(ontology).some(error => error.message.includes("must be unique")));
});

test("generated TypeScript identifiers are deterministic and kind-aware", async () => {
  const ontology = await loadOntology();
  const first = renderOntologyTypes(ontology);
  const second = renderOntologyTypes(ontology);
  assert.equal(first, second);
  assert.ok(first.includes('"orrery:entity/context"'));
  assert.ok(first.includes('readonly "protocol-object": "orrery:protocol/wayland-surface"'));
  assert.ok(first.includes('export interface OntologyMultiplicity { readonly min: number; readonly max: number | null; }'));
  assert.ok(first.includes('"orrery:relation/presents-window": { readonly domainToRange: { readonly min: 0; readonly max: null; }; readonly rangeToDomain: { readonly min: 1; readonly max: 1; }; }'));
  assert.ok(first.includes('export type OntologyRelationshipCardinalityOf<Id extends OntologyRelationshipId> = OntologyRelationshipCardinalityById[Id];'));
});

test("generated TypeScript file matches the canonical ontology", async () => {
  const ontology = await loadOntology();
  const generatedPath = new URL("../src/generated.d.ts", import.meta.url);
  const generated = await readFile(fileURLToPath(generatedPath), "utf8");
  assert.equal(generated, renderOntologyTypes(ontology));
});


test("relationship cardinality declarations are fully machine-readable", async () => {
  const ontology = await loadOntology();
  for (const relation of ontology.terms.filter(term => term.kind === "relationship")) {
    assert.deepEqual(Object.keys(relation.cardinality).sort(), ["domainToRange", "rangeToDomain"]);
    for (const multiplicity of Object.values(relation.cardinality)) {
      assert.ok(Number.isSafeInteger(multiplicity.min) && multiplicity.min >= 0);
      assert.ok(multiplicity.max === null || (Number.isSafeInteger(multiplicity.max) && multiplicity.max >= multiplicity.min));
    }
  }
});

test("JSON Schema property cardinality pattern matches supported compact notation", async () => {
  const schemaPath = new URL("../ontology.schema.json", import.meta.url);
  const schema = JSON.parse(await readFile(fileURLToPath(schemaPath), "utf8"));
  const pattern = new RegExp(schema.$defs.term.properties.properties.additionalProperties.properties.cardinality.pattern);
  assert.equal(pattern.test("1"), true);
  assert.equal(pattern.test("0..1"), true);
  assert.equal(pattern.test("0..n"), true);
  assert.equal(pattern.test("many-ish"), false);
});

test("JSON Schema document is valid JSON and accepts semantic versions", async () => {
  const schemaPath = new URL("../ontology.schema.json", import.meta.url);
  const schema = JSON.parse(await readFile(fileURLToPath(schemaPath), "utf8"));
  assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema");
  const versionPattern = new RegExp(schema.properties.ontologyVersion.pattern);
  assert.equal(versionPattern.test("1.0.0"), true);
  assert.equal(versionPattern.test("1.x.0"), false);
});


test("namespaced property types must resolve to non-relationship ontology terms", async () => {
  const ontology = structuredClone(await loadOntology());
  const context = ontology.terms.find(term => term.id === "orrery:entity/context");
  context.properties.configurationSource.type = "orrery:entity/missing-type";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Unresolved ontology type reference")));
  context.properties.configurationSource.type = "orrery:relation/uses-environment-profile";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("relationship term cannot be used")));
});

test("controlled value set references must resolve and use string values", async () => {
  const ontology = structuredClone(await loadOntology());
  const launch = ontology.terms.find(term => term.id === "orrery:entity/launch-attempt");
  launch.properties.outcome.valueSet = "missing-value-set";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Unresolved controlled value set")));
  launch.properties.outcome.valueSet = "launch-outcome";
  launch.properties.outcome.type = "number";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("must use the string data type")));
});

test("controlled value sets are explicitly referenced by property declarations", async () => {
  const ontology = await loadOntology();
  const launch = ontology.terms.find(term => term.id === "orrery:entity/launch-attempt");
  const desktop = ontology.terms.find(term => term.id === "orrery:role/desktop-component");
  assert.equal(launch.properties.outcome.valueSet, "launch-outcome");
  assert.equal(desktop.properties.presentationScope.valueSet, "presentation-scope");
});
