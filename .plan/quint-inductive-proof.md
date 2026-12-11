---
status: in-progress
type: feature
priority: medium
area: testing
---

# Inductive proof of the convergence claim

## 1. The claim

With the assumptions below there is a state predicate `I` such that

1. `initCompletion => I` (initiation),
2. `I /\ stepCompletion => I'` (consecution, Apalache
   `--inductive-invariant`),
3. `I => CompletionInvariant` (goal implication, asserted at quiescence:
   `phase == 2 and scannedRoots == ROOTS and Quiescent`).

The proof is a **safety invariant**, not a liveness proof; no fairness premise
is asserted. `stepCompletion` (`merged.qnt`, `@step-universe`) is the full
phase machine: phase-0 environment + pipeline, phase-1 drain with one
budgeted fault, phase-2 tracked `CompleteScan` per root.

Assumptions (the model's `@assumes` set): ASS-1 (held), ASS-3 (held), ASS-4
(unverified), ASS-5 (held), ASS-6 (partial), ASS-7 (partial); SCOPE-2, 6,
13, 17, 18. Reconcile with `assumptions.json` / `scope.json` when quoting.

Non-claims: liveness/fairness; G2 bounded convergence; atomicity; the
model↔code link. Generalising beyond the completed rung is an **open
direction**, not a settled non-claim — see §5.

No-touch rule: `Converged`, `AspectsAligned`, `CompletionInvariant` in
`merged.qnt` are untouchable (exceptions: a model finding that breaks the
model's own scope or fidelity, landed in `merged.qnt` first with the suite
re-verified). The triple proves a property of `inductive-core.qnt`, not of
the backend.

## 2. Current position

The reduced-instance proof is **complete**, and the record around it is
consistent.

- **Proof.** Round2b, Round3 (Round2b base) and Round4 are each inductive
  over all four transition batches; `Round4 => CompletionInvariant` holds;
  the saturation witness passes.
- **Coverage** is machine-grounded: `tools/transition-map.tsv` maps all 366
  transition indices to branches, the four batches partition `0..365`, and
  the map is validated against the rung logs (`transition-map-check.py`).
- **Catalog** reconciled: SCOPE-17 wired, SCOPE-18 defined, ASS-6
  reclassified `partial`, and the proof's instance recorded in SCOPE-2.
- **Withdrawn claim.** The "fold-skolem / spurious SAT" checker defect is
  withdrawn: no Apalache soundness bug. Every reproduced verdict is a
  fold-value or model gap, and the F1 "spurious SAT" was an
  invariant-semantics mis-read. The 12-05 rung's mechanism was reproduced
  (its album fold builds one arbitrary `itemSize`). B5 stays as the album
  `itemSize`-universe fix plus the cleaner map-built encoding — not a
  checker workaround, and there is no fork fix-stream.
- **Gates green.** `just quint check` (15 scopes), `just quint test` 70/70,
  audit 42/42, typecheck ×3, differential 2000/2000, plan-lint.

**Scope of the claim (2026-12-10).** What is proven is **quiescent
consistency** — a safety property: _if_ the pipeline is settled and a scan
has completed, every path has one correct row, no ghosts, nothing queued.
The "eventual" half is **liveness** and is not modelled: fairness is delegated
to the two scan triggers (ASS-6 quiescence, ASS-7 backstop), and G2 (bounded
convergence) is a test. The proof is also instance-bounded (PATHS=3,
spot-checked at 4) and is about `inductive-core.qnt`, not the backend.

**Decision (2026-12-10): baseline path.** Land the proven model as the
reference/baseline: finish the PATHS=4 coverage, write the baseline runbook,
and record the claim with its qualifiers. Liveness and the general instance
are separate scoping decisions, not part of this lane.

## 3. Roadmap: what was done

**Model corrections** (each differential-gated): F2 floor clamp, F3 delta
source, F4 bounds, F5 trash gate, SCOPE-17' allocation guard, B4 kind-split
payload maps, B5 map-built value domains + the album `itemSize` universe
`0..2*(PATHS+1)`.

**Ladder** (one group per round; the proof invariant is Round4):

| round    | content                                         | status                                   |
| -------- | ----------------------------------------------- | ---------------------------------------- |
| TypeOK   | the 13 `Domains` conjuncts over all transitions | settled                                  |
| Round 1  | KeyCoherent (VC 16–19)                          | settled                                  |
| Round 2b | reachability + album coherence                  | inductive, 4/4 batches                   |
| Round 3  | Round2b + guard support                         | inductive, 4/4 batches                   |
| Round 4  | + intake/phase + goal conjuncts                 | inductive, 4/4 batches; implies the goal |

**Withdrawals and reconciliation (2026-12-09).** The fold-skolem claim was
withdrawn and removed from this plan, the model comment, the decoder and the
fork bundle; the decoder's album domain is now explicit (`--itemsize`);
history was reconciled so each commit is single-thread; the last
un-reproduced verdict (the 12-05 rung) was adjudicated.

## 4. Representation and check protocol

Total-map encoding: every state variable is total over constant finite key
sets with finite value sets (`inductive-core.qnt`; entry
`inductive-proof.qnt`; reduced instance PATHS p1..p3, HASHES 0..1,
SMALL 0..2). Standing gates after every model change: the differential
(2000 paired traces) and `tools/audit.py` (42).

Rung protocol: `tools/run-rung.sh` (one rung = one fresh server, generated
config, one ledger row in `tools/runs.tsv`); `--init initCompletion --step
stepCompletion --invariant I --inductive-invariant I --max-steps 2`;
per-conjunct consecution via `search.invariantFilter` (the VC map is data in
`tools/PIPELINE.md`, verified). `partitioned-typeok.sh` and the fixture
self-tests are loops over that runner; `apalache-server.sh` is
lifecycle-only. No verdict is recorded outside the ledger.

Trust rule: holds (genuine UNSAT completions) are evidence; violation
verdicts are leads until decoded against the conjunct by name. The album
`itemSize` domain is not recoverable from a trace, so `decode-itf.py`
defaults to the current model's closure and takes `--itemsize=LO..HI` for a
trace from any other spec; the domain in force is printed with every table.

Lane policy: stock 0.62.4 + `oopsla19`; one solver at a time; 40 GB envelope;
`campaign-status.sh` before touching the shared lane.

## 5. Next steps and directions

**The open question is the evidence, not the instance size.** Round4 was
synthesised and checked at exactly one instance (PATHS=3); every inductive
rung in the ledger is 3-path, and nothing machine-checked or written connects
that instance to the general claim. Mechanically the work is sound
(k-induction, machine-grounded coverage, differential, honest withdrawal);
what is missing is the step from "holds at N=3" to "holds". G1 is stated
generally, so this is a decision gate: **(a)** accept the instance-bounded
result and record the boundary, or **(b)** generalise.

**Directions.** The instance bound is expressive, not behavioural — nothing
in the model needs 5 paths, and every interaction type (guard outcomes, phase
machine, two roots, subtree move, duplicate paths, IDS exhaustion) is
exhibited at 3.

| direction                                                                                                                                                         | what it buys                                                                                                                 | cost / risk                                                                                                                                                      |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **B. second instance** — re-run Round4 at PATHS=4 (canonical 5 likely infeasible)                                                                                 | direct evidence the induction is size-robust; exercises the album aggregate (the only global state) at a larger member count | ~half a day of solver time, if a feasible instance exists                                                                                                        |
| **A. small-model argument** — formalise SCOPE-2's `why_safe`: every conjunct quantifies over 1–2 paths and every action names ≤2, so a violation projects onto ≤3 | turns the reduced instance into a principled reduction instead of a caveat                                                   | drafted: `utils/quint/inductive/SMALL-MODEL-ARGUMENT.md` (role completeness + per-path locality + self-maintaining counts; the count-dependence limit is stated) |
| **C. set-of-records re-encoding** — replace the total maps with `Set[Record]` + field-wise domains (the intake pattern); removes the enumerated value domains     | eliminates the caveat rather than justifying it                                                                              | the parked plan's option A (~3–5 weeks); probe lookup-by-path under the assignment analysis first                                                                |
| **D. deductive proof** (Dafny/Why3/TLAPS/Isabelle) of `Inv(s) /\ s->t => Inv(t)`                                                                                  | a general, unbounded result                                                                                                  | weeks–months; a full re-encoding                                                                                                                                 |
| **E. assume–guarantee** (parked plan B)                                                                                                                           | verified local claims for sweep / crash / intake                                                                             | days per component; not G1 by itself                                                                                                                             |
| **F. symmetry reduction**                                                                                                                                         | cheaper runs                                                                                                                 | cost only; not a generalisation                                                                                                                                  |

**Recommendation: B then A.** B is the one thing never tested, and it is a
solver run rather than a writing task; it exercises the album aggregate at a
different member count — the most plausible place for a size-dependent gap.
If B passes, A is safe to write ("validated at 3 and 4, and the conjuncts are
local, so…"). Take C if the caveat should be removed rather than justified;
D only if G1 must be a machine-checked general theorem.

**B result (2026-12-09/10).** Round4 re-run at PATHS=4 (tracked entry
`inductive-proof-p4.qnt`, one-line change; still 366 transitions, same branch
structure): the album-mutating slice `237:252` HOLDs (13 picked), the
allocator `144` HOLDs, and **all four batches HOLD** — `0:99` (78 picked),
`100:199` (~3.05 h), `200:299` (~2.8 h, 73 picked) and `300:365`. So both
size-sensitive spots (the album aggregate and the allocator) and all four
batches are size-robust. Rungs in `tools/runs.tsv` (`p4-round4-vc0-*`).

**A drafted (2026-12-09):** `utils/quint/inductive/SMALL-MODEL-ARGUMENT.md` —
role completeness at 3 paths, per-path locality of the conjuncts, and the
count/sum conjuncts as self-maintaining; it states the limit (the counts are
instance-dependent, which is why B carries the weight) and that a
machine-checked general claim still needs C or D.

**Independent follow-ups** (not gated on that decision):

- A2 — ASS-7: the backstop's cadence and user-enabling are untested.
- A3 — ASS-4: derived-store disjointness is unverified.
- Tooling — `ForceModify` guard ordering (unblocks `quint run` at PATHS≠5);
  ledger scratch-blob persistence.
- Low — operations-catalog gating; the `no-backing` exemptions; lint.

**Housekeeping:** this plan's status; the upstream notification draft; the
retraction's fold-built `has` bloat (performance, non-soundness).

## 6. Baseline delivery (map)

The deliverable is a **proven reference model of quiescent convergence**, the
tooling to re-verify it, and the documentation of its scope and premises. It
lands on the main branch as the regression baseline for the pipeline model.

### 6.1 Key assets

| asset                                                                         | what it is                              | role              |
| ----------------------------------------------------------------------------- | --------------------------------------- | ----------------- |
| `utils/quint/inductive/inductive-core.qnt`                                    | the pipeline model, total-map encoding  | model under proof |
| `utils/quint/inductive/inductive-proof.qnt`                                   | reduced-instance entry (PATHS=3)        | proof entry       |
| `utils/quint/inductive/inductive-proof-p4.qnt`                                | PATHS=4 entry (direction B)             | second instance   |
| Round1–Round4 in the entry                                                    | the invariant and the goal implication  | the proven claim  |
| `utils/quint/inductive/SMALL-MODEL-ARGUMENT.md`                               | the instance justification              | background        |
| `utils/quint/inductive/tools/run-rung.sh`, `runs.tsv`                         | rung protocol + ledger                  | operation         |
| `utils/quint/inductive/tools/decode-itf.py`                                   | trace decoder (`--itemsize`, `--model`) | operation         |
| `utils/quint/inductive/tools/transition-map.*`                                | coverage map, regenerator, checker      | operation         |
| `utils/quint/inductive/tools/PIPELINE.md`                                     | protocol + verdict taxonomy             | operation         |
| `utils/quint/inductive/tools/audit.py`, `b5-set-equality.qnt`                 | model gates                             | operation         |
| `utils/quint/inductive/tools/witnesses/`                                      | counterexamples and genuine traces      | evidence          |
| `utils/quint/inductive/tools/findings.md`                                     | findings record                         | learnings         |
| `utils/quint/pipeline/{assumptions,scope,goals,requirements,operations}.json` | premise catalogs                        | assumptions       |
| `docs/eventual-consistency.md`                                                | generated pipeline doc                  | background        |

### 6.2 Documentation shape — three kinds; the plan is not documentation

- **Operation** — the runbook: how to run the proof (runner, batches, env,
  expected runtimes, gates), what a model change must re-check, how to read
  the ledger and the decoder. Primary: `tools/PIPELINE.md` plus a new
  `utils/quint/inductive/BASELINE.md`.
- **Background** — the model, the invariant, the proof chain, the small-model
  argument, and the premise catalogs. Primary:
  `SMALL-MODEL-ARGUMENT.md`, `docs/eventual-consistency.md`, the catalogs.
- **Learnings** — the findings and withdrawals: F1–F5, B4/B5, the fold-skolem
  withdrawal and the decoder lesson, the instance/cost limits. Primary:
  `tools/findings.md` and the fork bundle.

`.plan/` stays a scratchpad (the lane's WIP record), not user-facing
documentation.

### 6.3 Assumptions that land with it

The claim is conditional on ASS-1/3/4/5/6/7 and SCOPE-2/6/13/17/18. The
catalogs land as the machine-readable premises; the runbook states the claim
with its qualifiers (quiescent, instance-bounded, model-not-backend).

### 6.4 Merge

Merge gate: `just quint check` + `just quint test` (70 runs) + audit 42/42 +
the differential. The proof rungs are evidence, not a merge gate (hours per
full set); the runbook names which rungs to re-run when the model changes.

## 7. Open / unsettled (pointers)

- §5's decision — the only item with real blast radius.
- ASS-7 cadence; ASS-4 disjointness.
- `just quint lint` (prettier on `findings.md`) — not a merge gate.
- `.plan/upstream/quint-proof-direction-notification.md` — draft, unsent.
- Apalache fold-built `has` bloat — perf/canonicalisation, not soundness.

## 8. Layout, gates, shared state

`utils/quint/inductive/`: `inductive-core.qnt`, `inductive-proof.qnt`,
`tools/` (`run-rung.sh`, `runs.tsv`, `decode-itf.py`, `PIPELINE.md`,
`transition-map.tsv` + `transition-map.py` + `transition-map-check.py`,
`apalache-server.sh`, `campaign-status.sh`, `audit.py`,
`b5-set-equality.qnt`), configs under `$HOME/.cache/apalache-lane/`. The
lane is shared across worktrees. Upstream reproducers live on
`quint/upstream-repro`; foreign repos are read-only, findings go to our fork.
Merge gate: `just quint check/test` + the 70-run suite.

## 9. Test points

Initiation PASS + consecution PASS (genuine-holds lines in the server log)
per round; then implication PASS; then the saturation witness. A timeout,
connection drop, OOM, or missing server-log line is never a verdict — record
it as resource data and re-plan the rung.
