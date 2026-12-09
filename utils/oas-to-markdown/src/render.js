import { deref, refName, resolveRef } from "./load.js";

const METHODS = ["get", "put", "post", "delete", "options", "head", "patch", "trace"];

/* ---------------------------------------------------------------- helpers */

/** GitHub-style anchor slug for a heading text. */
export function slugify(text) {
  return String(text)
    .toLowerCase()
    .trim()
    .replace(/[^\w\s-]/g, "")
    .replace(/\s+/g, "-");
}

/** Filesystem-safe slug for split-mode filenames, e.g. "get-pets-petid". */
export function fileSlug(method, pathStr) {
  const cleaned = String(pathStr)
    .replace(/[{}]/g, "")
    .replace(/[^a-zA-Z0-9]+/g, "-")
    .replace(/^-+/, "")
    .replace(/-+$/, "")
    .toLowerCase();
  return `${method.toLowerCase()}${cleaned ? "-" + cleaned : "-root"}`;
}

/** Escape a value for use inside a Markdown table cell. */
export function tableCell(value) {
  if (value === undefined || value === null) return "";
  return String(value)
    .replace(/\r?\n+/g, " ")
    .replace(/\\/g, "\\\\")
    .replace(/\|/g, "\\|")
    .trim();
}

/** First sentence/line of a description, for compact tables. */
function firstLine(text) {
  if (!text) return "";
  return String(text).split(/\r?\n/)[0].trim();
}

/** RFC reason phrase and definition link for a response status code. */
const RFC_STATUS = {
  200: ["OK", "https://tools.ietf.org/html/rfc7231#section-6.3.1"],
  201: ["Created", "https://tools.ietf.org/html/rfc7231#section-6.3.2"],
  202: ["Accepted", "https://tools.ietf.org/html/rfc7231#section-6.3.3"],
  204: ["No Content", "https://tools.ietf.org/html/rfc7231#section-6.3.5"],
  301: ["Moved Permanently", "https://tools.ietf.org/html/rfc7231#section-6.4.2"],
  302: ["Found", "https://tools.ietf.org/html/rfc7231#section-6.4.3"],
  303: ["See Other", "https://tools.ietf.org/html/rfc7231#section-6.4.4"],
  304: ["Not Modified", "https://tools.ietf.org/html/rfc7232#section-4.2"],
  307: ["Temporary Redirect", "https://tools.ietf.org/html/rfc7231#section-6.4.7"],
  400: ["Bad Request", "https://tools.ietf.org/html/rfc7231#section-6.5.1"],
  401: ["Unauthorized", "https://tools.ietf.org/html/rfc7235#section-3.1"],
  403: ["Forbidden", "https://tools.ietf.org/html/rfc7231#section-6.5.3"],
  404: ["Not Found", "https://tools.ietf.org/html/rfc7231#section-6.5.4"],
  405: ["Method Not Allowed", "https://tools.ietf.org/html/rfc7231#section-6.5.5"],
  406: ["Not Acceptable", "https://tools.ietf.org/html/rfc7231#section-6.5.6"],
  409: ["Conflict", "https://tools.ietf.org/html/rfc7231#section-6.5.8"],
  410: ["Gone", "https://tools.ietf.org/html/rfc7231#section-6.5.9"],
  415: ["Unsupported Media Type", "https://tools.ietf.org/html/rfc7231#section-6.5.13"],
  422: ["Unprocessable Entity", "https://tools.ietf.org/html/rfc2518#section-10.3"],
  429: ["Too Many Requests", "https://tools.ietf.org/html/rfc6585#section-4"],
  500: ["Internal Server Error", "https://tools.ietf.org/html/rfc7231#section-6.6.1"],
  501: ["Not Implemented", "https://tools.ietf.org/html/rfc7231#section-6.6.2"],
  502: ["Bad Gateway", "https://tools.ietf.org/html/rfc7231#section-6.6.3"],
  503: ["Service Unavailable", "https://tools.ietf.org/html/rfc7231#section-6.6.4"]
};

/** Status cell for a response table: the code plus its RFC reason phrase and link. */
function statusCell(code) {
  const entry = RFC_STATUS[code];
  return entry ? `[${code} ${entry[0]}](${entry[1]})` : code;
}

