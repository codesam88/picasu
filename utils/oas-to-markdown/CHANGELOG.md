# Changelog

## 2026-12-10 — replace the polynomial slug trim

`fileSlug` collapses runs of non-alphanumerics to a single `-`, so the
leading/trailing trim uses an anchored quantifier-free `^-|-$` instead of the
polynomial `-+$`.

## 2026-12-09 — vendor oas-to-markdown v0.1.0

Vendored as a plain copy (no git history, no GitHub fork)
from <https://github.com/kiribako/oas-to-markdown> at v0.1.0 (MIT) to replace
the abandoned `widdershins` for `just docs-openapi`. Upstream terms are in
`LICENSE`.

## 2026-12-09 — JSON-only input

Removed the upstream YAML branch and its `yaml` dependency; the input is
always `backend/openapi.json`.

## 2026-12-09 — link response status codes to RFCs

Response status codes are linked to their RFC definitions in the renderer.

## 2026-12-09 — fix CodeQL findings

Escape backslashes in Markdown table cells; replace the polynomial-slug
regular expression with two linear anchored trims.
