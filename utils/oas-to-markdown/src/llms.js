import { collectEndpoints, renderDocument } from "./render.js";

function firstLine(text) {
  if (!text) return "";
  return String(text).split(/\r?\n/)[0].trim();
}

/**
 * Render llms.txt following https://llmstxt.org/ conventions:
 * H1 title, blockquote summary, then link lists to the generated docs.
 *
 * `docPath` is the relative path (from llms.txt) to the generated Markdown
 * docs. In split mode pass `splitDir` links instead via opts.linkFor.
 */
export function renderLlmsTxt(doc, { docPath = "docs.md", split = false, splitPrefix = "./" } = {}) {
  const info = doc.info ?? {};
  const endpoints = collectEndpoints(doc);

  const lines = [`# ${info.title ?? "API Documentation"}`, ""];
  const summary = firstLine(info.description) || `API documentation for ${info.title ?? "this service"}.`;
  lines.push(`> ${summary}`, "");

  const facts = [];
  if (info.version) facts.push(`API version: ${info.version}`);
  facts.push(`OpenAPI version: ${doc.openapi}`);
  const server = (doc.servers ?? [])[0]?.url;
  if (server) facts.push(`Base URL: ${server}`);
  const schemes = Object.keys(doc.components?.securitySchemes ?? {});
  if (schemes.length) facts.push(`Authentication: ${schemes.join(", ")}`);
  lines.push(...facts.map((f) => `- ${f}`), "");

  lines.push("## Endpoints", "");
  for (const ep of endpoints) {
    const target = split ? `${splitPrefix}${ep.slug}.md` : `${docPath}#${ep.anchor}`;
    const summaryText = firstLine(ep.operation.summary ?? ep.operation.description);
    lines.push(`- [${ep.method} ${ep.path}](${target})${summaryText ? `: ${summaryText}` : ""}`);
  }
  lines.push("");

  const schemas = Object.keys(doc.components?.schemas ?? {});
  if (schemas.length) {
    lines.push("## Optional", "");
    const schemaTarget = split ? `${splitPrefix}index.md#schemas` : `${docPath}#schemas`;
    lines.push(`- [Schema definitions](${schemaTarget}): ${schemas.slice(0, 15).join(", ")}${schemas.length > 15 ? ", …" : ""}`);
    lines.push(`- [Full API reference](llms-full.txt): complete documentation in a single file`);
    lines.push("");
  }

  return lines.join("\n");
}

/**
 * llms-full.txt: the complete documentation in one plain-Markdown file,
 * intended to be dropped into an LLM context window whole.
 */
export function renderLlmsFullTxt(doc) {
  return renderDocument(doc, { generatedBy: false });
}