function heading(level, text) {
  return `${"#".repeat(level)} ${text}`;
}

/* --------------------------------------------------------- endpoint model */

/**
 * Flatten the paths object into an ordered list of endpoint descriptors:
 * { method, path, operation, tags, slug, anchor }
 */
export function collectEndpoints(doc) {
  const endpoints = [];
  const paths = doc.paths ?? {};
  for (const [pathStr, rawItem] of Object.entries(paths)) {
    const pathItem = deref(doc, rawItem) ?? {};
    const shared = {
      parameters: pathItem.parameters ?? [],
      summary: pathItem.summary,
      description: pathItem.description,
    };
    for (const method of METHODS) {
      if (!pathItem[method]) continue;
      const operation = pathItem[method];
      endpoints.push({
        method: method.toUpperCase(),
        path: pathStr,
        operation,
        pathLevel: shared,
        tags: operation.tags?.length ? operation.tags : ["default"],
        slug: fileSlug(method, pathStr),
        anchor: slugify(`${method.toUpperCase()} ${pathStr}`),
      });
    }
  }
  return endpoints;
}

/** Merge path-level and operation-level parameters (operation wins on name+in). */
export function mergeParameters(doc, endpoint) {
  const seen = new Map();
  const out = [];
  const opParams = (endpoint.operation.parameters ?? []).map((p) => deref(doc, p));
  const pathParams = (endpoint.pathLevel?.parameters ?? []).map((p) => deref(doc, p));
  for (const p of [...opParams, ...pathParams]) {
    if (!p || typeof p !== "object") continue;
    const key = `${p.name}:${p.in}`;
    if (seen.has(key)) continue;
    seen.set(key, true);
    out.push(p);
  }
  return out;
}

/* ----------------------------------------------------------- schema types */

/**
 * Human-readable type label for a schema, with links to named schemas.
 * Handles $ref, arrays, enums, formats, nullable, oneOf/anyOf/allOf and
 * OpenAPI 3.1 type arrays.
 */
export function schemaTypeLabel(doc, schema, { link = true, depth = 0 } = {}) {
  if (!schema || typeof schema !== "object") return "any";
  if (depth > 4) return "…";

  if (typeof schema.$ref === "string") {
    const name = refName(schema.$ref);
    return link ? `[${name}](#${slugify(name)})` : name;
  }

  const combos = [
    ["oneOf", "one of"],
    ["anyOf", "any of"],
    ["allOf", "all of"],
  ];
  for (const [key, label] of combos) {
    if (Array.isArray(schema[key]) && schema[key].length) {
      const parts = schema[key]
        .slice(0, 4)
        .map((s) => schemaTypeLabel(doc, s, { link, depth: depth + 1 }));
      const more = schema[key].length > 4 ? " …" : "";
      return `${label}: ${parts.join(" | ")}${more}`;
    }
  }

  let type = schema.type;
  if (Array.isArray(type)) {
    // OpenAPI 3.1: type can be ["string", "null"]
    const nonNull = type.filter((t) => t !== "null");
    const nullable = type.includes("null");
    const base = nonNull.length ? nonNull.join("\\|") : "any";
    type = nullable ? `${base}, nullable` : base;
  } else if (schema.nullable) {
    type = `${type ?? "any"}, nullable`;
  }

  if (type === "array" || (typeof type === "string" && type.startsWith("array"))) {
    const items = schema.items
      ? schemaTypeLabel(doc, schema.items, { link, depth: depth + 1 })
      : "any";
    return `array of ${items}`;
  }

  let label = type ?? (schema.properties ? "object" : "any");
  if (schema.format) label += `(${schema.format})`;
  if (Array.isArray(schema.enum) && schema.enum.length) {
    const values = schema.enum.slice(0, 6).map((v) => `\`${JSON.stringify(v)}\``);
    const more = schema.enum.length > 6 ? ", …" : "";
    label += ` — enum: ${values.join(", ")}${more}`;
  }
  return label;
}

