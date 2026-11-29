---
status: done
type: perf
priority: high
area: backend
---

# Fix A: share one ground-universe evaluation across forall unrolling copies

## Problem

Consecution VC3 (`assetByPath ∈ [PATHS → IDS]`) diverges when the pre-state
contains `intake ∈ SUBSET INTAKE_UNIVERSE` (|U| = 600): unbounded arena
growth, OOM (clean heap OOM at 8g, silent death at 16–28g). Instrumented runs
(port 39717) proved the mechanism: Keramelizer turns the membership into
`∀ a ∈ intake: a ∈ <U-fold>`, `expandExistsOrForall` unrolls 600 copies of
`c_i ∈ <fold>`, each copy re-evaluates the nested `ApaFoldSet` fold into
fresh cells — death at copy ~37, `basicIn` never reached. Cost is
O(|intake| × |U|). Full evidence:
`.plan/upstream/apalache-unbounded-consecution-growth.md`, hotpath logs
`bmcmt-hotpath-completes-ctrl4.log` vs `bmcmt-hotpath.log` (div rung).

## Strategy

Share a single evaluation of binding-independent subexpressions across the
copies of one `expandExistsOrForall` call (fix A from the 2026-11-29
options review). Two worker surveys scope it:
- The rewriter **already memoizes** via `ExprCache` in
  `SymbStateRewriterImpl.rewriteUntilDone`, gated by `ExprGrade`
  (Constant/StateFree/ActionFree only). First question is why it misses
  600 identical fold evaluations (grade? scope? textual difference?).
- Insertion design (if a new memo is needed): per-call map in
  `expandExistsOrForall` (QuantRule.scala:106), consulted from
  `rewriteUntilDone` (SymbStateRewriterImpl.scala:382); key = expression
  alone for subexprs with no free occurrence of the bound var, excluding
  non-deterministic ops (`gen`/`guess`/`skolem`/`expand`/oracle picks);
  skipped duplicate `assertGroundExpr`s are idempotent; nested quantifiers
  need stack discipline with try/finally. Probe API: `arena.cellCount`.

Rejected: C (narrow special-case, whack-a-mole); D (symbolic quantifiers —
E-matching roulette, anti-philosophy); E (model workaround — deferred, not
dropped); F (mitigation only); B (slicing — sound follow-up, bigger project).
No `docs/briefs/` digest: the knowledge is house internals, already captured
in the task file + survey notes, not an external tool.

## Steps

1. **Discriminate the ExprCache miss — DONE 2026-11-29 (worker-beam).**
   Cause: grade. The universe fold `Apalache!ApaFoldSet(LET …)` grades
   `Higher` (`LetInEx` falls through to `Higher` in
   `ExprGradeAnalysis.labelExpr`; `OperEx` joins dominate) and
   `ExprCache.put` only stores Constant/StateFree/ActionFree — 59
   `FOLD-EXPRCACHE: grade=Higher hit=MISS` + 136 `grade=?` (UID-transformed
   subs) + 0 hits on the control. Per-copy growth not quantifiable from
   the control (no intake ⇒ no `∀` ⇒ no unrolling; needs the unbounded
   rung, step 3). Probes in `SymbStateRewriterImpl` (+34/-4); tree dirty.
   Open sub-question for strategy: cache key vs per-copy UID renaming
   (136 `grade=?` lines) — a global grade fix must also survive key
   instability across `IncrementalRenaming` copies.
2. **Minimal fix: 2b SELECTED 2026-11-29 (call-local memo) — IMPLEMENTED,
   awaiting step-3 confirmation (worker-beam).** Diff: +152 across
   `SymbStateRewriter` (trait: push/pop/top + counter), `Auto`
   (delegation), `Impl` (stacks, `isDeterministicEx`,
   `hasFreeOccurrenceEx` with binder tracking, consult-before-`ExprCache`
   + store-after in `rewriteUntilDone`, `MEMO-HIT/MISS` probes),
   `QuantRule` (push/try-finally-pop), `OracleFactory` (+4 counter —
   DEAD code, gate uses static exclusion instead; remove in step 5).
   Build OK (jar 11:45, markers verified), server 39717 restarted on it,
   completes control rc=0 `NoError` (84 s), `tla_bmcmt/test` 1584 green.
   Memo never activated on completes (no unrolling there — expected);
   0 HIT/MISS is consistent, not a failure. Review notes: nested frames
   are per-outer-copy (confinement correct); skipped assertions are
   idempotent duplicates per audit; key = expression object, safe because
   copies share `predEx` under different `Binding`s.
