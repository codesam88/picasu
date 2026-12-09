# oas-to-markdown

> **Vendored copy.** This directory is a vendored copy of
> [kiribako/oas-to-markdown](https://github.com/kiribako/oas-to-markdown)
> v0.1.0 (MIT), used by `just docs-openapi`. It is a plain copy — no git
> history and no GitHub fork. Deviation from upstream: **JSON input only**
> (the YAML branch and its `yaml` dependency are removed), and response status
> codes are linked to their RFC definitions in the renderer. See `LICENSE` for
> the upstream terms.

> Turn OpenAPI 3.0/3.1 specs into clean Markdown docs — and `llms.txt` for AI
> agents. A maintained alternative to widdershins.

`oas2md` is a zero-config CLI that converts an OpenAPI definition (JSON) into
readable Markdown: overview, authentication, per-endpoint sections with
parameter tables, request/response examples, and schema definitions. It can
also emit [`llms.txt` / `llms-full.txt`](https://llmstxt.org/) so LLMs and AI
agents can consume your API docs directly.

- **OpenAPI 3.0 and 3.1** (including type arrays, webhook-only docs, `allOf`
  merging)
- **Single file or split output** (one file per endpoint, plus an index)
- **`llms.txt` generation** — make your API discoverable by AI tools
- **Example synthesis** — request/response examples generated from schemas
  when the spec has none
- **Friendly errors** — actionable messages for broken JSON/YAML, Swagger 2.0
  input, missing fields
- **Tiny footprint** — no dependencies, pure ESM, Node 18.17+

## Install

```bash
npm install -g oas-to-markdown
# or run without installing:
npx oas-to-markdown generate openapi.yaml -o docs.md
```

## Usage

```bash
# Single Markdown file
oas2md generate openapi.yaml -o docs/api.md

# Also generate llms.txt + llms-full.txt next to the docs
oas2md generate openapi.json -o docs/api.md --llms

# One file per endpoint (plus index.md) into a directory
oas2md generate openapi.yaml --split --out-dir docs/api --llms
```

```
Usage:
  oas2md generate <openapi.(json|yaml)> [options]

Options:
  -o, --output <file>   Output Markdown file (default: docs.md)
      --llms            Also generate llms.txt and llms-full.txt
      --split           One file per endpoint (plus index.md) into --out-dir
      --out-dir <dir>   Output directory for --split (default: docs/)
```

## Output sample

Generated from the public [Swagger
Petstore](https://petstore3.swagger.io/api/v3/openapi.json) spec:

````markdown
### PUT /pet

**Update an existing pet.**

Operation ID: `updatePet`

Security: **petstore_auth**

#### Request Body

Content type: `application/json` · Required: yes

| Property | Type | Required | Description |
|---|---|---|---|
| `id` | integer(int64) | no |  |
| `name` | string | yes |  |
| `status` | string — enum: `"available"`, `"pending"`, `"sold"` | no | pet status in the store |

Example request:

```json
{ "id": 10, "name": "doggie", "status": "available" }
```

#### Responses

| Status | Description | Content |
|---|---|---|
| 200 | Successful operation | [Pet](#pet) |
| 400 | Invalid ID supplied | — |
````

And the matching `llms.txt`:

```markdown
# Swagger Petstore - OpenAPI 3.0

> This is a sample Pet Store Server based on the OpenAPI 3.0 specification.

- API version: 1.0.27
- OpenAPI version: 3.0.4
- Authentication: petstore_auth, api_key

## Endpoints

- [PUT /pet](docs.md#put-pet): Update an existing pet.
- [POST /pet](docs.md#post-pet): Add a new pet to the store.
...
```

## Why not widdershins?

[widdershins](https://github.com/Mermade/widdershins) was the de-facto
standard for OpenAPI-to-Markdown, but it has been **unmaintained since June
2024** — no releases, no merged fixes, and a growing pile of open issues,
while still sitting at ~1.6k stars. [Redoc](https://github.com/Redocly/redoc)
is excellent but produces an HTML app, not Markdown you can commit, diff, and
feed to static site generators or LLMs.

|                              | oas-to-markdown | widdershins       | redoc     |
| ---------------------------- | --------------- | ----------------- | --------- |
| Maintained                   | ✅              | ❌ (stalled 2024) | ✅        |
| Markdown output              | ✅              | ✅                | ❌ (HTML) |
| OpenAPI 3.1                  | ✅              | partial           | ✅        |
| `llms.txt` / `llms-full.txt` | ✅              | ❌                | ❌        |
| Split per-endpoint output    | ✅              | ❌                | ❌        |
| Dependencies                 | 1               | 20+               | many      |

### Migrating from widdershins

```bash
# before
widdershins openapi.yaml -o api.md --omitHeader

# after
oas2md generate openapi.yaml -o api.md
```

Notes for migrators:

- No Handlebars/doT templates to configure — sensible output out of the box.
  (Custom themes are coming in [Pro](#pro-coming-soon).)
- Swagger 2.0 input is not supported; convert first with
  `npx swagger2openapi old.json -o new.json` (oas2md tells you this if you
  try).
- Code samples in multiple languages (`--language_tabs`) are not replicated;
  JSON request/response examples are generated instead.

## Programmatic API

```js
import { loadSpec, renderDocument, renderLlmsTxt } from "oas-to-markdown";

const doc = loadSpec("openapi.yaml");
const markdown = renderDocument(doc);
const llms = renderLlmsTxt(doc, { docPath: "docs.md" });
```

## Pro (coming soon)

The CLI above is complete and free forever (MIT). A **Pro pack ($9,
one-time)** is in the works for teams that want docs to drop straight into
their site:

- **Theme & template pack** — customize section order, headings, badges, and
  branding
- **Docusaurus & VitePress presets** — front-matter, sidebars, and category
  files generated for you
- **GitHub Action template** — regenerate docs (and llms.txt) on every push to
  your spec
- **GitHub Wiki / multi-version output presets**

Interested? [Open an
issue](https://github.com/kiribako/oas-to-markdown/issues) with the label
`pro` to tell us which preset you need first — it shapes what ships.

## License

MIT

---

_Built and maintained with [Claude Code](https://claude.com/claude-code)
(AI-assisted development)._
