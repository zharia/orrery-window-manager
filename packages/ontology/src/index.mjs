import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const ontologyPath = new URL("../ontology.json", import.meta.url);
const TERM_KINDS = new Set(["entity", "relationship", "presentation-role", "protocol-object", "infrastructure"]);
const RELATIONSHIP_ENDPOINT_KINDS = new Set(["entity", "protocol-object", "presentation-role", "infrastructure"]);
const PROPERTY_CARDINALITY = /^(?:[0-9]+|[0-9]+\.\.[0-9]+|[0-9]+\.\.n|n)$/;
const ID_KIND = { entity: "entity", relation: "relationship", role: "presentation-role", protocol: "protocol-object", infrastructure: "infrastructure" };

function issue(errors, path, message) {
  errors.push({ path, message });
}

function isRecord(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function validateMultiplicity(value, path, errors) {
  if (!isRecord(value)) {
    issue(errors, path, "Multiplicity must be an object with integer min and integer-or-null max.");
    return;
  }
  if (!Number.isSafeInteger(value.min) || value.min < 0) {
    issue(errors, path + ".min", "Minimum multiplicity must be a non-negative safe integer.");
  }
  if (value.max !== null && (!Number.isSafeInteger(value.max) || value.max < 0)) {
    issue(errors, path + ".max", "Maximum multiplicity must be a non-negative safe integer or null (unbounded).");
  }
  if (Number.isSafeInteger(value.min) && value.min >= 0 &&
      (value.max === null || (Number.isSafeInteger(value.max) && value.max >= value.min))) {
    return;
  }
  if (Number.isSafeInteger(value.min) && value.min >= 0 &&
      Number.isSafeInteger(value.max) && value.max < value.min) {
    issue(errors, path, "Maximum multiplicity cannot be less than minimum multiplicity.");
  }
}

export function validateOntology(ontology) {
  const errors = [];
  if (!isRecord(ontology)) return [{ path: "$", message: "Ontology must be an object." }];

  if (ontology.ontology !== "orrery") issue(errors, "$.ontology", "Expected ontology identifier 'orrery'.");
  if (typeof ontology.ontologyVersion !== "string" || !/^\d+\.\d+\.\d+$/.test(ontology.ontologyVersion)) {
    issue(errors, "$.ontologyVersion", "Expected semantic version (MAJOR.MINOR.PATCH).");
  }
  if (!Array.isArray(ontology.terms)) {
    issue(errors, "$.terms", "Expected an array of terms.");
    return errors;
  }

  const termsById = new Map();
  for (const [index, term] of ontology.terms.entries()) {
    const path = "$.terms[" + index + "]";
    if (!isRecord(term)) {
      issue(errors, path, "Term must be an object.");
      continue;
    }

    for (const field of ["id", "label", "kind", "status", "definition", "owner"]) {
      if (typeof term[field] !== "string" || term[field].trim() === "") {
        issue(errors, path + "." + field, "Required non-empty string.");
      }
    }

    if (typeof term.id === "string") {
      const match = /^orrery:(entity|relation|role|protocol|infrastructure)\/([a-z0-9][a-z0-9-]*)$/.exec(term.id);
      if (!match) {
        issue(errors, path + ".id", "Term ID must use a recognised ORRERY namespace and stable kebab-case local name.");
      } else if (ID_KIND[match[1]] !== term.kind) {
        issue(errors, path + ".id", "ID namespace '" + match[1] + "' does not match term kind '" + term.kind + "'.");
      }
      if (termsById.has(term.id)) issue(errors, path + ".id", "Duplicate term ID '" + term.id + "'.");
      else termsById.set(term.id, term);
    }

    if (!TERM_KINDS.has(term.kind)) issue(errors, path + ".kind", "Unrecognised term kind.");
    if (!["accepted", "proposed", "deprecated", "superseded"].includes(term.status)) {
      issue(errors, path + ".status", "Unrecognised lifecycle status.");
    }

    if (term.kind === "relationship") {
      const hasDomain = typeof term.domain === "string" && term.domain.trim() !== "";
      const hasRange = typeof term.range === "string" && term.range.trim() !== "";
      const hasDomainKind = typeof term.domainKind === "string" && term.domainKind.trim() !== "";
      const hasRangeKind = typeof term.rangeKind === "string" && term.rangeKind.trim() !== "";
      if (!hasDomain && !hasDomainKind) issue(errors, path + ".domain", "Relationship requires a domain term reference or domainKind.");
      if (!hasRange && !hasRangeKind) issue(errors, path + ".range", "Relationship requires a range term reference or rangeKind.");
      if (term.domain !== undefined && !hasDomain) issue(errors, path + ".domain", "Domain must be a non-empty term ID.");
      if (term.range !== undefined && !hasRange) issue(errors, path + ".range", "Range must be a non-empty term ID.");
      if (hasDomainKind && !RELATIONSHIP_ENDPOINT_KINDS.has(term.domainKind)) issue(errors, path + ".domainKind", "Invalid relationship domain kind.");
      if (hasRangeKind && !RELATIONSHIP_ENDPOINT_KINDS.has(term.rangeKind)) issue(errors, path + ".rangeKind", "Invalid relationship range kind.");

      if (!isRecord(term.cardinality)) {
        issue(errors, path + ".cardinality", "Relationship cardinality must declare domainToRange and rangeToDomain multiplicities.");
      } else {
        const keys = Object.keys(term.cardinality).sort();
        if (keys.join(",") !== "domainToRange,rangeToDomain") {
          issue(errors, path + ".cardinality", "Cardinality must contain exactly domainToRange and rangeToDomain.");
        }
        validateMultiplicity(term.cardinality.domainToRange, path + ".cardinality.domainToRange", errors);
        validateMultiplicity(term.cardinality.rangeToDomain, path + ".cardinality.rangeToDomain", errors);
        if (term.direction === "symmetric" &&
            isRecord(term.cardinality.domainToRange) && isRecord(term.cardinality.rangeToDomain) &&
            (term.cardinality.domainToRange.min !== term.cardinality.rangeToDomain.min ||
             term.cardinality.domainToRange.max !== term.cardinality.rangeToDomain.max)) {
          issue(errors, path + ".cardinality", "Symmetric relationships must declare identical multiplicities in both directions.");
        }
      }

      if (typeof term.direction !== "string" || !term.direction.trim()) issue(errors, path + ".direction", "Relationship requires direction semantics.");
      if (typeof term.semantics !== "string" || !term.semantics.trim()) issue(errors, path + ".semantics", "Relationship requires semantics.");
    }

    if (term.properties !== undefined) {
      if (!isRecord(term.properties)) {
        issue(errors, path + ".properties", "Properties must be an object.");
      } else {
        for (const [name, property] of Object.entries(term.properties)) {
          if (!isRecord(property) || typeof property.type !== "string" ||
              typeof property.cardinality !== "string" || !PROPERTY_CARDINALITY.test(property.cardinality)) {
            issue(errors, path + ".properties." + name, "Property requires a type and valid cardinality.");
          }
        }
      }
    }

    for (const field of ["invariants", "examples", "nonExamples"]) {
      if (term[field] !== undefined && (!Array.isArray(term[field]) || term[field].some(value => typeof value !== "string"))) {
        issue(errors, path + "." + field, "Expected an array of strings.");
      }
    }
  }

  for (const [index, term] of ontology.terms.entries()) {
    if (!isRecord(term)) continue;
    if (isRecord(term.properties)) {
      for (const [name, property] of Object.entries(term.properties)) {
        if (!isRecord(property)) continue;
        if (typeof property.type === "string" && property.type.startsWith("orrery:")) {
          const target = termsById.get(property.type);
          if (!target) {
            issue(errors, "$.terms[" + index + "].properties." + name + ".type", "Unresolved ontology type reference '" + property.type + "'.");
          } else if (target.kind === "relationship") {
            issue(errors, "$.terms[" + index + "].properties." + name + ".type", "A relationship term cannot be used as a property value type.");
          }
        }
        if (property.valueSet !== undefined) {
          if (typeof property.valueSet !== "string" || !property.valueSet.trim()) {
            issue(errors, "$.terms[" + index + "].properties." + name + ".valueSet", "Controlled value set reference must be a non-empty string.");
          } else if (!isRecord(ontology.controlledValues) || !Object.prototype.hasOwnProperty.call(ontology.controlledValues, property.valueSet)) {
            issue(errors, "$.terms[" + index + "].properties." + name + ".valueSet", "Unresolved controlled value set '" + property.valueSet + "'.");
          } else if (property.type !== "string") {
            issue(errors, "$.terms[" + index + "].properties." + name + ".type", "Properties backed by controlled value sets must use the string data type.");
          }
        }
      }
    }
    if (term.kind !== "relationship") continue;
    for (const [field, expectedKindField] of [["domain", "domainKind"], ["range", "rangeKind"]]) {
      const reference = term[field];
      if (typeof reference !== "string") continue;
      const target = termsById.get(reference);
      if (!target) {
        issue(errors, "$.terms[" + index + "]." + field, "Unresolved term reference '" + reference + "'.");
      } else if (term[expectedKindField] && target.kind !== term[expectedKindField]) {
        issue(errors, "$.terms[" + index + "]." + field, "Referenced term kind '" + target.kind + "' does not match " + expectedKindField + " '" + term[expectedKindField] + "'.");
      }
    }
  }

  if (!isRecord(ontology.controlledValues)) {
    issue(errors, "$.controlledValues", "Expected controlledValues object.");
  } else {
    for (const [name, values] of Object.entries(ontology.controlledValues)) {
      if (!Array.isArray(values) || values.length === 0 || values.some(value => typeof value !== "string" || !value.trim())) {
        issue(errors, "$.controlledValues." + name, "Controlled value set must be a non-empty array of non-empty strings.");
      } else if (new Set(values).size !== values.length) {
        issue(errors, "$.controlledValues." + name, "Controlled values must be unique.");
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
    throw new Error("Invalid ORRERY ontology:\n" + errors.map(error => "- " + error.path + ": " + error.message).join("\n"));
  }
  return ontology;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const ontology = await loadOntology();
  process.stdout.write("Validated ORRERY ontology v" + ontology.ontologyVersion + ": " + ontology.terms.length + " terms.\n");
}