3. **Confirm on the unbounded rung — PARTIAL 2026-11-29 (suspicious
   verdict).** `div2-vc3-unbounded-39717`: NO OOM (RSS peak 5.5 GB vs
   20 GB death before; server alive), check completed in 178 s, BUT
   verdict `state invariant 3 violated` with a decoded post-state
   (`assetByPath = {p1→3,p2→1,p3→2}`) that satisfies `[PATHS→IDS]`.
   Per the subset argument (unbounded pre ⇒ completes pre, completes =
   trusted `NoError` with memo inactive) the query is UNSAT, so this SAT
   is spurious — but WHERE is open: memo sharing vs a pre-existing
   scale bug in the unrolling path that stock never reached (it OOMed
   first). Disentangling run `div120-vc3-39717` (SMALL=0.to(0),
   120-shape universe): `NoError` in 27 s, matching stock. So the
   pathology is scale-dependent. Next: mechanically validate the
   div2 counterexample (all 15 conjuncts on State 0, VC3 on State 1)
   to localize pre-state weakness vs solver-side wrong-SAT.
   Re-run `div2b-vc3-unbounded-39717`: **deterministic** — same model,
   same `violated` verdict, same memo counts (599 HIT / 124 MISS).
   Standalone Python validation of the decoded model
   (`/tmp/opencode/validate.py`, worker): **all 15 State-0 conjuncts
   PASS, VC3 on State 1 PASSes, frame holds** — the decoded execution
   is a non-counterexample, so the SAT is wrong somewhere downstream of
   a valid pre-state. Step back (user): assume patch guilt first.
   Remaining vectors: (1) memo skipped non-duplicate assertions
   (arena-state-dependent rewrites), (2) decoder/model mismatch, (3)
   solver wrong-SAT at the virgin 600 shape. Isolation E1 (z3 replay of
   on-disk SMT), E2 (¬post block diff vs trusted NoError run), E3
   (synthetic polarity probe: genuine-violation spec must be FOUND,
   tautology must hold) — dispatched 2026-11-29; E4 (300-shape) held in
   reserve.
   Forensics triage 2026-11-29: first forensics report REJECTED in
   part — it analyzed the wrong outdir (proof-lane servers started
   06-12-39 share the lane probe dir; our div2/div2b artifacts are at
   the worktree-local `_apalache-out/server/2026-11-29T11-45-54_*`,
   port 39717). Its Keramelizer ordering fact STANDS (verified:
   `transformAssignments` before `transformSets`, primed rule at
   Keramelizer.scala:214), but the proposed encoding-bug explanation
   is refuted by the completes control (same VC3 shape, same negation
   path, trusted NoError). Refined suspects: decoder/model mismatch
   (prime), memo-skipped pre-state assertions, solver wrong-SAT.
   Redirected forensics (correct artifacts + oopsla19 cross-encoding
   run E5) dispatched; synthetic-polarity worker still running.
   Forensics round 2 (2026-11-29): E1 decoder CONSISTENT
   (violation.tla/json agree with CLI log cell-for-cell; intake blocks
   byte-identical State0/State1) — decoder exonerated. E2: SMT logging
   stubbed in all past runs, no artifact diff possible. E5:
   oopsla19 reproduces the SAME spurious violation with the SAME model
   — encoding-independent ⇒ not an arrays-lowering bug; the ¬post shape
   is identical between completes (trusted UNSAT) and unbounded
   (spurious SAT), so the delta is the pre-state intake conjunct
   encoding — where the memo acted. E6 dispatched (re-run with SMT
   debug enabled + standalone z3 replay of the final check-sat + E4
   300-shape probe) to settle memo-skipped-assertions vs solver
   wrong-SAT with actual bytes.
   E6 verdict (2026-11-29): z3 agrees SAT on the captured 194 MB
   formula — solver wrong-SAT (c) ruled out; the FORMULA admits the
   model. E4: memo'd 300-shape (stock holds-zone) also spurious
   violates — patch convicted at sub-600 scale. E6's claimed smoking
   gun (`(assert (= $C$6 (and $C$7 true)))` chain = pre-state
   collapsed to true) is NOT yet accepted as vacuity proof —
   `and(X, true) = X` is a benign simplification unless the innermost
   chain is all-true; verification + conditional fix dispatched (E7):
   walk the $C$-chain, check z3's own model's assetByPath, then
   restrict the memo to compound set-construction cells only (no
   boolean/predicate results — the context-sensitive class), rebuild,
   rerun 600 + control. Fix-verdict matrix: 600 NoError =
   convicted+fixed; still violated = aliasing theory wrong, residue
   pre-existing in the unrolling path.
   E7 VERDICT (2026-11-29): convicted + FIXED. Step A: all 14 conjunct
   levels collapse to `(and … true)`, innermost `(and true true)` — the
   pre-state invariant was vacuous in the captured formula; z3's own
   model has post TRUE (correct ¬post unsatisfiable for it) — aliasing
   confirmed at SMT level. Step B fix: memo restricted to compound
   set/function construction cells (BoolT1 results never shared);
   verification: 600-shape `No violation found` in 321.8 s (first
   completion ever), completes control 77 s NoError. Note: jar name
   came out 0.63.1-SNAPSHOT (version derivation under check).
   Closeout dispatched: tla-bmcmt regression, probe strip + dead
   OracleFactory counter removal, clean diff vs 6956fcf,
   .unreleased entry.
   Polarity-probe worker converges independently (2026-11-29): z3
   replay of the debug capture says SAT on all checks — formula-level
   weakness, not solver wrongness. Mechanism candidate: memo-hit path
   returns before `doRecursive`, skipping `FoldSetRule`'s
   `IncrementalRenaming` side effects — the shared cell lacks the
   renaming/assertion bookkeeping later copies' context needs. E3a/E3b
   probe inconclusive (violation spec constant-folded away on BOTH
   builds — spec design flaw, not evidence). E7's restricted-memo run
   decides: pass = boolean-result sharing was the culprit; fail =
   renaming-skip also affects set-cell sharing → renaming-aware fix or
   revert (fallback per this report).
