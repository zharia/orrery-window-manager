import test from "node:test";
import assert from "node:assert/strict";
import { loadOntology, validateOntology } from "../src/index.mjs";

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

test("unresolved relationship references are rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.kind === "relationship");
  relation.domain = "orrery:entity/does-not-exist";
  assert.ok(validateOntology(ontology).some(error => error.message.includes("Unresolved term reference")));
});

test("missing relationship cardinality is rejected", async () => {
  const ontology = structuredClone(await loadOntology());
  const relation = ontology.terms.find(term => term.kind === "relationship");
  delete relation.cardinality;
  assert.ok(validateOntology(ontology).some(error => error.path.endsWith(".cardinality")));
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

test("JSON Schema document is valid JSON and accepts semantic versions", async () => {
  const { readFile } = await import("node:fs/promises");
  const { fileURLToPath } = await import("node:url");
  const schemaPath = new URL("../ontology.schema.json", import.meta.url);
  const schema = JSON.parse(await readFile(fileURLToPath(schemaPath), "utf8"));
  assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema");
  const versionPattern = new RegExp(schema.properties.ontologyVersion.pattern);
  assert.equal(versionPattern.test("1.0.0"), true);
  assert.equal(versionPattern.test("1.x.0"), false);
});
