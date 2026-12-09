---
status: in-progress
type: feature
priority: medium
area: testing
---

# Inductive proof of the convergence claim (clean direction)

> **CORRECTION (2026-12-09): the "fold-skolem / spurious SAT" checker
> defect is withdrawn.** A systematic re-investigation (apalache fork
> `.plan/apafoldset-membership.md`) found no Apalache soundness bug:
> membership over fold-built sets is sound; the reproduced verdicts are
> fold-value/model gaps or documented non-commutative-fold behaviour
> (`docs/src/apalache/principles/folds.md:43-57`); the F1 "spurious SAT"
> was an invariant-semantics mis-read. The Round2b/Round3/Round4 greens
> on the current map-built entry stand. See
> `utils/quint/inductive/tools/findings.md` for the full correction.

Forked 2026-12-01 from `quint/inductive-proof` @ `050f0d29` (squashed
exploration record; that branch adds only its pointer commits on top
and is not touched further). This plan is the current working spec.
Detours and dead ends of the forked-out exploration are recorded
there, not here — see its dated entries if needed. Recent detours of
this direction that were closed are compressed below to their
resolutions; the details live in the parked record and RUNLOG.

## Status at a glance

| ladder round                                     | status                          | evidence / pointer                                                                                                                            |
| ------------------------------------------------ | ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| TypeOK (domains, item 1)                         | **SETTLED**                     | 13 conjuncts checker-green over all 372 transitions; vc0/vc9 source inspection (checker-infeasible ≤40 GB); vc3 narrow-green on fix lane — §5 |
| Round 1 (KeyCoherent, item 2)                    | **SETTLED**                     | VCs 16–19 hold; VC15 "violation" was an artifact — §5                                                                                         |
| Round 2 (reachability + album coherence, item 3) | **ROUND2B INDUCTIVE** | B5 rung: state(0) HOLDs on all four transition batches (t0-99/t100-199/t200-299/t300-365) after the album itemSize universe fix — §7 |
| Round 3+ (guard-support, intake, phase)          | **ROUND 4 INDUCTIVE + GOAL HOLDS** | Round3 (Round2b base) and Round4 (fixed GoalPresenceAbsent) HOLD on all four batches; `Round4 => CompletionInvariant` HOLDs; saturation witness passes — §7 |