4. **Regression.** Scope: existing `tla-bmcmt` tests covering
   quantifiers/folds (worker to name the suites) + completes control.
   Done: green. Out: full `sbt test`, other modules.
5. **Upstream shaping.** Strip all DEBUG probes, review clean diff,
   `.unreleased/` entry per repo convention, task-file update. Done:
   reviewable diff presented. Out: filing the PR (user call).

Process (binding): after every `sbt assembly`, verify the root fat jar
exists and contains the expected markers via exact-path
`unzip -p … <path> | strings` (glob patterns silently match nothing;
the root task sometimes skips re-emit when `tla-bmcmt` recompiles — a
no-change re-run forces it). One concern per commit. Proof-lane ports
(35539, 48645, 48305, 52516) untouched; all work on 39717.
RELOCATION 2026-11-29: the apalache checkout moved from
`apalache-fix/apalache/` to `/home/codesam/worktrees/apalache-mc/`
(by unknown hand — worker deviation or user move). All apalache paths
in this file now resolve under that worktree; builds run there.

## Step 2 completion (2026-11-29)

Implemented call-local memo in `QuantRule.expandExistsOrForall` (push/pop around unrolling) consulted from
`SymbStateRewriterImpl.rewriteUntilDone`: key = expression alone, eligible only when a quantifier expansion is
active, the expression is statically deterministic (no gen/guess/skolem/expand/choose), and has no free occurrence
of the bound variable. OracleFactory calls tracked (counter retained). Probes: MEMO-HIT/MEMO-MISS lines in
bmcmt-hotpath.log for ApaFoldSet-containing expressions. Build verified: jar contains markers. Control run
`step2-completes`: rc=0 `No violation found`. tla_bmcmt: 1584 tests pass. Completes control has no quantifier
unrolling (0 FORALL-EXPAND / 0 COPY-REWRITE / 0 MEMO-HIT / 0 MEMO-MISS); sharing activates only in the unbounded
rung (step 3).

