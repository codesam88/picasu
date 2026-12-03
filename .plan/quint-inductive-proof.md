---
status: in-progress
type: feature
priority: medium
area: testing
---

# Inductive proof of the convergence claim (clean direction)

Forked 2026-12-01 from `quint/inductive-proof` @ `050f0d29` (squashed
exploration record; that branch adds only its pointer commits on top
and is not touched further). This plan is the current working spec.
Detours and dead ends of the forked-out exploration are recorded
there, not here — see its dated entries if needed. Recent detours of
this direction that were closed are compressed below to their
resolutions; the details live in the parked record and RUNLOG.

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

Assumptions: ASS-3 (held), ASS-6 (open, no gate test), ASS-7
(partial); SCOPE-2, SCOPE-6, SCOPE-13, SCOPE-17 (smallest-free-id
quotient), SCOPE-18 (generation-token soundness). Reconcile with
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

F2 — album aggregate underflow (model fidelity gap, fix FIRST). A
TrashToggle-shaped step drives `metadataPayload.get(0).itemCount` to
-1, outside the universe. A live E1a mapping rerun found the sibling:
a different t200-299 transition drives `itemSize` to -1 (count 2→1,
everything else preserved) — same missing floor, second field, same
fix. Real code clamps: `apply_album_delta` uses `.max(0)` + saturating
ops, and flush_tree's removal deltas are gated on `!old_trashed`. The
model lacks both. RESOLVED 2026-12-03 (`5e2d44bf`): all seven id-0
album writes clamped at zero (`if (EXPR < 0) 0 else (EXPR)`),
mirroring the real `.max(0)` + saturating ops. Gates: typecheck x3
clean, audit 42/42, differential 2000/2000 identical (SCOPE-17
quotient notes only). Backstop-only per site analysis.

Open sub-question: whether the F2 pre-shape (count 0

- live member) is reachable — decides clamp-only vs clamp+ownership.
  The `AlbumStatsConsistent`/`NoPhantom` vals (test-only in core) get
  proven on the faithful model afterwards.

F1 — allocator escape at the IdBudget boundary (genuine Round-2
gap). A WorkerApplySuccess-shaped step fires with all four media
slots occupied by unrowed ghosts and the album absent;
`nextFreeId` returns 5, outside IDS. Pre-state verified 25/25; post
breaks IdBudget + TypeOK domains. The core's comment claims IdBudget
rules this state out — the trace refutes that. Deciding question:
reachability of the pre-shape from init (bounded temporal probe; no
verdict trust needed). Reachable → scope/quotient decision (widen
IDS or document the abstraction boundary). Unreachable →
row-ownership conjunct (every present record rowed) and the proof
strengthens. Source context: real sequences are unbounded; album
recovery is per-directory, not a global id 0.

Residual solver puzzle — recorded open, NOT blocking. Several
violation verdicts have decoded posts that satisfy the checked
conjunct (id-5 class, four instances). Encoding-independent
(reproduced under oopsla19), lane-independent (both builds), and
never once corrupted a hold. With mapping proven and the pre-states
mechanically verified, the remaining readings are solver-side
constraint loss or an unstated assumption effect. Disposition: treat
violation verdicts as leads (trust rule above); document with a
minimal reproducer to our fork's tracker when the campaign pauses;
never post to foreign repos directly.

## 7. Forward protocol (ordered; each step gates the next)

Step 0 — mapping. DONE (two independent proofs: inlined-dump order +
4/4 fixture mirrors; table in `tools/PIPELINE.md`). Remaining
sub-item: the transition map (`XX_OutTransitionFinderPass.tla`) to
ground the batch-coverage claim (372) and identify which batch slot
the allocator action occupies. The CLI dump reruns have failed twice
in preprocessing (OOM at InlinePass, then another preprocessing
error); next attempt reads the numbering from the already-obtained
inlined dump rather than rerunning the failing CLI shape.

Step 1 — encoding controls on stock/oopsla19. (a) DONE: state(20)
id-5 rung violates identically under oopsla19 (~22 min vs ~23 under
arrays) — not an arrays artifact. (b) The green twin (one
established narrow TypeOK cell under oopsla19) is still owed. Both
agree → arrays verdicts transfer; disagree → re-prove the
disagreeing cell from scratch and record an encoding finding.

