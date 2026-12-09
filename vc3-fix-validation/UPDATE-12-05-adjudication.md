# UPDATE 2026-12-09: adjudicating the 2026-12-05 rung (the last un-reproduced verdict)

The 2026-12-05T19:54 rung (`inductive-proof-vc0-t200-299`, model
`/tmp/opencode/narrow-check/ind/inductive-proof.qnt@blob:13fbcb28@head:e4de0d65@untracked`,
verdict `State 1: state invariant 0 violated`) was the seed of the
"fold-skolem / spurious SAT" claim. Every other case was re-derived and
explained; this one had no recoverable spec. This note records the
adjudication attempt.

## Question

Does that rung's state 1 satisfy VC-0? If yes, the reported violation was
spurious (a checker soundness bug). If no, it was genuine.

## What is recoverable

- `state0-round2b.itf.json` — the trace (state 1 album `itemCount=0`,
  `itemSize=3`, identity 0s, `converged=TRUE`, `hasShareList=TRUE`; media
  rows `ah/md/fs/sc` in `0..1/0..2/0..2/0..2`; one absent row).
- `state0-round2b-fold-skolem.tla` — Apalache's own `InvariantViolation`
  printout, i.e. the exact VC-0 text that decided the run.
- The spec itself (blob `13fbcb28`) is **not** recoverable: no file under
  `/tmp` or the lane hashes to it, and the ledger pins blobs that were never
  persisted.

## What the reconstruction shows

The VC-0's album fold is
`ApaFoldSet(L20, {}, 0..4)` with
`L20(accC, ic) = accC \union ApaFoldSet(L19, {}, ITEMSIZE_VALUES)` and
`L19(accS, isz) = ApaFoldSet(L18, accS, {TRUE,FALSE})`, where `L18`
ignores its accumulator. So `L19` ignores `accS`, and the album domain
carries **exactly one** `itemSize` (verified: a semantically equivalent
reconstruction gives `Cardinality(ALBUM) = 2` = one `itemSize` x two
`hasShareList` values).

That single `itemSize` is **arbitrary** — the documented contract for a
non-commutative `ApaFoldSet`
(`docs/src/apalache/principles/folds.md:43-57,72-73`):

| spec / operator shape | built value |
| --- | --- |
| reconstruction, 2-element result set | `itemSize = 1` |
| reconstruction, singleton result set | `itemSize = 0` |
| `FoldSetOverFoldSet.tla` (`ISZ = M(6)` per its comment) | `ISZ != M(6)` — `ISZeq` **violated** on 0.62.4 |

For calibration, `FoldSetOverFoldSet`'s other predicates behave as
expected on 0.62.4: `ISZc = M(6)` holds, `0 \in ITEMSIZE_VALUES` holds,
`7 \in ITEMSIZE_VALUES` violated (so `ITEMSIZE_VALUES = {0..6}`).

## Verdict

State 1's media and absent rows are in-domain, so VC-0 fails only if the
album row is outside the built album set — i.e. iff the arbitrary picked
`itemSize` is not 3. Apalache's own run reported a violation there, so
relative to the value it built, the verdict is **genuine**. The spec's
album domain was **ill-defined** (a non-commutative fold; the author
intended `{0..6}`), so the verdict is an artifact of that spec, not a
checker soundness bug. This matches `UPDATE-retraction-2026-12-09.md`.

## Limitation

The exact picked value for the 2026-12-05 expression is not reproduced: the
spec is gone, and Apalache's `ApaFoldSet` value is expression-dependent
(the table above). What is established is the mechanism — one arbitrary
`itemSize` — which is enough to attribute the verdict to the spec.

Reproduction: `/tmp/opencode/recon/{recon4,pick3}.tla` (stock 0.62.4,
`apalache-mc check --inv=...`), plus
`test/tla/FoldSetOverFoldSet.tla` for the calibration.