## Open decisions (interviewed 2026-11-29)

- D1: local fix first; upstream PR later (diff need not be upstream-shaped yet,
  but keep it minimal anyway; probes stay until confirmation, then strip).
- D2: regression = `tla-bmcmt` module tests during development; full `sbt test`
  later for final confirmation.
- D3: step 1 reports back; strategy (grade fix vs call-local memo) selected
  after the miss cause is known.

- D1: Goal — upstream PR to apalache-mc, or local patch only?
  (Determines how upstream-shaped the diff and the `.unreleased` entry
  must be.)
- D2: Regression scope — `tla-bmcmt` module tests, or broader?
  (Full `sbt test` is heavy; module scope is the default proposal.)
- D3: If step 1 yields a grade-only fix (2a), implement immediately, or
  report back first? (Default: implement — it stays inside step 2's
  done-criteria either way.)

## Refactor plan (post-CI, user-directed 2026-11-29)

Create `fix/share-ground-set-constructions` from the upstream base
`78b8e72c9` (NOT fork main), carrying only the net fix:
`QuantRule`/`SymbStateRewriter`/`SymbStateRewriterAuto`/
`SymbStateRewriterImpl` + `.unreleased` entry; verify the other five
touched files are net-zero vs upstream (probe-residue check). Push the
branch to the fork. Fork main keeps the full integration history.
STANDING RULE: fork-only — no writes (push/PR/issue) against
apalache-mc/apalache without explicit user instruction.

## Outcome (2026-11-29)

CI on fork main `8a4f41ec6`: all 15 jobs green (unit x2 OSes,
integration arrays/oopsla19 x z3/cvc5, docker, format, packages) —
D2 final confirmation satisfied by CI itself. deploy/Auto-update
skipped via guards (`7c4cf28b3`). Clean fix branch
`fix/share-ground-set-constructions` (`384f3978e`) cut from upstream
base `78b8e72c9`: 5 files + .unreleased, 200 insertions / 36
deletions, probe-free (residue grep clean; one orphaned probe comment
caught and removed during the refactor). Pushed to the fork. PR filing
against apalache-mc/apalache = user's call (standing fork-only rule).

User repo restructure 2026-11-29: fork main force-pushed to track
upstream (78b8e72c9); old main+history moved to a backup branch;
deploy/auto-update disabled via GitHub repo settings (the workflow
guards became moot on main but remain in history). PR #1 opened on the
FORK (base main, head fix/share-ground-set-constructions) — CI watch
in flight. Fork-only rule unchanged; no upstream writes.

PR #1 CI (2026-11-29): all 15 checks pass on the PR head
(run 46271721891), PR mergeable. Task complete: fix built, verified
(600-shape NoError, 1604 module tests, full CI x2 runs), clean branch
+ fork PR delivered. No upstream writes performed.

## Regression (parallel thread, 2026-11-29, `vc3-fix-validation/report.md`)

De-confounded A/B (base 78b8e72c9 vs fix 384f3978e, `sbt
apalacheCurrentPackage`, arrays, -Xmx24g, identical configs): fix
HOLDS on minimal repro (326 s) and real-model VC3 (891 s); detection
intact on known-violating batch (same counterexample as stock);
0.62.4 backport passes minimal repro. BUT the fix breaks server-side
translation of the real model's transition batches (vc0 t100-199,
first batch whose transitions update intake):
`Operator application argument types ((Set({metadata…}), Int) =>
Set(Int)) do not unify with ((Set(Int), Int) => Set(Int))` in
`__QUINT_LAMBDA15$42($C$134575, $C$19)`. Base translates + detects the
known (model-side, since fixed) counterexample. Backport reproduces →
in the fix commit itself.

