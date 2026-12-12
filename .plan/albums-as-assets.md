---
status: backlog
type: feature
priority: medium
area: testing
---

## Decision needed

Should directory albums be first-class assets in the pipeline model?

Today they are not. SCOPE-7 keeps paths flat; a directory rename is a fixed
set of path pairs (`SUBTREE_PAIRS`), and the dir-album lane
(`get_or_create_dir_album`, `handle_sweep_dir_albums`) is outside the modeled
scope (`pipeline/README.md`). Album state appears only as membership rows,
aggregate payloads and cover refresh.

Consequence: a file-to-directory change at one path cannot be expressed, so
the inductive checker cannot see the overwrite class that
`.plan/dir-album-ghost-overwrite.md` fixes in the backend. The dir-album
creation fix and its reproducer
(`dir_album_create_over_ghost_retracts_displaced_row`) exist precisely because
the model has no transition for that state.

## Options

- **A. Keep albums non-assets.** Record the boundary and its cost in the model
  documentation; accept that dir-album lifecycle defects are found by tests,
  not by the proof.
- **B. Add album entities and actions** (create/delete/type change at a path),
  re-run Round4 at PATHS=3/4. Touches SCOPE-7, the transition index and
  counts, and the convergence conjuncts.
- **C. Model only the type-change transition** that produces an overwrite at
  an existing path, leaving the rest of the dir-album lifecycle out.

## Evidence

- SCOPE-7 (flat directory paths) and the dir-album exclusion in
  `utils/quint/pipeline/README.md`.
- `.plan/dir-album-ghost-overwrite.md`, recommendation D.
- Backend reproducer named above; the checker cannot reach its precondition.
