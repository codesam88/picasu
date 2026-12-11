# CORRECTION (2026-12-09): the "spurious SAT / fold-skolem" defect is WITHDRAWN

The entries below that describe a checker soundness defect (the "fold-skolem"
spurious violations, the F1 "spurious SAT", fork issue #2) are **withdrawn**.
A systematic re-investigation found no Apalache soundness bug; every
reproduced verdict is consistent with its own spec. Keep the historical
entries for provenance, but do not act on them.

Evidence (all reproducible; details in the apalache fork worktree
`.plan/apafoldset-membership.md`):

- **Membership over fold-built record sets is sound.** An exhaustive ladder
  (shallow fold -> 3-level nest -> campaign-sized 4860-shape domain; fold-free
  and negative controls) never produced a satisfying state reported violated,
  even with the bloated symbolic `has` present (up to 64 SmtExprElemPtr
  members for a 7-element set).
- **The campaign verdicts were fold-VALUE / model gaps, not membership.**
  - The `fold-narrow` reproducer's album fold drops its accumulator
    (`Set(true,false).fold(accS,(accB,hs) => ...)`), so the built domain has
    one itemSize; the verdict matches the spec as written.
  - The pinned pre-widening entry accumulates correctly; its violation is
    genuine (album itemCount = -1, predates the F2 clamp).
  - The corrected F4-widened/identity-fixed/accumulating scratch gives a
    genuine violation: album itemSize = 7 outside 0..6 (a true 4-member
    aggregate). The B5 widening to 0..2*(PATHS+1) fixes exactly this.
- **`FoldSetOverFoldSet` is documented behaviour.** Its operator ignores its
  accumulator, so it is a non-commutative fold;
  `docs/src/apalache/principles/folds.md:43-57,72-73` states the iteration
  order is arbitrary and the result unique only for associative+commutative
  operators.
- **The F1 probe "spurious SAT" was an invariant-semantics mis-read.** Re-run
  on the fork build: the counterexample has `f1PreShape = FALSE` (album
  present, one media record per path), so `--invariant f1PreShape` violated is
  CORRECT. The probe comment's "negation trick" was applied with the
  un-negated predicate.

What remains genuine (model/tooling, NOT Apalache soundness): the F2
floor clamp, F3 delta-source, F5 trash gate, the album itemSize universe
bound (B5's 0..2*(PATHS+1)), and the reduced-instance `ForceModify("p4"/
"p5")` simulator hazard. The Round2b/Round3/Round4 inductive greens on
the current (map-built) entry stand.

# Post-clamp witness findings (F2 floor closed; F3 ceiling gap) — committed record

The lane logs live under `$HOME/.cache/apalache-lane` (durable) and
`/tmp/opencode` (ephemeral). This file is the committed home of the findings
content. Companion bundle (traces, decoded tables, configs, decoder) lives on
`codesam88/apalache@quint/upstream-repro`, `vc3-fix-validation/` @ `4e23f1a6`.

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

- F2 floor: **CLOSED** by clamp (`5e2d44bf`; differential 2000/2000, audit
  42/42).
- F3 ceiling: **RECLASSIFIED 2026-12-04 — not an independent universe gap.**
  Envelope arithmetic: IdBudget caps present records at 4 (album + 3 media);
  each member's `fileSize ≤ SMALL.max = 2`; so the reachable album itemSize ≤
  3×2 = 6 = exactly the current universe cap. The itemSize-7 witness post has
  FIVE present records — it is F1's allocator escape reaching through the
  budget boundary and dragging the album aggregate past the universe with it.
  Widening the universe would mask F1; it is cancelled. Remaining in F3: the
  delta-source fix (backend-faithful: add `it.len` outright on the new-member
  path, subtract the old record's fileSize only when the record existed —
  applied 2026-12-04, gates in flight). Verification of F3 reduces to F1's
  probe: if the pre-shape is unreachable, F3 has no reachable instances.
- F1: **RECLASSIFIED 2026-12-04 — the F1 "model gap" is void; the witness
  pre-shape is NOT reachable.** The reachability probe
  (`scripts/f1-probe.qnt`, committed) found the duplicate-path shape
  "violated" — but the decoded counterexample state has ONE media record per
  path (shape false), and an `--max-steps 0` initiation run violates too (init
  cannot even produce media records). Spurious SAT at initiation on a minimal
  spec: one 15-variable state, a two-line invariant, no
  universes/folds/setOfMaps. Encoding- independent (oopsla19 AND arrays, both
  with satisfying posts). Traces: `w-f1-relaxed-dup-path`,
  `w-f1-init-spurious`, `w-f1-init-spurious-arrays` (all committed).
  Consequence chain: (a) the F1 witness pre-shape's "reachability" question is
  moot — the same false-SAT class produced the F1 _witness_ itself, so F1
  downgrades to a solver-puzzle instance, not a model gap; (b) the
  row-ownership conjunct is unproven as inductive support until the puzzle is
  resolved (its Round-1-era greens are suspect under the same class); (c) the
  campaign's cheapest, sharpest reproducer for the fork is now this probe:
  minimal spec + one-step initiation violation with a satisfying decoded
  state.
- F1 (probe outcome): **BLOCKED on the solver puzzle.** The ladder cannot
  credit Round-2/Round-3 greens while false SAT can fabricate witnesses.
  Disposition: the puzzle (fork issue #2) is now THE blocker for the proof
  campaign, not a side record.

- B4 formula-level pass (2026-12-06): the split encoding's exact checked
  formula was extracted from `04_OutInlinePass.tla` and hand-evaluated on the
  B4 rung's counterexample state. Faithful (ic fold 0..4, isz closure {0..6},
  identity 0s, conv TRUE, hsl {T,F}) and SATISFIED by the state (album
  ic=4/isz=6; media rows within HASHES/SMALL). Apalache asserted the negation.
  So the fold-skolem defect is confirmed at the formula level for BOTH the
  single-map (12-05) and kind-split (12-06) encodings. Traces:
  `w-b4-split-vc0.itf.json`, `w-b4-split-vc0-fragment.tla` (committed; mirror
  of the fork bundle's `split-vc0-fragment.tla`).

- B5 (fold-free value domains) exposed a GENUINE non-inductiveness
  (2026-12-06). Rewriting the seven value-domain sets
  (ALBUM/MEDIA_METARECORDS, ALBUM/MEDIA_PAYLOAD_DOMAIN, FILESTATES,
  MEDIA_ASSETRECORDS, INTAKE_UNIVERSE) as `.map`/`.flatten` chains over ranges
  removed every ApaFoldSet from the checked Domains formula (verified: 0 folds
  in all domain defs; the sets are element-wise equal to the fold versions,
  sizes 3780/54/55/7/600). The B5 rung then found a consecution counterexample
  that is NOT spurious:
  - state0 satisfies Round2b (decoder: all conjuncts HOLD; album ic=1/isz=6
    with 3 members summing 6), and a valid allocation step rows another
    member, giving state1 with album isz=8.
  - isz=8 is outside the album value universe ITEMSIZE_VALUES = 0..2*PATHS =
    {0..6} -> Domains.albumPayload genuinely violated. Root cause: the album
    can hold up to PATHS+1 members (media ids 1..PATHS+1; duplicate-path
    uploads are backend-faithful -- upload always creates a new asset), each
    fileSize <= max(SMALL)=2, so itemSize reaches 2*(PATHS+1) = 8. The
    universe (and the "up to PATHS.size() members" comment) under-counted by
    one member. The earlier fold-skolem spurious violations MASKED this real
    gap. Fix: ITEMSIZE_VALUES = 0..2*(PATHS+1); decode-itf range updated to
    match. Evidence: `witnesses/w-b5-split-vc0.itf.json` (the counterexample),
    `/tmp/opencode/b5-check` (B5 scratch + equality tests).

- Reduced-instance simulator hazard (pre-existing, 2026-12-06): stepCompletion
  hardcodes per-path branches `ForceModify("p1".."p5")` (core:1305), and
  ForceModify evaluates `files.get(p)` in its `nondet` draws BEFORE the
  `p.in(PATHS)` guard (core:729-731). At PATHS != 5 the out-of-PATHS branch
  raises QNT507 in the Quint simulator (Apalache tolerates it, so rungs are
  unaffected). Blocks ad-hoc `quint run` probes at the reduced instance; the
  differential/simulator gates run at the canonical 5-path instance. Fix (not
  yet applied): move the `p.in(PATHS)` guard ahead of the draws, or
  parameterise the branch list.

- Round-2 resolution (2026-12-06): Round2b HOLDs on state(0) for all four
  transition batches (t0-99, t100-199, t200-299, t300-365) under the codified
  filter methodology. The fold-skolem defect was bypassed by B5's
  ApaFoldSet-free encoding; the batches cover the enabled transition space
  (198 enabled of 366 found; the rest are disabled at the explored states).
  Witnesses: the runs.tsv ledger rows for blob 49963a72.

- Goal-implication shape (2026-12-06): the documented check
  `--init initI --step Skip --invariant CompletionInvariant` is TOO STRONG.
  initI draws the product of the finite domains, which is a strict superset of
  Round2b (the counterexample has record.assetId != key, violating
  AssetIdKeyCoherent). Checking the folded form
  `--invariant "Round2b implies CompletionInvariant"` is the right shape
  (vacuously true off-Round2b), and it still fails — because Round2b is an
  INTERMEDIATE invariant, not the goal-implying one. The goal implication
  belongs to the final invariant (Round3/Round4), which is not started. So the
  Round-2 resolution does not yet give convergence.

- Consolidation (2026-12-06): the B5 fold-vs-map equality test is committed as
  `scripts/b5-set-equality.qnt` (run: `just quint b5-equality`);
  `decode-itf.py` now reads both ITF variable spellings (`::` from
  `quint verify`, `_` from a direct CLI run) and PIPELINE.md documents the
  transition-batch coverage and the ERROR-vs-HOLD rule.

- Round-3 ladder base was stale (2026-12-06): Round3 was defined as
  `Round2 and GuardSupport`, dropping Round2b's AlbumAggregateBound. The
  ladder is cumulative (plan §3), so Round3 must be `Round2b and
GuardSupport`. Evidence: the t200-299 rung found a Round3-state with
  album itemCount=4 / itemSize=8 and ZERO non-trashed members (so the
  aggregate bound is violated, but Round3 without it admits the state);
  a further add steps to itemCount=5 / itemSize=10, outside the album
  Domains universe. With the Round2b base the pre-state is excluded.
  Corrected; the t0-99/t100-199 HOLDs obtained with the stale base are
  superseded and being re-run.

- Round-4 goal implication + a negated conjunct (2026-12-07): with Round4
  inductive, the goal check `--init initI --step Skip --invariant
"Round4 implies CompletionInvariant"` failed. Counterexample: a state with
  path p1 rowed (row 4, record present) but file absent, and thumb[hash]
  unset. `Converged` requires `files.present == (row != 0)`; Round4's
  GoalPresencePresent gives `present -> row != 0` but GoalPresenceAbsent
  was coded as `row != 0 -> not present` (a stray `not`), the opposite of
  its comment ("a path row => the file is present"). So Round4 admitted a
  ghost-row state and did not imply the goal. Fixed the `not`; the goal
  implication then HOLDs (NoError). Round4's inductiveness is being re-run
  with the strengthened conjunct.

## Transition-index map (2026-12-08)

The `search.transitionFilter` index is the position of a `Next$` declaration
in Apalache's `TransitionFinderPass` output, sorted by internal expression id.
It is **not** the source order of the `any { ... }` branches in
`stepCompletion`: source branch 0 (`ExternalModify("p1")`) is transition 67,
source branch 5 (`ExternalDelete("p1")`) is transition 0. The compiled TLA+
keeps source order (`cur.tla`'s `stepCompletion`), so the divergence is
introduced by the inliner's id assignment, not by quint.

- Count: 366 transitions, confirmed by every rung server log
  (`> Found 366 transitions`); the four batches `0:99/100:199/200:299/300:365`
  partition `0..365` by construction.
- Map: `scripts/transition-map.tsv` (index, phase, action, args, batch);
  regenerated by `scripts/transition-map.py` from a TransitionFinderPass dump.
- Validation: for each batch, the rung server log's
  `Transition #N is disabled` set equals the map's constant-false set exactly
  (42/52/48/26; the constant-false set is the 168 branches carrying a literal
  `"p4"`/`"p5"` path arg). `scripts/transition-map-check.py`.
- Allocator: `WorkerApplySuccess` (the SCOPE-17' guard site) is transitions
  144 (phase 0), 253 (phase 1), 316 (phase 2) — batches 100:199, 200:299,
  300:365 respectively; all three batches verified.
- The map is identical for the Round-2b and Round-4 invariants (regenerated
  and diffed), so the numbering is invariant-independent.

Tooling note: the TransitionFinderPass dump needs a patched Apalache jar
(`scripts/transition-map-patch/`). Stock `--write-intermediate=true` dies at
InlinePass writing the JSON (the inlined module's JSON exceeds the ~2 GB Java
array limit at the 40 GB envelope); the patch writes only the `.tla`. A direct
CLI run also needs `-Xss64m` (Snowcat stack-overflows on the 366-deep
disjunction at the default stack); the lane server runs it on a ZIO thread and
does not need this.

## Second-instance check of Round4 (2026-12-09)

Direction B from the plan: re-run the proof invariant at a second instance to
test size-robustness. Entry `inductive-proof-p4.qnt` (PATHS = p1..p4; a
one-line change from the reduced entry, which typechecks unchanged at 4).
Still 366 transitions (the branch structure is fixed p1..p5), so the batch
ranges carry over.

| rung                     | batch                            | verdict                                                                                 | picked |
| ------------------------ | -------------------------------- | --------------------------------------------------------------------------------------- | ------ |
| `p4-round4-vc0-t0-9`     | 0:9 (smoke)                      | HOLD                                                                                    | 8      |
| `p4-round4-vc0-t237-252` | album-mutating slice             | HOLD                                                                                    | 13     |
| `p4-round4-vc0-t144-144` | allocator (`WorkerApplySuccess`) | HOLD                                                                                    | 1      |
| `p4-round4-vc0-t0-99`    | full batch                       | HOLD                                                                                    | 78     |
| `p4-round4-vc0-t200-299` | full album-heavy batch           | HOLD (73 picked, ~2.8 h at 40 GB; an earlier attempt's client timeout was ~3 min short) | —      |
| `p4-round4-vc0-t100-199` | full batch                       | HOLD (72 picked, ~3.05 h at 40 GB; an earlier 4 h attempt timed out)                    | —      |

All four batches HOLD at PATHS=4, so the second instance is complete. Peak RSS
on `t100-199` was 10.1 GB (the first campaign rung with a memory curve; the
monitor records RSS but not the phase markers — see the marker note in
`PIPELINE.md`).

The two size-sensitive spots — the album aggregate (the only global state) and
the allocator — hold at PATHS=4, and the environment batch holds. The
album-heavy batch is a cost limit, not a failure. Ledger rows
`p4-round4-vc0-*`; the decoder takes `--model=inductive-proof-p4.qnt` for
these traces (its `itemSize` domain is then `0..10`).
