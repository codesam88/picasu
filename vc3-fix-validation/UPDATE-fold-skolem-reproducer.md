> **RETRACTION (2026-12-09).** The defect described in this file is
> **withdrawn**: a systematic re-investigation found no Apalache
> soundness bug. Membership over fold-built sets is sound (exhaustive
> ladder + controls); the reproduced "spurious" verdicts are fold-value
> or model gaps, and `FoldSetOverFoldSet` exercises a non-commutative
> fold whose arbitrary order is documented
> (`docs/src/apalache/principles/folds.md:43-57,72-73`). Keep this file
> for provenance only. See `UPDATE-retraction-2026-12-09.md`.

# UPDATE 2026-12-05: minimal reproducer — spurious violation on fold-built set membership (H-C confirmed)

The mislabeling hypothesis (H-A) is superseded. New evidence pins the
defect precisely: a **spurious violation of the map-domain conjunct
itself** on a state where every row is inside the declared universe,
verified field-wise. The suspected defect site is the
skolemization/expansion of membership tests over **fold-constructed
sets** — adjacent to the sharing work this branch targets.

## The reproducer (minimal spec, one-step state)

Model: the 15-variable pipeline model, **narrow universe** (the smaller
encoding: album identity fields fixed at 0, so the METARECORDS value
set is ~3.1k shapes, not the widened ~3.8k), core's `stepCompletion`,
`--max-steps 2`, one-state check past init (state(0) filter over batch
t200-299), stock 0.62.4 + oopsla19, fresh server.

- Checked conjunct: `metadataPayload.in(IDS.setOfMaps(METARECORDS))`
  where `METARECORDS = absent ∪ ALBUM ∪ MEDIA`, built by nested `fold`
  over the field ranges.
- Apalache verdict: `State 1: state invariant 0 violated`.
- The violating state (`state0-round2b.itf.json`, and Apalache's own
  printout `state0-round2b-fold-skolem.tla`): 5 rows, all inside
  `METARECORDS`:
  - id 0: album, itemCount 0, itemSize 3, identity fields 0,
    converged TRUE, hasShareList TRUE — inside the ALBUM branch
    (itemCount 0..4, itemSize 0..6, identity 0s, hasShareList any)
  - id 1: media, fileSize 1, sidecar 1 — inside MEDIA
  - id 2: absent sentinel — inside ABSENT
  - id 3: media, assetHash 1, modified 2 — inside MEDIA
  - id 4: media, assetHash 1, sidecar 0 — inside MEDIA
  - DOMAIN = {0,1,2,3,4} = `0..4` exactly.
- Every row verified field-wise against the universe definition.
  The negated conjunct is FALSE in this state; Apalache asserts it
  holds with this state as the witness.

## The smoking gun: skolem constants in the printed formula

Apalache's own `InvariantViolation` printout
(`state0-round2b-fold-skolem.tla`) shows the negated conjunct
containing **skolem constants `ic_222_3` and `isz_219_3`** — the
fold-built album set's element witness. The membership test against a
`fold`-constructed set is skolemized, and the skolemized witness does
not match the actual row (`itemCount 0, itemSize 3`). This suggests
the rewriter/Keramelizer expands the fold-built set's membership into
a form whose satisfiability does not correspond to actual membership
— consistent with the five heavy-model instances (all were
mp-domain/IdBudget breaks reported under the state(20) label; those
states also contained fold-set membership tests).

## Relationship to the sharing fix

The suspect area is the same subsystem `fix/share-ground-set-constructions`
touches: the Keramelizer's handling of fold-constructed sets and their
expansion across unrolling copies. A sharing bug could make one
unrolling copy's membership witness leak into another. The F5/F2/F3
model fixes are orthogonal (they fixed genuine model-backend
divergences, confirmed by differential); this solver defect is what
remains between the campaign and creditable per-conjunct greens.

## Artifacts in this directory

- `state0-round2b.itf.json` — the violating trace (decoded state
  hand-verified in-universe)
- `state0-round2b-fold-skolem.tla` — Apalache's own counterexample
  printout with the skolem constants visible in `InvariantViolation`
- earlier: `state20-postclamp-discriminator.itf.json` (the previous
  instance), `f1-probe.qnt`, three probe traces

Campaign record: codesam88/picasu@quint/inductive-proof-round2,
`.plan/quint-inductive-proof.md` §6 (puzzle-2 row).