/** Merge allOf branches into a single {properties, required} view. */
function flattenSchema(doc, schema, depth = 0) {
  if (!schema || typeof schema !== "object" || depth > 6) return {};
  schema = deref(doc, schema);
  if (!schema || typeof schema !== "object") return {};
  if (Array.isArray(schema.allOf)) {
    const merged = { ...schema, properties: { ...(schema.properties ?? {}) }, required: [...(schema.required ?? [])] };
    for (const part of schema.allOf) {
      const flat = flattenSchema(doc, part, depth + 1);
      Object.assign(merged.properties, flat.properties ?? {});
      merged.required.push(...(flat.required ?? []));
      if (!merged.type && flat.type) merged.type = flat.type;
      if (!merged.description && flat.description) merged.description = flat.description;
    }
    return merged;
  }
  return schema;
}

/**
 * Render an object schema's properties as a Markdown table.
 * Returns "" when the schema has no properties to tabulate.
 */
export function schemaPropertiesTable(doc, schema) {
  const flat = flattenSchema(doc, schema);
  const props = flat.properties;
  if (!props || Object.keys(props).length === 0) return "";
  const required = new Set(flat.required ?? []);
  const lines = [
    "| Property | Type | Required | Description |",
    "|---|---|---|---|",
  ];
  for (const [name, propSchema] of Object.entries(props)) {
    const resolved = typeof propSchema?.$ref === "string" ? propSchema : deref(doc, propSchema);
    lines.push(
      `| \`${name}\` | ${tableCell(schemaTypeLabel(doc, propSchema))} | ${required.has(name) ? "yes" : "no"} | ${tableCell(firstLine(resolved?.description))} |`
    );
  }
  return lines.join("\n");
}

/* ------------------------------------------------------ example synthesis */

/**
 * Build a plausible example value from a schema. Used when the spec does
 * not carry explicit example/examples. Ref cycles are cut with `seen`.
 */
export function exampleFromSchema(doc, schema, depth = 0, seen = new Set()) {
  if (!schema || typeof schema !== "object" || depth > 6) return null;

  if (typeof schema.$ref === "string") {
    if (seen.has(schema.$ref)) return {};
    const target = resolveRef(doc, schema.$ref);
    if (!target) return null;
    const nextSeen = new Set(seen);
    nextSeen.add(schema.$ref);
    return exampleFromSchema(doc, target, depth + 1, nextSeen);
  }

  if (schema.example !== undefined) return schema.example;
  if (schema.examples && Array.isArray(schema.examples) && schema.examples.length) {
    return schema.examples[0]; // 3.1 keyword
  }
  if (schema.default !== undefined) return schema.default;
  if (schema.const !== undefined) return schema.const;
  if (Array.isArray(schema.enum) && schema.enum.length) return schema.enum[0];

  if (Array.isArray(schema.allOf)) {
    const merged = {};
    for (const part of schema.allOf) {
      const value = exampleFromSchema(doc, part, depth + 1, seen);
      if (value && typeof value === "object" && !Array.isArray(value)) Object.assign(merged, value);
    }
    return merged;
  }
  const alt = schema.oneOf ?? schema.anyOf;
  if (Array.isArray(alt) && alt.length) {
    return exampleFromSchema(doc, alt[0], depth + 1, seen);
  }

  let type = schema.type;
  if (Array.isArray(type)) type = type.find((t) => t !== "null") ?? "null";
  if (!type && schema.properties) type = "object";
  if (!type && schema.items) type = "array";

  switch (type) {
    case "object": {
      const out = {};
      for (const [name, propSchema] of Object.entries(schema.properties ?? {})) {
        out[name] = exampleFromSchema(doc, propSchema, depth + 1, seen);
      }
      if (Object.keys(out).length === 0 && schema.additionalProperties && typeof schema.additionalProperties === "object") {
        out.key = exampleFromSchema(doc, schema.additionalProperties, depth + 1, seen);
      }
      return out;
    }
    case "array":
      return [exampleFromSchema(doc, schema.items ?? {}, depth + 1, seen)];
    case "string":
      switch (schema.format) {
        case "date-time": return "2026-01-01T12:00:00Z";
        case "date": return "2026-01-01";
        case "email": return "user@example.com";
        case "uuid": return "123e4567-e89b-12d3-a456-426614174000";
        case "uri":
        case "url": return "https://example.com";
        case "binary": return "<binary data>";
        default: return "string";
      }
    case "integer":
      return schema.minimum ?? 0;
    case "number":
      return schema.minimum ?? 0;
    case "boolean":
      return true;
    case "null":
      return null;
    default:
      return null;
  }
}

