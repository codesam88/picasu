# Post-clamp witness findings (F2 floor closed; F3 ceiling gap) — committed record

The lane logs live under `$HOME/.cache/apalache-lane` (durable) and
`/tmp/opencode` (ephemeral). This file is the committed home of the
findings content. Companion bundle (traces, decoded tables, configs,
decoder) lives on `codesam88/apalache@quint/upstream-repro`,
`vc3-fix-validation/` @ `4e23f1a6`.

## Pre-clamp witnesses (E1a / E1b, 2026-12-02, pre-`5e2d44bf` model)

| rung               | verdict          | decoded post                                                              | finding class                                         |
| ------------------ | ---------------- | ------------------------------------------------------------------------- | ----------------------------------------------------- |
| state(0) t200-299  | VIOLATES ~18 min | album row `itemSize = -1` (singleton mp-domain violation)                 | F2 floor: model decremented below 0; real code clamps |
| state(19) t200-299 | VIOLATES ~29 min | id-5 allocator shape (violates domains 0/3/4/5 + IdBudget 19; Dupe holds) | F1: allocator escape at IdBudget boundary             |

## Post-clamp witnesses (2026-12-03, model @ `5e2d44bf`)

| rung               | verdict          | decoded post                                                                                            | finding class                                                                                                                                                                                                        |
| ------------------ | ---------------- | ------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| state(0) t200-299  | VIOLATES ~60 min | album row `itemCount 3, itemSize 7` — non-negative (clamp held); `itemSize 7` > `ITEMSIZE_VALUES` max 6 | **F3 ceiling**: `UploadIndexed(p1)` re-indexes an unrowed path (ab[1] absent pre-step) whose stale payload row survives (`fileSize 0`) while `files.len = 2`: album delta `it.len − staleFileSize = +2`, `5 + 2 = 7` |
| state(19) t200-299 | VIOLATES ~33 min | same id-5 allocator shape; album `itemSize` clamped at 0 in post (clamp working)                        | F1 (unchanged); confirms clamp does not break F1's shape                                                                                                                                                             |

## Dispositions

- F2 floor: **CLOSED** by clamp (`5e2d44bf`; differential 2000/2000,
  audit 42/42).
- F3 ceiling: **RECLASSIFIED 2026-12-04 — not an independent universe
  gap.** Envelope arithmetic: IdBudget caps present records at 4
  (album + 3 media); each member's `fileSize ≤ SMALL.max = 2`; so the
  reachable album itemSize ≤ 3×2 = 6 = exactly the current universe
  cap. The itemSize-7 witness post has FIVE present records — it is
  F1's allocator escape reaching through the budget boundary and
  dragging the album aggregate past the universe with it. Widening
  the universe would mask F1; it is cancelled. Remaining in F3: the
  delta-source fix (backend-faithful: add `it.len` outright on the
  new-member path, subtract the old record's fileSize only when the
  record existed — applied 2026-12-04, gates in flight). Verification
  of F3 reduces to F1's probe: if the pre-shape is unreachable, F3 has
  no reachable instances.
- F1: **OPEN**. Reachability probe of the pre-shape owed; answer
  decides quotient-widening vs row-ownership conjunct. This is now
  the only blocker for the Round-2 ladder.
