> **RETRACTED (2026-12-09).** The constraint-loss / spurious-SAT claim in
> this file is withdrawn: a systematic re-investigation found no Apalache
> soundness bug. Every reproduced verdict is a fold-value or model gap
> (the fold-built album domain carries a single `itemSize`), and
> `FoldSetOverFoldSet` exercises a documented arbitrary-order fold. See
> `UPDATE-retraction-2026-12-09.md`; kept for provenance only.

# Spurious `state invariant N violated` verdicts with satisfying counterexamples (constraint-loss pattern)

**UPDATE 2026-12-05:** superseded twice — first by the mislabeling finding
(RESOLVED-filter-mislabeling.md), now by the minimal fold-skolem
reproducer (UPDATE-fold-skolem-reproducer.md): a spurious violation of
the map-domain conjunct itself on a one-step state whose every row is
inside the declared universe, with skolem constants visible in the
printed formula. That is the current record.

**RESOLVED 2026-12-04 — classification corrected.** Not spurious SAT /
constraint loss: this is a **filtered-check mislabeling** on states
that break multiple verification conditions. Every instance
decomposes as: a real violation of a *different* conjunct (mp-domain /
IdBudget), reported under the filtered label. See
`RESOLVED-filter-mislabeling.md` in this directory for the
discriminator trace, the suspected defect sites
(`FilteredTransitionExecutor.mayChangeAssertion` `prevExcluded ||`
clause; `SeqModelChecker.checkInvariants` index bookkeeping), and the
corrected classification. The original report below is retained as
the observation record.

---

A consecution check (`--max-steps 2`, single `invariantFilter`
`1->state(N)`) reports `State 1: state invariant N violated` while the
reported counterexample trace SATISFIES the checked conjunct on both
states. Reproducible on stock Apalache 0.62.4 (`7954daf`) and the
`fix/share-ground-set-constructions` branch (`baf5e414c`), on both SMT
encodings (`oopsla19` default and `arrays` experimental). Holds on
neighboring VCs in the same runs are genuine UNSAT completions, so the
failure mode is one-sided: false SAT with satisfying models.

Filed as codesam88/apalache#2 from the proof campaign
(`quint/inductive-proof-round2`); foreign upstreams stay read-only.

Reproducer bundle (this directory, pushed on `quint/upstream-repro`):
three preserved `.itf.json` traces (`state{0,19,20}-violation1.itf.json`),
three decoded verdict tables (`*-decoded-table.txt`, second-implementation
`decode-itf.py` also in this directory), the exact rung configs
(`cfg-state{0,19,20}-t200-299.json`). Narrow scratch model is
byte-identical to the campaign model at `88747197^`.

## Minimal-shape reproduction (from the live lens, 2026-12-02)

The narrow universe variant of a 15-variable pipeline model at the
reduced instance (PATHS p1..p3, HASHES 0..1, SMALL 0..2). Each run:

- `--init initCompletion --step stepCompletion`, `--max-steps 2`,
  `--invariant Round2 --inductive-invariant Round2`, 40 GB heap,
  stock 0.62.4 server, `oopsla19` encoding, freshly started.
- One rung differs only in the invariant filter: `1->state(0)`,
  `1->state(19)`, `1->state(20)`, over the same transition batch
  t200–299.

| rung | filter | verdict | decoded witness |
| --- | --- | --- | --- |
| state(0) | `1->state(0)` | VIOLATES in ~18 min | post violates vc=0 (`metadataPayload`) ONLY — album row `itemSize = -1`, outside the declared record universe; all other 24 VCs hold in both states |
| state(19) | `1->state(19)` | VIOLATES in ~29 min | post violates {0,3,4,5,19} — an allocator step created record id 5 outside IDS (0..4) under a pre-state satisfying all 25 conjuncts; DupeCompleteRowAll holds in both states |
| state(20) | `1->state(20)` | VIOLATES in ~22 min | post violates {0,3,4,5,19} with the same allocator shape; **the checked conjunct (vc 20, DupeCompleteRowAll) holds in both states** |

Artifacts in this directory: the three decoded verdict tables
(`*-decoded-table.txt`, independent script `decode-itf.py` — iterates
the state's actual map keys, no out-of-domain skipping), the three
preserved `.itf.json` traces (copied rung-named at verdict time, never
from shared dirs), the exact rung configs, and the server-log
`violated` lines. Scratch model (`inductive-proof-narrow.qnt` +
sibling) and decoder live in the proof campaign's
`utils/quint/inductive/tools/` (branch `quint/inductive-proof-round2`);
the narrow file is byte-identical to the model at `88747197^`
(pre-widening) except the sibling's relative import.

## Why this is not the mapping, the lane, or the encoding

- **Not the mapping.** Three independent proofs that `state(k)` selects
  the k-th VCGen fragment: the stock CLI's `04_OutInlinePass.tla`
  shows the inlined `q_inv` in exact source order (VCGen `splitInv`
  preserves it); 8/8 live fixture probes with two-conjunct invariants
  in both declaration orders hold/violate exactly the declared
  conjunct per index; and the state(0)/state(19) rows above violate
  with witnesses breaking exactly their mapped conjuncts — while the
  state(20) witness satisfies its mapped conjunct.
- **Not lane-specific.** Stock and fix builds agree on every rung
  (both complete identically where the model is feasible; resource
  deaths are byte-identical too).
- **Not encoding-specific.** The state(20) id-5 rung violates with the
  same satisfying post under `oopsla19` (~22 min) and `arrays`
  (~23 min).
- **Not a timeout artifact.** Genuine `violated` lines, completed
  runs, no `=> TIMEOUT` strings; neighbor holds on the same setup are
  genuine UNSAT completions (a 52-transition hold sweep completed on
  fresh iron).

## Suspected area

Constraint loss between the Keramelizer/rewriter and the checked
assertion, or a stale pre-state encoding interacting with the filter —
the witness is real (it genuinely breaks sibling conjuncts), only the
attribution is phantom. No fix is proposed here; this is a
reproducer-backed record for whoever owns the sharing/memoization
work (the state-20 class is the powerset-prestate shape that
`fix/share-ground-set-constructions` targets).
