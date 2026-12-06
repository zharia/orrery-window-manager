import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const ontologyPath = new URL("../ontology.json", import.meta.url);

const TERM_KINDS = new Set([
  "entity",
  "relationship",
  "presentation-role",
  "protocol-object",
  "infrastructure",
]);

const RELATIONSHIP_DOMAIN_KINDS = new Set([
  "entity",
  "protocol-object",
  "presentation-role",
  "infrastructure",
]);

const CARDINALITY = /^(?:[0-9]+|[0-9]+\.\.[0-9]+|[0-9]+\.\.n|n)$/;

function issue(errors, path, message) {
  errors.push({ path, message });
}

export function validateOntology(ontology) {
  const errors = [];

  if (!ontology || typeof ontology !== "object" || Array.isArray(ontology)) {
    return [{ path: "$", message: "Ontology must be an object." }];
  }

  if (ontology.ontology !== "orrery") issue(errors, "$.ontology", "Expected ontology identifier 'orrery'.");
  if (typeof ontology.ontologyVersion !== "string" || !/^\d+\.\d+\.\d+$/.test(ontology.ontologyVersion)) {
    issue(errors, "$.ontologyVersion", "Expected semantic version (MAJOR.MINOR.PATCH).");
  }
  if (!Array.isArray(ontology.terms)) {
    issue(errors, "$.terms", "Expected an array of terms.");
    return errors;
  }

  const ids = new Set();
  for (const [index, term] of ontology.terms.entries()) {
    const path = `$.terms[${index}]`;
    if (!term || typeof term !== "object" || Array.isArray(term)) {
      issue(errors, path, "Term must be an object.");
      continue;
    }

    for (const field of ["id", "label", "kind", "status", "definition", "owner"]) {
      if (typeof term[field] !== "string" || term[field].trim() === "") {
        issue(errors, `${path}.${field}`, "Required non-empty string.");
      }
    }

    if (typeof term.id === "string") {
      if (!/^orrery:(entity|relation|role|protocol|infrastructure)\/[a-z0-9][a-z0-9-]*$/.test(term.id)) {
        issue(errors, `${path}.id`, "Term ID must use a recognised ORRERY namespace and stable kebab-case local name.");
      }
      if (ids.has(term.id)) issue(errors, `${path}.id`, `Duplicate term ID '${term.id}'.`);
      ids.add(term.id);
    }

    if (!TERM_KINDS.has(term.kind)) issue(errors, `${path}.kind`, "Unrecognised term kind.");
    if (!["accepted", "proposed", "deprecated", "superseded"].includes(term.status)) {
      issue(errors, `${path}.status`, "Unrecognised lifecycle status.");
    }

    if (term.kind === "relationship") {
      if (typeof term.definition !== "string" || !term.definition.trim()) {
        issue(errors, `${path}.definition`, "Relationship requires a definition.");
      }
      const domainKind = term.domainKind ?? "entity";
      const rangeKind = term.rangeKind ?? "entity";
      if (term.domain && typeof term.domain !== "string") issue(errors, `${path}.domain`, "Domain must be a term ID.");
      if (term.range && typeof term.range !== "string") issue(errors, `${path}.range`, "Range must be a term ID.");
      if (!RELATIONSHIP_DOMAIN_KINDS.has(domainKind)) issue(errors, `${path}.domainKind`, "Invalid relationship domain kind.");
      if (!RELATIONSHIP_DOMAIN_KINDS.has(rangeKind)) issue(errors, `${path}.rangeKind`, "Invalid relationship range kind.");
      if (typeof term.cardinality !== "string" || !term.cardinality.trim()) {
        issue(errors, `${path}.cardinality`, "Relationship requires an explicit cardinality.");
      }
      if (typeof term.direction !== "string" || !term.direction.trim()) {
        issue(errors, `${path}.direction`, "Relationship requires direction semantics.");
      }
      if (typeof term.semantics !== "string" || !term.semantics.trim()) {
        issue(errors, `${path}.semantics`, "Relationship requires semantics.");
      }
    }

    if (term.properties !== undefined) {
      if (!term.properties || typeof term.properties !== "object" || Array.isArray(term.properties)) {
        issue(errors, `${path}.properties`, "Properties must be an object.");
      } else {
        for (const [name, property] of Object.entries(term.properties)) {
          if (!property || typeof property !== "object" || typeof property.type !== "string" ||
              typeof property.cardinality !== "string" || !CARDINALITY.test(property.cardinality)) {
            issue(errors, `${path}.properties.${name}`, "Property requires a type and valid cardinality.");
          }
        }
      }
    }

    for (const field of ["invariants", "examples", "nonExamples"]) {
      if (term[field] !== undefined && (!Array.isArray(term[field]) || term[field].some(value => typeof value !== "string"))) {
        issue(errors, `${path}.${field}`, "Expected an array of strings.");
      }
    }
  }

  for (const [index, term] of ontology.terms.entries()) {
    if (term?.kind !== "relationship") continue;
    for (const field of ["domain", "range"]) {
      const reference = term[field];
      if (typeof reference === "string" && !ids.has(reference)) {
        issue(errors, `$.terms[${index}].${field}`, `Unresolved term reference '${reference}'.`);
      }
    }
  }

  if (!ontology.controlledValues || typeof ontology.controlledValues !== "object" || Array.isArray(ontology.controlledValues)) {
    issue(errors, "$.controlledValues", "Expected controlledValues object.");
  } else {
    for (const [name, values] of Object.entries(ontology.controlledValues)) {
      if (!Array.isArray(values) || values.length === 0 || values.some(value => typeof value !== "string" || !value.trim())) {
        issue(errors, `$.controlledValues.${name}`, "Controlled value set must be a non-empty array of non-empty strings.");
      } else if (new Set(values).size !== values.length) {
        issue(errors, `$.controlledValues.${name}`, "Controlled values must be unique.");
      }
    }
  }

  if (!Array.isArray(ontology.globalInvariants) || ontology.globalInvariants.length === 0 ||
      ontology.globalInvariants.some(value => typeof value !== "string" || !value.trim())) {
    issue(errors, "$.globalInvariants", "Expected a non-empty array of global invariant statements.");
  }

  return errors;
}

export async function loadOntology() {
  const source = await readFile(fileURLToPath(ontologyPath), "utf8");
  const ontology = JSON.parse(source);
  const errors = validateOntology(ontology);
  if (errors.length) {
    throw new Error(`Invalid ORRERY ontology:\n${errors.map(error => `- ${error.path}: ${error.message}`).join("\n")}`);
  }
  return ontology;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const ontology = await loadOntology();
  process.stdout.write(`Validated ORRERY ontology v${ontology.ontologyVersion}: ${ontology.terms.length} terms.\n`);
}