/** Pick the best media type entry for docs: prefer JSON, else the first. */
function pickContent(content) {
  if (!content || typeof content !== "object") return null;
  const keys = Object.keys(content);
  if (keys.length === 0) return null;
  const jsonKey =
    keys.find((k) => k === "application/json") ??
    keys.find((k) => k.includes("json")) ??
    keys[0];
  return { mediaType: jsonKey, ...content[jsonKey] };
}

/** Explicit example from a media-type object, else synthesized from schema. */
function exampleForContent(doc, mediaObj) {
  if (!mediaObj) return undefined;
  if (mediaObj.example !== undefined) return mediaObj.example;
  if (mediaObj.examples && typeof mediaObj.examples === "object") {
    const first = Object.values(mediaObj.examples)[0];
    const resolved = deref(doc, first);
    if (resolved?.value !== undefined) return resolved.value;
  }
  if (mediaObj.schema) return exampleFromSchema(doc, deref(doc, mediaObj.schema));
  return undefined;
}

function fencedJson(value) {
  return "```json\n" + JSON.stringify(value, null, 2) + "\n```";
}

/* ------------------------------------------------------------- rendering */

function renderServers(doc) {
  const servers = doc.servers ?? [];
  if (!servers.length) return "";
  const lines = [heading(2, "Servers"), "", "| URL | Description |", "|---|---|"];
  for (const s of servers) {
    lines.push(`| \`${tableCell(s.url)}\` | ${tableCell(firstLine(s.description))} |`);
  }
  return lines.join("\n");
}

function describeSecurityScheme(scheme) {
  switch (scheme.type) {
    case "http":
      return scheme.scheme === "bearer"
        ? `HTTP bearer token${scheme.bearerFormat ? ` (${scheme.bearerFormat})` : ""}`
        : `HTTP ${scheme.scheme ?? ""} authentication`.trim();
    case "apiKey":
      return `API key in ${scheme.in} \`${scheme.name}\``;
    case "oauth2": {
      const flows = Object.keys(scheme.flows ?? {});
      return `OAuth 2.0 (${flows.join(", ") || "flows unspecified"})`;
    }
    case "openIdConnect":
      return `OpenID Connect (${scheme.openIdConnectUrl ?? ""})`.trim();
    case "mutualTLS":
      return "Mutual TLS";
    default:
      return scheme.type ?? "unknown";
  }
}