Step 1b — fresh-server rerun. DONE: state(3) batch completed on
fresh fix iron — 52 genuine UNSAT holds, 48 pre-discarded, zero
violations, zero timeouts, clean NoError. Contamination hypothesis
dead; old holds stand as reproduced. Residual: whether the
allocator transition was among the checked 52 or the discarded 48 —
the Step-0 transition map answers this and may deflate the residual
puzzle to a pre-check question.
Allocator bisection (runs after the oopsla19 green twin resolved):
bisect t200-299 by halves on state(3), narrow, stock/oopsla19, via
the runner, one fresh server per probe. A violating half localizes
the allocator-capable transitions and re-tests completeness on the
narrowed set; no violating half anywhere points at pre-check
discarding as the mechanism (investigate the discard criterion next,
not the solver). Stop rules: stop at the first half that violates
with an id-5-shaped decoded post (allocator found — log its
transitions, proceed to Step 2); stop after full coverage with no
violation (record as systematic miss on this query class, proceed to
Step 2 anyway — holds are recorded per checked set, and the
transition map gets the coverage claim instead of batch arithmetic).
P1 (t200-249) RESOLVED 2026-12-02: clean heap OOM at the full 40 GiB,
zero per-transition verdicts first. This is NOT the contamination
pattern (no stale server — fresh stock iron, runner-managed) and NOT
a miss (no UNSATs banked, nothing to mistrust). It is the widened-
universe-class wall manifesting on the _narrow_ model for this
conjunct/batch: state(3) t200-299's own encoding cost exceeds 40 GB
solo. Per the stop rules this is neither stop condition (no
violation, no completion) — P2 (t250-299) proceeds on the same
setup; if it also OOMs, the batch is recorded infeasible-at-40g and
Step 2 proceeds via slicing/narrowing rather than the full-row grid.
OUTCOME 2026-12-02: P1 (t200-249) and P2 (t250-299) BOTH OOM clean
at the full 40 GiB with zero per-transition verdicts — batch
infeasible-at-40g for state(3) on stock/oopsla19. Neither stop
condition met (no violation, no completion); the batch-level
completeness question is unanswerable at this granularity. Step 2
proceeds via slicing (pre-state minus the two universe memberships,
sound by weakening, spurious violations decoded against full Round2)
and narrower batches — the transition map still gets the coverage
claim, but per-checked-set holds replace per-batch verdicts.
Post-clamp witness reruns (2026-12-03, both rows in ledger):
state(0) VIOLATES (~60 min) — decoded: NOT a clamp regression. The
step is UploadIndexed(p1) re-indexing an unrowed path whose stale
payload row survives (fileSize 0) while files.len=2: album delta
it.len − staleFileSize = +2, itemSize 5→7 > ITEMSIZE_VALUES max 6.
The clamp held (no negative anywhere); the finding is a CEILING gap
on the N5 re-index path (stale payload size is not the member's
size). state(19) VIOLATES (~33 min) — decoded: same id-5 allocator
shape, pre verified; album itemSize clamped at 0 in post (clamp
working). F2 floor CLOSED; new finding F3: N5 re-index album-size
ceiling drift. Findings queued for review before any model change.

Live mapping reruns via the runner (stock/oopsla19, narrow, t200-299,
fresh server per rung, ITF preserved + decoded): state(0) VIOLATED
in ~18 min with a singleton mp-domain violation — album itemSize -1
at id 0 (a sibling of F2's itemCount gap: same missing floor, different
field). Pre-state satisfies all 25. State(19) VIOLATED in ~29 min;
decoded post is the id-5 shape (violates {0,3,4,5,19}, Dupe holds in
both states). This is the third and fourth independent confirmation
that state(k) selects the k-th conjunct on real checkers (inlined
order + fixtures + two live attributed violations). Remaining anomaly
is narrow and precise: state(20) verdicts whose decoded posts satisfy
Dupe — both lanes, both encodings. Either solver-side constraint
loss on this query class or an unstated assumption interacting with
the filter; it no longer blocks attribution and goes to the fork as
a reproducer-backed issue.

Step 2 — model fixes before grid work (order chosen so the rounds
run on the corrected model once): (i) F2 clamp into `merged.qnt`,
re-derive core, differential + audit; re-prove the grid cells that
touch the album aggregate. (ii) F1 reachability probe (bounded
temporal query, narrow, stock lane via the runner). Then the
per-conjunct Round-2 grid under validated indices: narrow t0–99
first (the five item-3 conjuncts), then remaining batches; new
conjuncts plus previously-violated cells only (rounds are monotone
in the pre-state). 40 GB solo servers, long caps, one rung per
fresh server where decisive.

Step 3 — strengthening loop on F1/F2 outcomes: candidate conjunct or
model change (differential-gated) → narrow smoke → widened
confirmation attempt; infeasible cells get hand-evidence with
per-conjunct source arguments, never bare claims.

Step 4 — goal implication (`I ⇒ CompletionInvariant` at
quiescence; the IndProp shape `--init IndInv --inv Safety --length
0` equivalent), then the saturated-comparison witness.

Standing rules: `checker.timeout-smt` stays 0; Z3 thread reduction
is one bounded experiment if an affordable rung OOMs;
`no-deadlock` left alone; candidate pre-filtering via simulation
(`quint run`), never TLC.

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
