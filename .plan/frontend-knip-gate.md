---
status: done
type: chore
priority: medium
area: frontend
---

## Problem

The frontend had no dead-code gate. `noUnusedLocals`/`noUnusedParameters` and
`@typescript-eslint/no-unused-vars` catch unused locals and imports, but not
unused files, exports, types, or dependencies. A knip pilot (2026-12-12) found
real dead code: refactor residue from `609c6161` (upload-folder shims and a
14-alias block), superseded wrappers (`quickEditTags`), a retired component
(`ServerFilePicker`), a never-used store (`similarStore`), the unused
`api/profile.ts` client, dead `settingsDb` deletes, and `axios-retry` plus
five unused devDependencies.

## Goal

Remove the confirmed dead code and add knip as a zero-tolerance gate so the
class cannot return.

## Resolution (2026-12-12)

Added `frontend/knip.ts` (Vue `compiler-sfc` override, test/config entries,
`ignoreExportsUsedInFile`, two config-only deps ignored) and a `knip` npm
script wired into `frontend-check`. Deleted the dead files, exports, types,
and dependencies above; `knip` now reports zero findings. `vitest`,
`playwright`, `vue-tsc`, `eslint`, and `prettier` are green.

Not covered by knip: `getIsolationIdByRoute` (always `'mainId'`) is a
constant-folding cleanup, not dead code; it stays in
`.plan/frontend-vue-consolidation.md`.