function renderAuthentication(doc) {
  const schemes = doc.components?.securitySchemes;
  if (!schemes || Object.keys(schemes).length === 0) return "";
  const lines = [heading(2, "Authentication"), ""];
  for (const [name, rawScheme] of Object.entries(schemes)) {
    const scheme = deref(doc, rawScheme);
    lines.push(`- **${name}** — ${describeSecurityScheme(scheme)}${scheme.description ? `. ${firstLine(scheme.description)}` : ""}`);
    if (scheme.type === "oauth2" && scheme.flows) {
      for (const [flowName, flow] of Object.entries(scheme.flows)) {
        const scopes = Object.entries(flow.scopes ?? {});
        if (scopes.length) {
          lines.push(`  - ${flowName} scopes: ${scopes.map(([s]) => `\`${s}\``).join(", ")}`);
        }
      }
    }
  }
  const globalSec = doc.security;
  if (Array.isArray(globalSec) && globalSec.length) {
    const names = globalSec.flatMap((req) => Object.keys(req));
    if (names.length) {
      lines.push("", `Default security applied to all endpoints: ${[...new Set(names)].map((n) => `**${n}**`).join(", ")}.`);
    }
  }
  return lines.join("\n");
}

function renderEndpointToc(endpoints, { linkPrefix = "" } = {}) {
  if (!endpoints.length) return "";
  const lines = [heading(2, "Endpoints"), "", "| Method | Path | Summary |", "|---|---|---|"];
  for (const ep of endpoints) {
    const summary = firstLine(ep.operation.summary ?? ep.operation.description);
    const target = linkPrefix ? `${linkPrefix}${ep.slug}.md` : `#${ep.anchor}`;
    lines.push(`| ${ep.method} | [\`${tableCell(ep.path)}\`](${target}) | ${tableCell(summary)} |`);
  }
  return lines.join("\n");
}

/**
 * Render one endpoint as Markdown. `level` is the heading level of the
 * endpoint title (3 in single-file mode, 1 in split mode).
 */
export function renderEndpoint(doc, endpoint, { level = 3 } = {}) {
  const { method, path: pathStr, operation } = endpoint;
  const parts = [heading(level, `${method} ${pathStr}`)];

  if (operation.deprecated) parts.push("> **Deprecated** — avoid using this endpoint.");
  if (operation.summary) parts.push(`**${firstLine(operation.summary)}**`);
  if (operation.description) parts.push(String(operation.description).trim());
  if (operation.operationId) parts.push(`Operation ID: \`${operation.operationId}\``);

  const security = operation.security ?? doc.security;
  if (Array.isArray(security) && security.length) {
    const names = [...new Set(security.flatMap((req) => Object.keys(req)))];
    if (names.length) parts.push(`Security: ${names.map((n) => `**${n}**`).join(", ")}`);
  } else if (Array.isArray(security) && security.length === 0) {
    parts.push("Security: none (public endpoint)");
  }

  const params = mergeParameters(doc, endpoint);
  if (params.length) {
    const lines = [
      heading(level + 1, "Parameters"),
      "",
      "| Name | In | Type | Required | Description |",
      "|---|---|---|---|---|",
    ];
    for (const p of params) {
      const schema = p.schema ?? pickContent(p.content)?.schema;
      lines.push(
        `| \`${p.name}\` | ${p.in} | ${tableCell(schemaTypeLabel(doc, schema))} | ${p.required ? "yes" : "no"} | ${tableCell(firstLine(p.description))} |`
      );
    }
    parts.push(lines.join("\n"));
  }

  const requestBody = deref(doc, operation.requestBody);
  if (requestBody?.content) {
    const media = pickContent(requestBody.content);
    const lines = [heading(level + 1, "Request Body")];
    const meta = [];
    if (media?.mediaType) meta.push(`Content type: \`${media.mediaType}\``);
    meta.push(requestBody.required ? "Required: yes" : "Required: no");
    lines.push("", meta.join(" · "));
    if (requestBody.description) lines.push("", firstLine(requestBody.description));
    const schema = media?.schema ? deref(doc, media.schema) : null;
    if (media?.schema && typeof media.schema.$ref === "string") {
      lines.push("", `Schema: ${schemaTypeLabel(doc, media.schema)}`);
    }
    const table = schema ? schemaPropertiesTable(doc, schema) : "";
    if (table) lines.push("", table);
    const example = exampleForContent(doc, media);
    if (example !== undefined && media?.mediaType?.includes("json")) {
      lines.push("", "Example request:", "", fencedJson(example));
    }
    parts.push(lines.join("\n"));
  }

  const responses = operation.responses ?? {};
  const responseCodes = Object.keys(responses);
  if (responseCodes.length) {
    const lines = [
      heading(level + 1, "Responses"),
      "",
      "| Status | Description | Content |",
      "|---|---|---|",
    ];
    for (const code of responseCodes) {
      const response = deref(doc, responses[code]);
      const media = pickContent(response?.content);
      const typeLabel = media?.schema ? schemaTypeLabel(doc, media.schema) : media?.mediaType ? `\`${media.mediaType}\`` : "—";
      lines.push(`| ${statusCell(code)} | ${tableCell(firstLine(response?.description))} | ${tableCell(typeLabel)} |`);
    }
    parts.push(lines.join("\n"));

    // Example for the first 2xx JSON response
    const okCode = responseCodes.find((c) => c.startsWith("2")) ?? responseCodes[0];
    const okResponse = deref(doc, responses[okCode]);
    const media = pickContent(okResponse?.content);
    if (media?.mediaType?.includes("json")) {
      const example = exampleForContent(doc, media);
      if (example !== undefined) {
        parts.push([`Example response (${okCode}):`, "", fencedJson(example)].join("\n"));
      }
    }
  }

  return parts.join("\n\n");
}

function renderSchemas(doc, { level = 2 } = {}) {
  const schemas = doc.components?.schemas;
  if (!schemas || Object.keys(schemas).length === 0) return "";
  const parts = [heading(level, "Schemas")];
  for (const [name, schema] of Object.entries(schemas)) {
    const section = [heading(level + 1, name)];
    if (schema?.description) section.push(firstLine(schema.description));
    const table = schemaPropertiesTable(doc, schema);
    if (table) {
      section.push(table);
    } else {
      section.push(`Type: ${schemaTypeLabel(doc, schema, { link: false })}`);
    }
    parts.push(section.join("\n\n"));
  }
  return parts.join("\n\n");
}

function renderHeader(doc) {
  const info = doc.info ?? {};
  const parts = [heading(1, info.title ?? "API Documentation")];
  const meta = [];
  if (info.version) meta.push(`API version: \`${info.version}\``);
  meta.push(`OpenAPI: \`${doc.openapi}\``);
  parts.push(meta.join(" · "));
  if (info.description) parts.push(String(info.description).trim());
  const extras = [];
  if (info.termsOfService) extras.push(`[Terms of service](${info.termsOfService})`);
  if (info.contact?.email) extras.push(`Contact: [${info.contact.email}](mailto:${info.contact.email})`);
  if (info.license?.name) {
    extras.push(info.license.url ? `License: [${info.license.name}](${info.license.url})` : `License: ${info.license.name}`);
  }
  if (extras.length) parts.push(extras.join(" · "));
  return parts.join("\n\n");
}

/** Group endpoints by their first tag, preserving doc tag order when given. */
function groupByTag(doc, endpoints) {
  const declaredOrder = (doc.tags ?? []).map((t) => t.name);
  const groups = new Map();
  for (const ep of endpoints) {
    const tag = ep.tags[0];
    if (!groups.has(tag)) groups.set(tag, []);
    groups.get(tag).push(ep);
  }
  const ordered = [...groups.keys()].sort((a, b) => {
    const ia = declaredOrder.indexOf(a);
    const ib = declaredOrder.indexOf(b);
    if (ia === -1 && ib === -1) return 0;
    if (ia === -1) return 1;
    if (ib === -1) return -1;
    return ia - ib;
  });
  return ordered.map((tag) => ({
    tag,
    description: (doc.tags ?? []).find((t) => t.name === tag)?.description,
    endpoints: groups.get(tag),
  }));
}

/**
 * Render the whole document as a single Markdown string.
 */
export function renderDocument(doc, { generatedBy = true } = {}) {
  const endpoints = collectEndpoints(doc);
  const sections = [renderHeader(doc), renderServers(doc), renderAuthentication(doc), renderEndpointToc(endpoints)];

  const useTagSections = new Set(endpoints.map((e) => e.tags[0])).size > 1;
  for (const group of groupByTag(doc, endpoints)) {
    const chunk = [];
    if (useTagSections) {
      chunk.push(heading(2, group.tag));
      if (group.description) chunk.push(firstLine(group.description));
    }
    for (const ep of group.endpoints) {
      chunk.push(renderEndpoint(doc, ep, { level: 3 }));
    }
    sections.push(chunk.join("\n\n"));
  }

  sections.push(renderSchemas(doc));
  if (generatedBy) {
    sections.push("---\n\n_Generated by [oas-to-markdown](https://www.npmjs.com/package/oas-to-markdown)._");
  }
  return sections.filter(Boolean).join("\n\n") + "\n";
}

/**
 * Render split-mode output: an index page plus one page per endpoint.
 * Returns { "index.md": string, "<slug>.md": string, ... }.
 */
export function renderSplit(doc) {
  const endpoints = collectEndpoints(doc);
  const files = {};
  const indexSections = [
    renderHeader(doc),
    renderServers(doc),
    renderAuthentication(doc),
    renderEndpointToc(endpoints, { linkPrefix: "./" }),
    renderSchemas(doc),
  ];
  files["index.md"] = indexSections.filter(Boolean).join("\n\n") + "\n";
  for (const ep of endpoints) {
    const body = [
      renderEndpoint(doc, ep, { level: 1 }),
      `---\n\n[Back to index](./index.md)`,
    ].join("\n\n");
    files[`${ep.slug}.md`] = body + "\n";
  }
  return files;
}
