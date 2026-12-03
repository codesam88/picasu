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
- F3 ceiling: **OPEN**. Candidate dispositions (needs `flush_tree.rs`
  N5 source check before choosing): (a) model fix — recompute the
  album delta from the _file's_ size when the old payload is stale or
  absent (mirrors backend recompute-from-scratch on N5 re-index), or
  (b) widen the album branch's size range (rejected: masks the stale
  read instead of fixing it).
- F1: **OPEN**. Reachability probe of the pre-shape owed; answer
  decides quotient-widening vs row-ownership conjunct.
