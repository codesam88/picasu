import fs from "node:fs";
import path from "node:path";

/**
 * Error class for expected, user-facing failures.
 * `hint` is an optional actionable suggestion printed after the message.
 */
export class CliError extends Error {
  constructor(message, hint) {
    super(message);
    this.name = "CliError";
    this.hint = hint;
  }
}

const SPEC_EXTENSIONS = new Set([".json"]);

/**
 * Load and validate an OpenAPI 3.x document from a JSON file.
 * Returns the parsed document object.
 */
export function loadSpec(filePath) {
  if (!filePath) {
    throw new CliError("No input file given.", "Usage: oas2md generate <openapi.json> [-o docs.md]");
  }

  const resolved = path.resolve(filePath);
  if (!fs.existsSync(resolved)) {
    throw new CliError(`Input file not found: ${filePath}`, "Check the path. JSON OpenAPI files are supported.");
  }
  const stat = fs.statSync(resolved);
  if (stat.isDirectory()) {
    throw new CliError(`Input is a directory, not a file: ${filePath}`, "Point oas2md at a single OpenAPI .json file.");
  }

  const ext = path.extname(resolved).toLowerCase();
  if (ext && !SPEC_EXTENSIONS.has(ext)) {
    throw new CliError(
      `Unsupported file extension "${ext}".`,
      "Expected .json."
    );
  }

  const raw = fs.readFileSync(resolved, "utf8");
  if (raw.trim() === "") {
    throw new CliError(`Input file is empty: ${filePath}`);
  }

  const doc = parseSpecText(raw);
  validateSpec(doc, filePath);
  return doc;
}

/**
 * Parse raw spec text as JSON. The upstream tool also accepted YAML; this
 * vendored copy is JSON-only, so it carries no `yaml` dependency.
 */
export function parseSpecText(raw) {
  try {
    return JSON.parse(raw);
  } catch (err) {
    throw new CliError(`Invalid JSON: ${err.message}`, "Validate the file with a JSON linter.");
  }
}

/**
 * Structural validation with actionable error messages.
 */
export function validateSpec(doc, source = "input") {
  if (doc === null || typeof doc !== "object" || Array.isArray(doc)) {
    throw new CliError(`${source} does not contain an object at the top level.`, "Expected an OpenAPI 3.x document.");
  }
  if (doc.swagger) {
    throw new CliError(
      `${source} is a Swagger ${doc.swagger} (OpenAPI 2.0) document, which is not supported.`,
      "Convert it to OpenAPI 3.x first, e.g. with `npx swagger2openapi old.json -o new.json`."
    );
  }
  if (!doc.openapi) {
    throw new CliError(
      `${source} has no "openapi" version field.`,
      "Is this really an OpenAPI document? Expected e.g. `openapi: 3.1.0` at the top level."
    );
  }
  if (typeof doc.openapi !== "string" || !doc.openapi.startsWith("3.")) {
    throw new CliError(
      `Unsupported OpenAPI version "${doc.openapi}". Only 3.0.x and 3.1.x are supported.`
    );
  }
  if (!doc.info || typeof doc.info !== "object" || !doc.info.title) {
    throw new CliError(
      `${source} is missing required "info.title".`,
      "Add an info block: `info: { title: My API, version: 1.0.0 }`."
    );
  }
  if (!doc.paths || typeof doc.paths !== "object" || Object.keys(doc.paths).length === 0) {
    if (doc.webhooks && Object.keys(doc.webhooks).length > 0) {
      return doc; // 3.1 allows webhook-only documents
    }
    throw new CliError(
      `${source} has no paths (and no webhooks) — nothing to document.`,
      "Add at least one path under `paths:`."
    );
  }
  return doc;
}

/**
 * Resolve a local JSON reference like "#/components/schemas/Pet".
 * External refs are not fetched; returns undefined for them.
 */
export function resolveRef(doc, ref) {
  if (typeof ref !== "string" || !ref.startsWith("#/")) return undefined;
  const parts = ref
    .slice(2)
    .split("/")
    .map((p) => p.replace(/~1/g, "/").replace(/~0/g, "~"));
  let node = doc;
  for (const part of parts) {
    if (node === null || typeof node !== "object") return undefined;
    node = node[part];
  }
  return node;
}

/**
 * If `node` is a {$ref} object, return the resolved target (merged with
 * sibling keys such as 3.1's summary/description overrides). Otherwise
 * return the node unchanged.
 */
export function deref(doc, node) {
  if (node && typeof node === "object" && typeof node.$ref === "string") {
    const target = resolveRef(doc, node.$ref);
    if (target === undefined) return { ...node, __unresolvedRef: node.$ref };
    const { $ref, ...siblings } = node;
    return { ...target, ...siblings };
  }
  return node;
}

/** Return the last path segment of a $ref, e.g. "Pet" for "#/components/schemas/Pet". */
export function refName(ref) {
  if (typeof ref !== "string") return "";
  return ref.split("/").pop();
}
