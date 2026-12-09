> **RETRACTION (2026-12-09).** The defect described in this file is
> **withdrawn**: a systematic re-investigation found no Apalache
> soundness bug. Membership over fold-built sets is sound (exhaustive
> ladder + controls); the reproduced "spurious" verdicts are fold-value
> or model gaps, and `FoldSetOverFoldSet` exercises a non-commutative
> fold whose arbitrary order is documented
> (`docs/src/apalache/principles/folds.md:43-57,72-73`). Keep this file
> for provenance only. See `UPDATE-retraction-2026-12-09.md`.

# UPDATE 2026-12-07: the defect's cost — spurious verdicts masked real bugs (with reproducers)

The fold-skolem defect (UPDATE-fold-skolem-reproducer.md,
UPDATE-formula-evidence.md) is not just noise. Its spurious
`state invariant N violated` verdicts **pre-empt the solver's search**:
Apalache stops at the false positive, so a real defect later in the same
search is never reported. The campaign hit this twice. Both cases are
reproducible from this directory.

## Mechanism

An inductive-invariant run explores transitions and stops at the first
reported violation. Under the fold encoding (`ApaFoldSet` value domains)
the checker reports a violation on a state that satisfies the conjunct.
That false positive terminates the run, so a genuine violation elsewhere
in the same batch is never reached. Under the map-built encoding
(`ApaFoldSet`-free) the false positive disappears and the genuine
violation surfaces.

## Gap 1 (demonstrated): album aggregate universe under-bound

The album `itemSize` value universe was `0..2*PATHS` (`{0..6}`), but the
album can hold up to `PATHS+1` members (media ids `1..PATHS+1`;
duplicate-path uploads are backend-faithful — upload always creates a new
asset), each `fileSize <= 2`, so `itemSize` reaches `2*(PATHS+1) = 8`.

- Fold encoding (`spec/fold-narrow-inductive-proof.qnt`), rung state(0)
  batch t200-299 — reports `State 1: state invariant 0 violated`
  (SPURIOUS; the decoded state satisfies every conjunct).
  Artifact: `state0-round2b.itf.json`. The narrow-universe variant is the
  one that fits the 40 GB envelope; the identity-varied pre-B5 entry OOMs
  there.
- Map encoding (`spec/map-prewiden-inductive-proof.qnt`), same rung —
  reports a GENUINE counterexample: album `itemSize = 8`, outside the
  `0..6` universe. Artifact: `genuine-isz8-counterexample.itf.json`.

Same model, same batch, same checker: the only difference is fold- vs
map-built value domains. The fold encoding's false positive hides the
real gap.

## Gap 2: a negated goal conjunct

`Round4`'s `GoalPresenceAbsent` was coded with a stray `not`
(`row != 0 -> not present`) — the opposite of its comment ("a path row =>
the file is present"). So Round4 admitted ghost-row states (file absent,
path rowed, record present) and did not imply `CompletionInvariant`.

- Reproducer: compile the entry with the goal-implication invariant
  `--invariant GoalImplication` where
  `GoalImplication = Round4 implies CompletionInvariant`, then
  `--init initI --step Skip --length 0`.
- Counterexample: path p1 rowed (row 4, record present) with the file
  absent. Artifact: `round4-goal-counterexample.itf.json`.
- Fix: drop the `not`; the check then reports NoError.

This one is a model bug, not a checker artifact; it is included because
the closing note claimed the defect hid "two real gaps", and it is the
second of those. Whether the fold defect independently masked it was not
separately demonstrated.

## Reproduction

Specs: `spec/fold-narrow-inductive-proof.qnt` (fold-built value domains, narrow universe) and
`spec/map-prewiden-inductive-proof.qnt` (map-built, pre-widening
universe), both importing `spec/inductive-core.qnt`. Quint 0.33.1,
stock Apalache 0.62.4, `oopsla19`, 40 GB.

```sh
# Gap 1, fold encoding -> spurious verdict
quint verify spec/fold-narrow-inductive-proof.qnt --main inductive_proof \
  --init initCompletion --step stepCompletion \
  --invariant Round2b --inductive-invariant Round2b --max-steps 2 \
  --backend apalache --apalache-config cfg-t200-299.json \
  --server-endpoint localhost:<port>

# Gap 1, map encoding -> genuine counterexample
quint verify spec/map-prewiden-inductive-proof.qnt --main inductive_proof \
  --init initCompletion --step stepCompletion \
  --invariant Round2b --inductive-invariant Round2b --max-steps 2 \
  --backend apalache --apalache-config cfg-t200-299.json \
  --server-endpoint localhost:<port>
```

`cfg-t200-299.json` is the rung config (40 GB heap; the fold run is
heavy — the identity-varied variant OOMs at 40 GB): `search.invariantFilter
"1->state(0)"`, `search.transitionFilter "(0->.*|1->0|...|1->299)"`.

## Artifacts

- `state0-round2b.itf.json` — spurious counterexample (fold encoding,
  earlier instance).
- `fold-narrow-spurious-repro.itf.json` — fresh reproduction on the
  shipped spec: `State 1: state invariant 0 violated` in ~8 min at 40 GB,
  and the decoded state satisfies all 52 conjuncts (spurious).
- `genuine-isz8-counterexample.itf.json` — genuine counterexample (map
  encoding, ~11 min): album itemCount 4 / itemSize 8, outside the
  pre-widening 0..6 universe.
- `round4-goal-counterexample.itf.json` — ghost-row state breaking
  `Round4 => CompletionInvariant`.
- `cfg-t200-299.json` — the rung config.
- `spec/` — the two specs and the shared core.

Campaign record: codesam88/picasu@quint/inductive-proof-round2,
`utils/quint/inductive/tools/findings.md` (B5, Round-3 ladder,
Round-4 goal-conjunct entries).

## Relation to issue #2

Issue #2's body (codesam88/apalache#2) currently carries only the
Dec-2026 spurious-violation reproducer and is marked "do not file yet".
This file is the candidate addition for the "cost" half: when the issue is
filed, reference this directory (or copy `UPDATE-masked-gaps.md` into the
body) so the report states not just that the checker is unsound, but that
the unsoundness masked real defects — with the two reproducers above.
