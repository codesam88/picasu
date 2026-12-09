import fs from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";
import { createRequire } from "node:module";
import { CliError, loadSpec } from "./load.js";
import { renderDocument, renderSplit, collectEndpoints } from "./render.js";
import { renderLlmsTxt, renderLlmsFullTxt } from "./llms.js";

const require = createRequire(import.meta.url);
const pkg = require("../package.json");

const HELP = `oas2md — OpenAPI 3.0/3.1 to Markdown & llms.txt generator

Usage:
  oas2md generate <openapi.json> [options]

Options:
  -o, --output <file>   Output Markdown file (default: docs.md)
      --llms            Also generate llms.txt and llms-full.txt
      --split           One file per endpoint (plus index.md) into --out-dir
      --out-dir <dir>   Output directory for --split (default: docs/)
  -h, --help            Show this help
  -v, --version         Show version

Examples:
  oas2md generate openapi.json -o docs/api.md
  oas2md generate openapi.json --llms
  oas2md generate openapi.json --split --out-dir docs/api --llms
`;

function fail(message, hint, code = 1) {
  process.stderr.write(`error: ${message}\n`);
  if (hint) process.stderr.write(`hint: ${hint}\n`);
  return code;
}

function writeFileEnsuringDir(filePath, content) {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, content, "utf8");
}

/**
 * CLI entry point. Returns the process exit code.
 */
export function main(argv) {
  let parsed;
  try {
    parsed = parseArgs({
      args: argv,
      allowPositionals: true,
      options: {
        output: { type: "string", short: "o" },
        llms: { type: "boolean", default: false },
        split: { type: "boolean", default: false },
        "out-dir": { type: "string" },
        help: { type: "boolean", short: "h", default: false },
        version: { type: "boolean", short: "v", default: false },
      },
    });
  } catch (err) {
    return fail(err.message, "Run `oas2md --help` for usage.", 2);
  }

  const { values, positionals } = parsed;

  if (values.version) {
    process.stdout.write(`${pkg.version}\n`);
    return 0;
  }
  if (values.help || positionals.length === 0) {
    process.stdout.write(HELP);
    return values.help ? 0 : 2;
  }

  const [command, input] = positionals;
  if (command !== "generate") {
    return fail(`Unknown command "${command}".`, 'The only command is "generate". Run `oas2md --help` for usage.', 2);
  }
  if (!input) {
    return fail("Missing input file.", "Usage: oas2md generate <openapi.json> [-o docs.md]", 2);
  }

  try {
    const doc = loadSpec(input);
    const written = [];
    const endpointCount = collectEndpoints(doc).length;

    if (values.split) {
      const outDir = path.resolve(values["out-dir"] ?? "docs");
      const files = renderSplit(doc);
      for (const [name, content] of Object.entries(files)) {
        writeFileEnsuringDir(path.join(outDir, name), content);
      }
      written.push(`${path.join(outDir, "index.md")} (+${Object.keys(files).length - 1} endpoint files)`);
      if (values.llms) {
        const llmsPath = path.join(outDir, "llms.txt");
        writeFileEnsuringDir(llmsPath, renderLlmsTxt(doc, { split: true, splitPrefix: "./" }));
        const fullPath = path.join(outDir, "llms-full.txt");
        writeFileEnsuringDir(fullPath, renderLlmsFullTxt(doc));
        written.push(llmsPath, fullPath);
      }
    } else {
      const outPath = path.resolve(values.output ?? "docs.md");
      writeFileEnsuringDir(outPath, renderDocument(doc));
      written.push(outPath);
      if (values.llms) {
        const dir = path.dirname(outPath);
        const docName = path.basename(outPath);
        const llmsPath = path.join(dir, "llms.txt");
        writeFileEnsuringDir(llmsPath, renderLlmsTxt(doc, { docPath: docName }));
        const fullPath = path.join(dir, "llms-full.txt");
        writeFileEnsuringDir(fullPath, renderLlmsFullTxt(doc));
        written.push(llmsPath, fullPath);
      }
    }

    process.stdout.write(`Documented ${endpointCount} endpoint${endpointCount === 1 ? "" : "s"} from ${input}\n`);
    for (const f of written) process.stdout.write(`  wrote ${f}\n`);
    return 0;
  } catch (err) {
    if (err instanceof CliError) {
      return fail(err.message, err.hint, 1);
    }
    return fail(`Unexpected error: ${err.message}`, "If the input is a valid OpenAPI 3.x file, please report this at the issue tracker.", 1);
  }
}