Prime suspect (verified statically 2026-11-29): the memo key lacks a
typeTag check. Scala case-class `==` ignores the implicit second
parameter list, so `OperEx`/`NameEx` equality IGNORES `typeTag` —
structurally identical subexpressions with different inferred types
collide in the memo. House precedent: `ExprCache` consult explicitly
compares `eg._1.typeTag == state.ex.typeTag`
(SymbStateRewriterImpl.scala:543); our memo does not, on consult or
store. A shared fold/accumulator cell of one set-element type returned
where another was expected matches the `do not unify` signature
exactly. NOTE: report also references upstream apalache#3509 as
filed — that filing came from the parallel thread, outside this
lane's fork-only rule; confirm awareness, nothing to undo.

Tag-guard fix verified + pushed 2026-11-29 (`35c1455c9` on
fix/share-ground-set-constructions, PR #1 updated — CI re-running):
real-model vc0-t100-199 translates cleanly and detects the KNOWN
model bug (album metadata row sidecar=1/itemCount=3/itemSize=6,
same signature as base; different witness key = solver
nondeterminism, expected); completes control NoError (78 s);
tla_bmcmt 1604/1604 green. Memo key is now (expression, type tag),
mirroring ExprCache's explicit tag comparison. Residual: minimal
quint repro still doesn't trigger the regression (parked); fix/ci-tests
CI-test work (strict gate + mdx regression spec) still queued behind
the rebase instruction.

Unit tests committed 2026-11-29 (`454a90091`,
TestSymbStateRewriterQuantMemo: tautology + violation + 2 guard
tests, wired into all three TestRewriterWith* classes; 1616 green).
Limitation recorded in the commit: guard reverts do not flip these
unit tests (historical failures needed full-check shape); guards are
verified at rung level instead. Differential oracle battery
(small-stock ground truth vs fixed-full) in flight on 39721/39722;
full-dimension bad-condition counterparts next.

Differential oracle matrix (user-directed 2026-11-29): small-stock as
ground truth, fixed-full must agree. Variants in
utils/quint/upstream-repro/ (module repro_unbounded unless noted):
good-small=120 (holds), bad-init/step/intake (target/intake violations),
bad-other (step breaks dupeIndex only; full-check must fail while
VC3-filtered must pass — filter semantics), bad-shape (missing record
fields → client-side type error), tiny (PATHS x G = 1x0, 5 shapes,
degenerate edge), full ports bad-init/step/intake (600-shape).
F (tag-collision quint repro) deferred: earlier guess-shape didn't
trigger; replacing with an instrumented tag-divergence probe on the
fix build (log same-structure-different-tag pairs during the vc0
rung that now translates), then deriving the minimal repro from the
actual colliding class. Fix/ci-tests branch work queued behind the
rebase instruction; oracle battery running on stock 39722.

Oracle correction 2026-11-29: stock-small says NoError on
bad-init AND bad-intake under cfg-vc3.json — as it must. The filter
(`invariantFilter 1->state(3)`, `transitionFilter (0->.*|1->(0))`)
selects step-1 consecution only: check [1/3] (init) is vacuous under
the filter, and check [2/3]'s pre-state is the invariant itself, so
init-ACTION mutations are invisible by construction. Bad-init/intake
can only fail the UNFILTERED init check (cfg-full.json). Consequence
for the matrix: every bad condition must be paired with a config whose
check can see it — init-mutations x cfg-full ([1/3] must fail),
step-mutations x cfg-vc3 ([2/3] must fail). bad-step still running;
expected violation. Also confirms the task file's filter semantics
empirically and explains why the campaign needs both rung kinds.
Side datum: stock-small ~460 s vs fixed-small ~84 s on the same
120-shape — the memo's speedup is visible even below the OOM cliff.

Numbering correction 2026-11-29 (empirical, supersedes all "VC3 =
file conjunct 3" language): the server/filter index is into VCGen's
notInvs order, NOT file order. bad-step (breaks file-3 assetByPath)
violates unfiltered as "state invariant 8" while `1->state(3)` holds —
so file-3 ⟺ server/filter-8 for the repro family (VCGen permutation,
stable per spec; completes' 14-conjunct Domains may map differently).
div3-vc3-state8 (TRUE VC3: 600-shape, state(8), tag-guard build):
**No violation found in 189 s** — assetByPath consecution genuinely
verified for the first time (pre-state is full Domains: 189 s proves
the intake unrolling ran, so the memo path is exercised at full
scale). All prior state(3) "VC3" verdicts (div2 spurious, E7 322 s
NoError, parallel-thread holds, backport check) concerned a different
conjunct (timing + hotpath point at the intake conjunct, file-11);
the OOM mechanism, aliasing conviction, and tag guard are unaffected
— none depended on which conjunct the filter named. div3b (bad-step
full + state(8), detection at scale) in flight.

VCGen index mapping, repro family (empirical, fixed build 2026-11-29 —
server/filter numbers index VCGen's notInvs, NOT file order):
file-3 assetByPath ⟺ 8 (bad-step violates "8" unfiltered + filtered);
file-11 intake ⟺ 3 (bad-intake breaks init, "State 0 invariant 3
violated"); file-5 dupeIndex ⟺ 10 (bad-other breaks post, "State 1
invariant 10 violated"). Hence every state(3)-filtered "VC3" rung in
this investigation (div2, E7-322s, parallel-thread holds, backport
check) actually exercised the INTAKE conjunct — the OOM mechanism,
aliasing conviction, and tag guard are unaffected (none depended on
which conjunct), but "assetByPath verified" claims before div3 are
void; div3 (state(8)) is the first genuine assetByPath consecution
verification. Filtered runs only encode the selected post-conjunct
(8.7 s state(8) violation vs 460 s unfiltered), so the matrix stays
cheap; pre-state is always full Domains (div3's 189 s proves the
intake unrolling ran under the state(8) filter).

Battery D (fixed-full init checks) 2026-11-29: bad-init-full →
"State 0: invariant 8 violated" (assetByPath, file-3); bad-intake-full
→ "State 0: invariant 3 violated" (intake, file-11). Both the right
conjuncts through the calibrated mapping, at full dimension, on the
tag-guard build. Agreement matrix complete except stock-small (C in
flight).

Agreement matrix COMPLETE 2026-11-29 (stock 39722 vs fixed 39721,
same spec + same config per cell — unanimous, including violated
invariant numbers):
good/small: holds|holds; bad-step/small+state8: viol-8 (9 s)|viol-8;
bad-init/small+full: viol-8@[1/3]|viol-8@[1/3]; bad-intake/small+full:
viol-3@[1/3]|viol-3@[1/3]; bad-other/small+full: viol-10|viol-10
(457 s stock vs 24 s fixed — memo speedup visible); tiny: holds|holds.
Full dimension, fixed: good holds 189 s state(8) (div3, first genuine
assetByPath consecution verification); bad-step violates "8" 88 s
(div3b, 99-model); bad-init/intake violate [1/3] (30 s/49 s, right
conjuncts). Stock-full init violations match (139 s/162 s); stock
cannot run consecution (the original OOM). Fix validated end to end;
remaining: fix/ci-tests content (strict gate + mdx spec), PR push, CI
wiring, upstream filing — all explicitly deferred.

Unit tests, final round 2026-11-29 (committed baf5e414c): replaced the
unproven guard tests with a differential suite (shared-vs-fresh fold
equality both directions; shared-vs-enumSet; downstream membership on
both cells) plus testMemoDistinguishesTypes — two ==-equal emptySet
exprs with different tags must rewrite to correctly-typed distinct
cells, PROVEN discriminating (tag-blind key fails all three suites
with CellTFrom(Set(Int)) != CellTFrom(Set(Str)); tag-keyed passes).
Full suite 1622 green. Bool-sharing restriction stays rung-verified
(no unit-scale reproduction exists by construction). fix/ci-tests
content + rebase + PR update + upstream filing remain parked per
user instruction; 39721/39722 servers left running.