| finding                                          | status                                                                                                                                                                                                                                                                                                                          | pointer                                                                                                                                                                                      |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F2 floor (album aggregates below 0)              | **RESOLVED** `5e2d44bf`                                                                                                                                                                                                                                                                                                         | clamp committed, gates passed — §6                                                                                                                                                           |
| F3 delta-source (stale-payload read on re-index) | **RESOLVED** `9f170381`                                                                                                                                                                                                                                                                                                         | backend-faithful delta; universe cap proven correct, widening cancelled — §6                                                                                                                 |
| F1 allocator escape (id outside IDS)             | **RECLASSIFIED → model-SCOPE artifact** (lockstep audit 2026-12-04): ghosts are backend-faithful (`retract_overwritten_mapping` bails on `record.path != path` like the model's `displacedBy`; flush inserts overwrite rows without reconciling old owners; sweep iterates ASSET_BY_PATH only, so rowless ghosts are invisible) | SCOPE-17 states the boundary (unbounded backend ids vs the finite IDS exhausts on ghost accumulation) and is wired into the catalog (2026-12-09: schema enum, `@scope` on the allocation actions, traceability, doc) |
| solver puzzle (filtered-violation labels)        | **RESOLVED as H-A** — mislabeling on multi-break states; the id-5 escape is real                                                                                                                                                                                                                                                | fork issue #2 + discriminator trace — §6                                                                                                                                                     |

| resource                                    | status                                                                                                       |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| state(3) t200-299 batch                     | infeasible-at-40g (both halves OOM) — slicing/narrowing required                                             |
| unbiased cell series (10 rungs, post-clamp) | DONE — 10/10 HOLD (16,17,18,21,22,23 @ t0-99; 1,2,12,13 @ t200-299); no clamp regression; inventory complete |
| lane                                        | stock 0.62.4 + oopsla19, pinned in runner                                                                    |

## 1. Claim and non-claims

With the assumptions below, there exists a state predicate `I` such that:

1. `initCompletion => I` (initiation),
2. `I /\ stepCompletion => I'` (consecution, Apalache
   `--inductive-invariant`),
3. `I => (phase == 2 and scannedRoots == ROOTS and Quiescent implies
Converged and AspectsAligned)` (goal implication, i.e.
   `I => CompletionInvariant`).

`stepCompletion` (`merged.qnt`, `@step-universe` list) is the full
phase machine: phase-0 environment + pipeline actions, phase-1 drain
with the budgeted fault (`faults < 1`, reboot to phase 0), phase-2
tracked `CompleteScan` per root. The proof is a **safety invariant**,
not a liveness proof; no fairness premise is asserted.

Assumptions (the model's full `@assumes` set): ASS-1 (held), ASS-3 (held),
ASS-4 (unverified), ASS-5 (held), ASS-6 (open, no gate test), ASS-7
(partial); SCOPE-2, SCOPE-6, SCOPE-13, SCOPE-17 (smallest-free-id
quotient), SCOPE-18 (generation-token saturation). Reconcile with
`assumptions.json` when quoting (A5).

Non-claims: liveness/fairness; G2 bounded convergence; atomicity; the
model↔code link; instances beyond the completed rung.

No-touch rule: `Converged`, `AspectsAligned`, `CompletionInvariant`
in `merged.qnt` are untouchable. Exceptions only for a model finding
that breaks the model's own declared scope or fidelity (lands in
`merged.qnt` first, own commit, suite re-verified). Result chain: the
triple proves a property of `inductive-core.qnt`, not of the backend.

## 2. Representation (complete)

Total-map redesign done: every state variable total over constant
finite key sets with finite value sets (`inductive-core.qnt`; entry
`inductive-proof.qnt`; reduced instance PATHS p1..p3, HASHES 0..1,
SMALL 0..2). The 2026-11-29 widening (`ALBUM_METARECORDS` varies the
file-identity fields like the media branch) is correct invariant
content and stays. Standing gates after every model change: the
§4.5 differential (2000 paired traces) and `tools/audit.py` (42).

## 3. Conjunct ladder (one group per round)

1. `Domains` — totality, ranges, subset bounds, `phase`/`faults`.
2. KeyCoherent: `WithinBoundsCore` (anchor, = true),
   `AssetIdKeyCoherentCore`, `MetadataKeyCoherent` (two
   implications), `IdBudget` (present records ≤ PATHS+1).
3. Reachability + album coherence: `DupeCompleteRowAll`,
   `MetadataCompleteRowAll`, `PathConsistentRowAll`,
   `ConvergedFlagSetRowAll`, `AlbumRowCoherent` (id-0/media payload
   co-presence; DbLoss disposition carried from the parked plan).
4. Guard-support: resolvability, lease-held, identity-freshness,
   eager-evaluation totality, batch accumulation.
5. Batch/generation + intake coherence
   (`SweepRecheckBatchClean`-shaped, `NoLostUpload`-shaped).
6. `PhaseCoherent` (phase shape, monotone watermark, faults ≤ 1).

## 4. Check protocol (corrected semantics baked in)

Round loop: (a) select next conjunct, (b) add/strengthen exactly one,
(c) pre-filter cheaply, (d) typecheck + verify (`--init
initCompletion --step stepCompletion --invariant I
--inductive-invariant I --max-steps 2`), (e) record
round/conjunct/verdicts/runtime; on failure the violating action and
conjunct. Strengthen C or add its missing support → next round.
Forbidden: guard-narrowing, counter-capping, branch-removal, touching
the goal predicates. Done iff initiation PASS + consecution PASS +
§5 implication PASS; 20 rounds without convergence → STOP, record,
fallbacks (parked plan §8).

Binding checker facts (all pinned 2026-12-01, evidence in the parked
record): consecution checks the FULL `--inductive-invariant`
regardless of `--invariant`; per-conjunct consecution goes
exclusively through `search.invariantFilter` with the VCGen mapping,
which is verified (Step 0 below) — the mapping table in
`tools/PIPELINE.md` is data, not assumption. The induction hypothesis
must assign every variable (single-conjunct `--inductive-invariant`
fails assignment analysis). Filtered rungs check exactly one
transition at step 1 (step 2 vacuous without matching filter words);
unfiltered runs check both steps. The SMT-timeout string is distinct
from a genuine hold; timeouts are inconclusive, never holds.

Trust rule (from the residual solver puzzle, recorded open below):
holds (genuine UNSAT completions) are evidence in every run we have
made — on both lanes, both encodings, fresh and reused servers alike,
the fresh-server rerun reproduced all of them. Violation verdicts are
leads, not findings, until the trace is decoded against the conjunct
by name. Every counterexample goes through `tools/decode-itf.py`;
every new rung through `tools/run-rung.sh` (one rung = one fresh
server, generated+validated config, one TSV ledger row in
`tools/runs.tsv`); no verdict is recorded outside the ledger or its
logged equivalent.

Lane policy: stock 0.62.4 + `oopsla19` everywhere
(`probe/cfg-server.json`); all pre-switch evidence is arrays-lane and
marked provisional until twinned. The fix build (apalache-fix-test)
engages only on: #3508-signature divergence, a cell stock cannot
finish at ≤40 GB where the fix demonstrably can, or a stock-only
translation failure. One solver at a time; idle servers left alone;
`campaign-status.sh` before touching the shared lane.

## 5. Settled state

TypeOK preservation over all 372 transitions: 13 conjuncts
checker-green (series); vc0 and vc9 hold by source inspection (their
cells checker-infeasible at ≤40 GB — fold-built-universe cost,
both-lanes-equal); vc3 narrow-green on the fix lane (877 s), widened
infeasible. Round 1 (KeyCoherent group): VCs 16–19 hold; the VC15
"violation" is artifact-suspect (pre-state violated IdBudget itself).
Fix adoption stands (divergence fixed, translation regression gone,
detection intact with the identical gap shape; battery in the fork's
PR + `RUNLOG.md`). Widened-universe heavy cells are infeasible at
24–40 GB on both lanes — cost, not a fix regression.

## 6. Open findings (act on these)

Full detail, decoded tables, and preserved witness traces:
`tools/findings.md` + `tools/witnesses/` (committed; the lane raw
logs live under `$HOME/.cache/apalache-lane`; /tmp artifacts are
copied here).

| id                     | finding (one line)                                                                                                                                                                                                                                                                                                                                                                                                                     | status                                                                                                                                                      | next action                                                                                                                                                                                         |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F2                     | album aggregates underflow (model lacked the code's clamp)                                                                                                                                                                                                                                                                                                                                                                             | **RESOLVED** `5e2d44bf` — all 7 id-0 writes clamped; gates: typecheck ×3, audit 42/42, differential 2000/2000                                               | re-prove grid cells touching album aggregates (post-clamp series running)                                                                                                                           |
| F3                     | N5 re-index delta-source divergence (model read the stale payload's fileSize; backend recomputes from the member)                                                                                                                                                                                                                                                                                                                      | **RESOLVED** `9f170381` — backend-faithful delta; differential 2000/2000; envelope arithmetic proved universe cap correct, widening cancelled               | verification reduces to F1's probe                                                                                                                                                                  |
| F1                     | allocator escape: pre-shape reachable (discriminator-confirmed)                                                                                                                                                                                                                                                                                                                                                                        | **RESOLVED** — SCOPE-17' guard `555a59ba`: allocation refused at the boundary; state(19) HOLDs post-guard (2026-12-05), the F1 witness no longer reproduces | closure proven; none                                                                                                                                                                                |
| F4                     | universe bounds lag the guarded model: IdBudget ≤ 4 while 5 in-domain records are reachable via legal steps (ghost re-index into the spare slot); album itemCount ≤ 3 while 4 members are legal. Fixed: IdBudget ≤ 5, album itemCount 0..PATHS+1 (typecheck clean). BUT the widened album universe (+25% METARECORDS) makes state(0) t200-299 infeasible at 40 GB at 100/50/25 transitions (three OOMs, 2026-12-05)                    | **OPEN — resource-blocked**                                                                                                                                 | Option B: factor the album branch into structured conjuncts (itemCount ≤ member count, itemSize ≤ Σ member sizes) as Round-2 ladder work; hand-evidence for the t200-299 album cells in the interim |
| puzzle                 | violation verdicts under invariantFilter fire on states that satisfy the labeled conjunct — 5 instances now, all decomposing as: real break of a DIFFERENT conjunct (mp-domain/IdBudget), reported under the state(20) label                                                                                                                                                                                                           | **RESOLVED as H-A (2026-12-04)**: the filtered check misaligns check/label on multi-break states — the id-5 escape is REAL, its reports were mislabeled     | fork issue #2 update with the discriminator trace; label-reliability caveat for all filtered violation verdicts                                                                                     |
| puzzle-2               | mp-domain violations with fully in-universe decoded states — CONFIRMED as solver-level constraint loss (H-C) on fold-built set membership: the state(0) post-F5 rung violated with a state1 one step after init whose every mp row is inside the narrow METARECORDS (field-wise verified) and DOMAIN exactly 0..4; the printed InvariantViolation formula carries skolem constants (ic_/isz_) for the fold-built set's element witness | **CONFIRMED H-C** — cleanest reproducer: minimal spec, narrow universe, one-step state, hand-checkable 5-row state                                          | fork issue #2 update with this trace + .tla printout; suspected defect site: Keramelizer/rewriter skolemization of fold-constructed set membership                                                  |
| **defect-gate status** | the fold-skolem defect (fork issue #2) gates _trusted violation labels_ only — NOT the ladder: holds are banked, decode-first attributes violations, analytic evidence covers multi-break states. The fix is picked up when a cell genuinely needs a trusted label                                                                                                                                                                     | issue #2 + reproducer; fix-stream item                                                                                                                      |

Review rule (2026-12-03): findings F3+F1 are reviewed together with
the post-clamp verdict inventory before any model change — the
unbiased cell series (10 rungs) exists to complete that inventory.
INVENTORY COMPLETE 2026-12-03: 10/10 HOLD (states 16-18, 21-23 on
t0-99; 1, 2, 12, 13 on t200-299) — the clamp introduced no
regression anywhere, and both problematic batches' non-aggregate
cells hold. The review can now proceed on the complete picture:
F2 closed, F3 + F1 open, 10 fresh green cells banked.

Dated track record (kept; witness traces committed in
`tools/witnesses/`):

- 2026-12-02 pre-clamp: state(0) t200-299 violated ~18 min (album
  `itemSize −1`, F2 floor); state(19) violated ~29 min (id-5 shape,
  F1). Ledger rows; `w-preclamp-*.itf.json`.
- 2026-12-03 post-clamp: state(0) violated ~60 min — NOT a clamp
  regression; decoded step is `UploadIndexed(p1)` re-indexing an
  unrowed path whose stale payload row survives (`fileSize 0`) while
  `files.len = 2`: album delta `+2`, `5→7` > max 6 → F3. State(19)
  violated ~33 min: same F1 shape, album itemSize clamped at 0 in
  post (clamp working). `w-postclamp-*.itf.json`.

## 7. Forward protocol (ordered; each step gates the next)

> Superseded: the reduced-instance proof is complete (see CURRENT
> POSITION). Steps 1–4 are retained as the historical protocol; the F4
> "resource-blocked" row and the §5/§6 resource notes describe the
> pre-completion state.

Step 0 — mapping. DONE (two independent proofs: inlined-dump order +
4/4 fixture mirrors; table in `tools/PIPELINE.md`). The transition-map
sub-item is also DONE (2026-12-08): `tools/transition-map.tsv` records
the index → branch map for all 366 transitions, regenerated by
`tools/transition-map.py` from a TransitionFinderPass dump. The dump
needs a patched Apalache jar (`tools/transition-map-patch/`): the stock
`--write-intermediate=true` dies writing the InlinePass JSON (the
inlined module's JSON exceeds the ~2 GB Java array limit), so the patch
skips the JSON. The index is the pass's id order, **not** the source
order of the `any` branches (source branch 0 = transition 67; source
branch 5 = transition 0). Validated against the rung server logs: each
batch's `Transition #N is disabled` set equals the map's constant-false
set exactly (`tools/transition-map-check.py`, 42/52/48/26, zero
missing/extra). The allocator `WorkerApplySuccess` is transitions
144/253/316 (batches 100:199 / 200:299 / 300:365). The map is identical
for the Round-2b and Round-4 invariants (regenerated and diffed), so
the numbering is invariant-independent. Note: 372 is the TypeOK census
model's transition count, not the reduced model's 366.

Step 1 — encoding controls on stock/oopsla19. (a) DONE: state(20)
id-5 rung violates identically under oopsla19 (~22 min vs ~23 under
arrays) — not an arrays artifact. (b) The green twin (one
established narrow TypeOK cell under oopsla19) is still owed. Both
agree → arrays verdicts transfer; disagree → re-prove the
disagreeing cell from scratch and record an encoding finding.

Step 1b — fresh-server rerun. DONE: state(3) batch completed on
fresh fix iron — 52 genuine UNSAT holds, 48 pre-discarded, zero
violations, zero timeouts, clean NoError. Contamination hypothesis
dead; old holds stand as reproduced (ledger rows 2026-12-01).
Allocator bisection: RESOLVED 2026-12-02 — both halves (t200-249,
t250-299) OOM clean at the full 40 GiB, zero per-transition
verdicts: batch infeasible-at-40g for state(3). Neither stop
condition met (no violation, no completion); the batch-level
completeness question is unanswerable at this granularity. Ledger
rows; narrative in the parked record.
Post-clamp witness reruns: RESOLVED 2026-12-03 — state(0) violates
~60 min (F3, ceiling, NOT a clamp regression), state(19) violates
~33 min (F1 unchanged; clamp working). Ledger rows; detail in §6 +
`tools/findings.md` + committed witnesses.
Live mapping reruns: RESOLVED — state(0) and state(19) attributed
violations confirmed the mapping a fourth way; state(20) anomaly
recorded as the solver puzzle (§6). Ledger rows; narrative in the
parked record.

Step 2 — model corrections before grid work (order chosen so the
rounds run on the corrected model once): (i) F2 clamp — DONE
(`5e2d44bf`, gates passed). (ii) F3+F1 review — IN PROGRESS: the
unbiased cell series (10 rungs, post-clamp, running) completes the
verdict inventory; then decide per finding (model fix vs conjunct vs
scope), differential-gated. (iii) F1 reachability probe. Then the
per-conjunct Round-2 grid under validated indices: narrow t0–99
first (the five item-3 conjuncts), then remaining batches; new
conjuncts plus previously-violated cells only (rounds are monotone
in the pre-state). 40 GB solo servers, long caps, one rung per
fresh server where decisive; state(3)-class batches sliced.

Step 3 — strengthening loop on F1/F3 outcomes: candidate conjunct or
model change (differential-gated) → narrow smoke → widened
confirmation attempt; infeasible cells get hand-evidence with
per-conjunct source arguments, never bare claims.

Step 4 — goal implication (`I ⇒ CompletionInvariant` at
quiescence; the IndProp shape `--init IndInv --inv Safety --length
0` equivalent), then the saturated-comparison witness.

CURRENT POSITION: the reduced-instance convergence proof is COMPLETE.
Round2b, Round3 (Round2b base) and Round4 (with the fixed
GoalPresenceAbsent) are each inductive over all four transition batches
(state(0), t0-99/t100-199/t200-299/t300-365); `Round4 implies
CompletionInvariant` HOLDs (`--init initI --step Skip`, folded-invariant
shape); the saturated-comparison witness passes. Model corrections F2/F3/
F4/F5, SCOPE-17', B4 (kind-split maps) and B5 (fold-free value domains +
corrected album itemSize universe) are in; the fold-skolem checker defect
(fork issue #2) is bypassed by B5's ApaFoldSet-free encoding. Caveats:
coverage rests on the codified bounded-search/filter methodology (now
machine-grounded: the 366-transition map and its batch partition are in
`tools/transition-map.tsv`, validated against the rung logs), and the
proof is at the reduced instance under the recorded ASS/SCOPE assumptions
(plan §1-§2).

### SCOPE-17 wired into the catalog (2026-12-09)

`555a59ba` added SCOPE-17 and the allocation guard to the core but left the
catalog half-wired, so `just quint check` failed on a clean tree (schema enum,
uncited scope, stale traceability, stale doc). Fixed: SCOPE-17 added to the
schema enum; `@scope SCOPE-17` on the two allocation actions in `merged.qnt`
and in the core; the scope bound reworded to cover all three id forms
(backend hash / pipeline counter / core finite scan); traceability and
`docs/eventual-consistency.md` regenerated. `just quint check` is green.

### B4 landed (2026-12-06, commit f85d88f4)

The payload table is split into two total maps over disjoint static key
sets — `albumPayload` ({0} -> absent ∪ ALBUM_METARECORDS) and
`mediaPayload` (1..PATHS+1 -> absent ∪ MEDIA_METARECORDS) — riding on
Round 1's MetadataKeyCoherent (only id 0 is an album). merged.qnt keeps
its single map; the differential projection composes the split maps.
Value-set cost ~4.8× lower (album cross-product over 1 slot instead of 5).

F6 found by the B4 differential: the F5 commit had replaced
merged.qnt's UploadIndexed album delta wholesale, destroying the F3
else-branch (unrowed new member adds it.len). Restored to the 3-way
form; differential 2000/2000 identical.

B4 payoff rung (state(0) initiation, t200-299): produces a verdict in
~8 min. Attribution caveat: the same cell/config also produced a
violation pre-split (2026-12-05T19:54, head e4de0d65), so B4 is NOT
established as what made this cell feasible; the earlier OOMs were at
head 555a59ba. The verdict is a spurious VIOLATION: the counterexample
state satisfies every Round2b conjunct (decoded field-wise; the one
earlier flag was a decode-itf hardcode missing the F4 widening, fixed).
The fold-skolem defect fires on the split encoding too — the split
changes key domains and the media membership domain (125->55 shapes),
but ALBUM_METARECORDS is the same fold (~71 shapes, essentially
unchanged) and the violation is on the album domain, so fold-set-size
independence is NOT established; only that map/key-domain splitting is
not a workaround (see fork issue #2 UPDATE-formula-evidence.md).
Remaining trigger: the membership test against a fold-built (ApaFoldSet)
value domain under the inductive check.

Formula-level gate PASSED (2026-12-06): the split encoding's exact
checked VC-0 was extracted from `04_OutInlinePass.tla`
(`witnesses/w-b4-split-vc0-fragment.tla`) and hand-evaluated on the
counterexample state (`witnesses/w-b4-split-vc0.itf.json`) — faithful
(ic 0..4, isz {0..6}) and satisfied. So the split encoding is faithful
and the defect is confirmed for both encodings.

### B5 landed (2026-12-06, commit 7ec44c3d)

The seven finite value-domain sets were rebuilt with `.map`/`.flatten`
over ranges instead of `.fold` (a fold-built set compiles to
`ApaFoldSet`, the defect's trigger; the map-built form compiles to an
expandable UNION of comprehensions). Sets element-wise equal (3780/54/
55/7/600; equality test + negative control). Products are chains of
single-step defs — the parser rejects ~6 nested `.map(lambda =>)`.

B5 EXPOSED A GENUINE NON-INDUCTIVENESS the fold-skolem defect had been
masking: the album itemSize universe was `0..2*PATHS`, but the album can
hold up to `PATHS+1` members (media ids 1..PATHS+1; duplicate-path
uploads are backend-faithful), each `fileSize <= 2`, so itemSize reaches
`2*(PATHS+1) = 8`. Corrected ITEMSIZE_VALUES to `0..2*(PATHS+1)` and
decode-itf's range. Rung state(0)/t200-299 now HOLDs (initiation,
consecution, implication; ~55 min; was a genuine counterexample before
the fix). Witness: `witnesses/w-b5-genuine-isz8.itf.json`.

Significance: the checker defect was not merely noise — its spurious
verdicts pre-empted the search and hid a real invariant gap. B5 is the
encoding-level workaround (no `ApaFoldSet` in checked formulas); the
fork fix-stream remains the proper remedy.

Standing rules: `checker.timeout-smt` stays 0; Z3 thread reduction
is one bounded experiment if an affordable rung OOMs;
`no-deadlock` left alone; candidate pre-filtering via simulation
(`quint run`), never TLC.

Ledger reproducibility caveat (2026-12-06): `runs.tsv` pins each rung's
scratch as `path@blob:<sha>@head`, but the scratch blobs are regenerated
under `/tmp` and are not persisted in the repo, so a blob hash alone
cannot be re-materialized after `/tmp` turnover. Two rungs at the same
config with different blobs (2026-12-05T19:54 `13fbcb28…` vs
2026-12-06T02:07 `b42dfcf6…`) could not be diffed. Persist the scratch
(registry under `utils/quint/inductive/witnesses/` or the lane cache)
when a rung's verdict is load-bearing, so the blob is checkable.

## 8. Layout, gates, shared state

`utils/quint/inductive/`: `inductive-core.qnt` (derived artifact of
`merged.qnt`), `inductive-proof.qnt` (entry), `tools/` (`run-rung.sh`

- `runs.tsv` ledger, `decode-itf.py`, `PIPELINE.md` with the
  verified VC map, `check-filter.sh`, `apalache-server.sh`,
  `campaign-status.sh`, `audit.py`, `filtertest*.qnt`), configs in
  `$HOME/.cache/apalache-lane/`. Shared lane across worktrees — check
  `campaign-status.sh` first; narrow scratch regenerates via
  `git show 88747197^:utils/quint/inductive/inductive-proof.qnt` +
  sibling core into a mirrored dir (relative imports). Upstream
  reproducers live on branch `quint/upstream-repro`; foreign repos are
  read-only, findings go to our fork. Merge-gate regression stays
  `just quint check/test` + the 70-run suite; the inductive lane is
  advisory until G1.

## 9. Test points per step (binary summary)

Initiation PASS (init ⇒ I, VC counts > 0) and consecution PASS (no
counterexample, genuine-holds lines in the server log) per round;
then implication PASS; then saturated comparison. A timeout, a
connection drop, an OOM, or a missing server-log line is never a
verdict — record as resource data and re-plan the rung (smaller
batch, bigger heap within the 40 GB solo envelope, or hand-evidence
class with a source argument). Twenty rounds without converging →
STOP, record, parked plan §8.
