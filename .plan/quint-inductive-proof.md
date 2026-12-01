---
status: open
type: feature
priority: medium
area: testing
---

---

> PARKED 2026-12-01. This branch is the exploration record: model fidelity
> work, the TypeOK grid campaign, the fix validation battery, and the
> Round-2 exploratory rungs including voided/superseded verdicts. No
> further rungs will be launched here. The clean direction continues on
> branch `quint/inductive-proof-round2` (worktree
> `../quint-inductive-proof-round2`), whose plan carries forward only the
> settled base (fidelity fixes, TypeOK disposition, fix adoption, the two
> genuine findings as open problems) plus the corrected forward protocol.
> Shared lane state (`$HOME/.cache/apalache-lane`, `/tmp/opencode`
> markers) belongs to whichever session holds the solo-solver token —
> check `campaign-status.sh` before touching servers.

# Inductive proof of the convergence claim

## Notes

Execution-ready plan for an inductive proof of `CompletionInvariant` on the
`quint/longcat` track (HEAD `a9df08b0`). Audience: an engineer (human or AI)
executing without deep Quint/Apalache experience. Every step has an exact
command and a binary pass/fail/stop criterion. If a criterion is not met,
stop and report — do not improvise.

Parent records: `.plan/quint-proof-lane-longcat.md` (shape track, §5
composition, Learnings, Status) and `.plan/quint-proof-lane.md` (exploration
5 inductive spike, measurement summary). Model:
`utils/quint/pipeline/merged.qnt` (`pipeline_merged`). Shape artifacts:
`utils/quint/proof/proof.qnt`. Scope/goals:
`utils/quint/pipeline/scope.json`, `goals.json`.

## 1. Claim and non-claims

### Exact theorem

On the reduced instance (PATHS `p1..p3`, `SECOND_ROOT_PATHS = {"p3"}`,
`HASHES = 0..1`, `SMALL = 0..1`, `SUBTREE_PAIRS = [{src: "p1", dst: "p3"}]`),
with the assumptions below, there exists a state predicate `I` such that:

1. `initCompletion => I` (initiation),
2. `I /\ stepCompletion => I'` (consecution, Apalache `--inductive-invariant`),
3. `I => (phase == 2 and scannedRoots == ROOTS and Quiescent implies Converged and AspectsAligned)` (goal implication, i.e. `I => CompletionInvariant`).

`stepCompletion` (`merged.qnt`, `@step-universe` list) is the full phase
machine: phase-0 environment + pipeline actions, phase-1 drain with the
budgeted fault (`faults < 1`, reboot to phase 0), phase-2 tracked
`CompleteScan` per root. The phase machine and the ASS-7 scan trigger are the
mechanism; the proof is a **safety invariant**, not a liveness proof. No
fairness premise is asserted anywhere.

### Assumption list (statuses per registry; reconciled in A5, §4.0)

- ASS-3 (filesystem first; registry: `held`), ASS-6 (settled-state safety;
  registry: `open`, no gate test — stays `open`), ASS-7 (backstop scan
  trigger runs; registry: `partial` since A5 — mechanism/config gate-tested
  via REQ-6/REQ-14, user-enabling step ungate-tested).
- SCOPE-2 (finite bounds), SCOPE-6 (crashes between completed durable
  writes), SCOPE-13 (nondeterministic scheduling; phases encode the
  observation premise). New entries created by this plan: SCOPE-17
  (smallest-free-id quotient, §2.1), SCOPE-18 (generation-token soundness,
  §2.3).
- A5 (§4.0) reconciles this list with `assumptions.json`: statuses are
  updated where gate evidence exists, otherwise carried verbatim. The
  quoted claim (§6) states each ASS status exactly as the registry has it
  at claim time — the plan must not say "settled" where the registry
  disagrees.

### Explicit non-claims

- Liveness/fairness (the triggers run; the scan completes). Out.
- G2 bounded convergence (needs a ranking argument; separate claim). Out.
- Atomicity/partial writes (SCOPE-6 lifting; REQ-13 verifies the code). Out.
- Model↔code link. **Non-goal of this plan**: no code mapping, no
  refinement claim against `backend/`, no traceability edits.
- Any instance larger than the completed rung. If the inductive checks pass
  at reduced bounds, re-running them at canonical bounds is a recorded
  follow-up rung, not part of the quoted claim.

### No-touch rule

`Converged`, `AspectsAligned`, `CompletionInvariant` in `merged.qnt` are
untouchable. All redesign work happens in the new files under
`utils/quint/inductive/` (§7); no edits to `utils/quint/pipeline/` during
Phases 1–4. The exception is a model finding that breaks the model's own
declared scope or fidelity (the album-row disposition A3, the
`ForceModify` value-domain fix): such a fix lands in `merged.qnt` first
(own commit, suite re-verified), the core is re-copied and the slice
scripts re-run, and the fix never touches the three untouchable
predicates.

### Result chain

The triple proves a property of `inductive-core.qnt`, not of the backend.
The chain to code is: core ≈ merged (generated rewrite + 70-run equality +
the §4.5 differential) and merged ↔ code (the existing traceability and REQ
gates; the MBT lane is a separate plan). The quotable claim (§6) states
this chain; the model↔code link itself stays out of scope (non-claim
above).

## 2. Representation redesign (prerequisite, blocks everything)

The 2026-11-19 spike (`0b7de1ff`, `.plan/quint-proof-lane.md` exploration 5)
showed Apalache's inductive check rejects the model: 8 of 16 state vars have
no domain expression. Apalache accepts maps only as **total maps over a
constant finite key set with a finite value set**. The redesign makes every
var total over constant finite sets. The new model file is a copy of
`merged.qnt` rewritten table by table (see §7 for paths).

### 2.1 Target representation (exact)

Constants (same names/values as the reduced instance): `PATHS`, `ROOTS`,
`HASHES`, `SMALL`, plus `IDS = 0.to(PATHS.size() + 1)` and epoch bound `G`
(derived from the A6 probe, §2.3; the raise rule allows exactly one bump).

| Var               | Now (unencodable)                     | Redesign (total, finite)                                                                                                                                                                                                                                                                                                                                     |
| ----------------- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `files`           | total map, no domain expr             | total map `PATHS -> FileState`; add domain conjunct `files.keys() == PATHS` first in `I` (§3). Record fields already finite (`assetHash` in `HASHES`, rest in `SMALL`).                                                                                                                                                                                      |
| `generations`     | `str -> int`, unbounded               | total map `PATHS -> 0..G`; every `+ 1` bump becomes `satSucc` (§2.3)                                                                                                                                                                                                                                                                                         |
| `assetByPath`     | sparse `str -> int`                   | total map `PATHS -> int`, range `IDS`, sentinel `0` = no row (id 0 is the album row, never a path row). Presence test `assetByPath.keys().contains(p)` becomes `assetByPath.get(p) != 0`; read `assetByPath.get(p)` is guarded by `!= 0`                                                                                                                     |
| `assetById`       | sparse `int -> AssetRecord`           | total map `IDS -> AssetRecord`, sentinel `kind == "absent"`. Presence test becomes `assetById.get(id).kind != "absent"`; key-coherence (`AssetIdKeyCoherent`) becomes `kind == "absent" or assetId == key`                                                                                                                                                   |
| `metadataPayload` | sparse `int -> MetadataRecord`        | total map `IDS -> MetadataRecord`, sentinel `kind == "absent"`; same presence rewrite                                                                                                                                                                                                                                                                        |
| `dupeIndex`       | sparse `int -> Set[int]`              | first try: total map `HASHES -> Set[int]` with conjunct bounding members to `IDS`. Test point (§2.4) decides; fallback: boolean matrix `HASHES -> (IDS -> bool)` (two nested total maps, no set values)                                                                                                                                                      |
| `thumbPresent`    | sparse `int -> bool`                  | total map `HASHES -> bool` (`HASHES.mapBy(h => ...)` at init; `Map()` becomes all-false)                                                                                                                                                                                                                                                                     |
| `sweepBatch`      | sparse `str -> int`                   | total map `PATHS -> int`, range `-1..G`, sentinel `-1` = no entry. `sweepBatch.keys().contains(p)` becomes `sweepBatch.get(p) != -1`; emptiness in `Quiescent` becomes `PATHS.forall(p => sweepBatch.get(p) == -1)`                                                                                                                                          |
| `sweepPending`    | already total `ROOTS -> bool`         | unchanged; add domain conjunct `sweepPending.keys() == ROOTS`                                                                                                                                                                                                                                                                                                |
| `intake`          | set of records, unbounded generations | subset of the finite universe `val IntakeUniverse =` the cross product `PATHS x 0..G x {"watcher","remove","scan"} x SMALL x SMALL x SMALL x HASHES`, with conjunct `intake.forall(i => IntakeUniverse.contains(i))`                                                                                                                                         |
| `nextAssetId`     | unbounded counter                     | eliminated. Allocation reads `nextFreeId`, a derived `def` over the redesigned `assetById`: the smallest id in `IDS \ {0}` whose record is absent. No var, no reset (`DbLoss` reset becomes vacuous). No-exhaustion is discharged by the `IdBudget` conjunct (§3.2 item 2). Recorded as SCOPE-17: smallest-free-id quotient; lifting step: counter semantics |
| `leasedPaths`     | `Set[str]`                            | add conjunct `leasedPaths.subset(PATHS)`-equivalent (`leasedPaths.forall(p => p.in(PATHS))`)                                                                                                                                                                                                                                                                 |
| `unprocessable`   | `Set[str]`                            | same subset conjunct over `PATHS`                                                                                                                                                                                                                                                                                                                            |
| `phase`           | `int`                                 | conjunct `phase.in(0.to(2))`                                                                                                                                                                                                                                                                                                                                 |
| `scannedRoots`    | `Set[str]`                            | conjunct `scannedRoots.subset(ROOTS)`-equivalent (`forall(r => r.in(ROOTS))`)                                                                                                                                                                                                                                                                                |
| `faults`          | `int`                                 | conjunct `faults.in(0.to(1))` (K=1)                                                                                                                                                                                                                                                                                                                          |

Album/thumbnail notes: the album row (id 0) keeps its fixed records
(`initialAlbumAssetRecord`, `initialAlbumMetadataRecord`); thumbnail absence
is `thumbPresent.get(h) == false`, never a missing key.

Apalache form (required): every "total map" above must be expressed in
`setOfMaps(KEYS, VALUES)` form in the domain conjuncts (§3.2 item 1),
because Apalache's inductive rewriter accepts maps only in that form (the
2026-11-19 spike's encodability notes). Worked example:
`assetByPath.in(setOfMaps(PATHS, IDS))` for the domain, with presence as
`assetByPath.get(p) != 0`. An arbitrary conjunct over a sparse map is not
accepted.

### 2.2 Mechanical rewrite scope (~680 action-body mentions)

Reproduce the baseline counts first (binary reference):

```sh
for v in assetByPath metadataPayload assetById dupeIndex sweepBatch thumbPresent files generations intake; do printf '%s ' "$v"; grep -c "$v" utils/quint/inductive/inductive-core.qnt; done
```

Expected baseline (from the spike, ± drift): `assetByPath` ~252,
`metadataPayload` ~147, `assetById` ~123, `dupeIndex` ~60, `sweepBatch` ~52,
`thumbPresent` ~44; remainder is `files`/`generations` reads. Rewrite rule
per table: introduce one `pure def` accessor pair (e.g. `apHas(p)`,
`apGet(p)`), then replace every body mention mechanically; never change a
guard's meaning (presence `!=` sentinel exactly mirrors `keys().contains`).
One table per commit, in this order: `thumbPresent`, `sweepBatch`,
`assetByPath`, `assetById`, `metadataPayload`, `dupeIndex`,
`files`+`generations`+`intake`+`nextFreeId` (last: touches the epoch design
and the id quotient).

Iteration sites (the second class of mentions, easy to miss): every
`.keys()` fold, `.keys().mapBy`, `.keys().exclude`, and `Map()` initializer
must become total-domain iteration (`PATHS.fold`, `IDS.mapBy`) or an
all-false/absent initializer, not a sparse-key read. Enumerate them first:
`grep -n "\.keys()" utils/quint/inductive/inductive-core.qnt` and rewrite
each one; the count falls to zero only where the site is a presence test
rewritten per the rule above. The `rows` projection
(`merged.qnt:392-402`) is one such site — rewrite it with the tables it
reads.

Drift control (standing rule): `inductive-core.qnt` is a derived artifact of
`merged.qnt`, produced by per-table codemod scripts committed under
`utils/quint/inductive/tools/` (one script per slice: accessor-pair
substitution plus the `.keys()`-site rewrite; the prefix-generator is the
in-repo precedent). The committed core file is script output; the drift
check is regenerate-and-diff — re-run the scripts, `git diff` must be
empty. All model changes land in `merged.qnt` first; the scripts are then
re-run. Never edit `inductive-core.qnt` to fix a model behavior: that fixes
the copy, not the model, and is exactly the green-proof-of-the-wrong-system
failure.

Beyond the 70-run suite, the core↔merged bridge carries one standing
semantic check: the paired forward-simulation differential (§4.5), run once
after Phase 2 and re-run after any later change to either model. The suite
checks the runs' assertions; the differential checks the behavior delta the
rewrite must not introduce.

### 2.3 Finite epoch tokens for `generations`

- `pure def satSucc(g: int): int = if (g < G) g + 1 else g` (define once;
  `G` is a `const`).
- Replace every `generations.get(x) + 1` bump with `satSucc(...)`. Enumerate
  bump sites (do not guess from old line numbers):
  `grep -n "generations.get(.*) + 1" utils/quint/inductive/inductive-core.qnt` —
  after the rewrite this grep must return nothing (binary criterion).
- The 11 comparison sites keep their text (`==` on tokens; `<` for
  supersede; `sweepBatch.get(p) == generations.get(p)`; `NoLostUpload`
  ordering reads): enumerate with
  `grep -n "it.generation\|generation ==\|generation <\|SweepRecheckBatchClean\|NoLostUpload"`.
- Soundness argument (the one new proof obligation), two parts:
  - **Polarity.** Every comparison site is `==` (freshness) or `<`
    (superseded/stale) and tokens only move forward (`satSucc` is monotone;
    the current token never goes backward), so saturation can only make a
    logically older item read _fresh_ — extra work that the ASS-7 backstop
    re-derives — never make a fresh item read older. Write this
    per-comparison-class argument into the SCOPE-18 entry; the witness run
    below is the machine-checked spot check, the polarity argument is the
    soundness claim.
  - **`G` derivation.** A6 ran the ladder (`G0 = 0..4`, all violated at
    `G0+1`, generations up to 5 observed reachable within 7 steps;
    `G0=4` cost 466M distinct states, ~3 h — the passing-rung criterion
    is unsound for an unbounded counter and abandoned: any finite `G`
    saturates eventually, so adequacy is decided by consecution
    aliasing, not reachability). Working value `G = 7`: headroom over
    the observed spread while the `IntakeUniverse` cross product stays
    small (`3·8·3·8·2 = 1152`). Recorded here; the raise rule below is
    the adequacy arbiter.
- Witness: a `quint run` reaching a saturated comparison is pinned as a
  regression run; the aliasing VC is discharged by the inductive step check
  itself (§4). Raise rule: if the step check returns a saturation-aliasing
  counterexample, raise `G` by exactly one and re-run. If it still aliases,
  STOP and report (do not raise further, do not change saturation
  semantics).

### 2.4 Test points for §2 (binary, per slice)

After each table commit, in order:

1. `quint typecheck utils/quint/inductive/entry-canonical.qnt`
   → PASS (exit 0 **and** no `QNT` error in output). (Typechecking the
   core directly works too, but the entry is the gate: it binds the
   consts.)
2. `quint test utils/quint/inductive/entry-canonical.qnt`
   → same pass count as the recorded baseline (record the count on the
   unedited copy first; expected 70/70; binary: counts equal, zero failures).
3. `python3 utils/quint/inductive/tools/audit.py`
   → PASS (exit 0; all landed slices' rewrite invariants hold — per-table
   `keys()` == 0, no new dead defs, sentinel-coherence floors, `G`
   consistency, module marker). Failure → the slice broke an earlier
   slice's post-condition: fix the slice, never relax the audit.
   (`ThumbPresent` is the one baseline-exempt def — declared but
   unreferenced in both core and source model, named only by
   `traceability.json`; predates the redesign.)
4. Stop conditions: typecheck fails → fix the slice, do not proceed;
   suite count differs → the rewrite changed semantics, revert the slice.

Dupe-index decision gate: after making `dupeIndex` total with `Set[int]`
values, run the minimal inductive TypeOK check (§4, step 1). If Apalache
rejects set-valued maps, apply the boolean-matrix fallback, then re-run the
two test points above. One fallback only. The fallback rewrites every dupe
read site a second time (`dupeIndex.get(h).contains(id)` → matrix lookup);
it is a full second slice, not a small patch.

## 3. Invariant assembly

New module `inductive_proof` in `utils/quint/inductive/inductive-proof.qnt`, importing
`inductive_core` at the reduced instance (same entry pattern as
`utils/quint/proof/proof.qnt`, one import site = one instance). Define:

```quint
val I: bool = Domains and KeyCoherent and ReachInv and GuardSupport and PhaseCoherent
```

where each group is a conjunction of named vals so a counterexample names
its group.

Define `initI` alongside `I`: a nondet init that draws every state component
within the §2.1 finite domains and constrains the draw with `I` (one import
site; the draw space is the product of those domains). It is the init for the
§4.4/§5 state-property checks.

### 3.1 State and the phase machine's role

`I` ranges over all 16 vars (§2.1). `stepCompletion` fires environment
actions in phase 0, drain/work actions in phase 1 (one budgeted fault back
to phase 0), and tracked scans in phase 2 — so `I` must be preserved by
**environment actions too** (they are in the step). Consequence for the
iteration: any round whose counterexample is a phase-0 environment action
means a conjunct is not environment-stable → restate it in
environment-stable form or add the supporting conjunct; never narrow the
environment action.

### 3.2 Initial conjunct list and order of addition

Start with exactly this list (order matters; add top-down, one per round):

1. `Domains` — every conjunct in the right column of §2.1 (totality, ranges,
   subset bounds, `phase`/`faults` ranges), all in `setOfMaps`/set-domain
   form per the §2.1 Apalache-form note. Nothing else.
2. `WithinBounds`, `AssetIdKeyCoherent` (ported to sentinel form),
   `IdBudget` — present records (`kind != "absent"`) at most
   `PATHS.size() + 1` (album + one per path); this is what guarantees
   `nextFreeId` finds a slot whenever allocation fires (§2.1).
3. `DupeCompleteRow`, `MetadataCompleteRow`, `PathConsistentRow`,
   `ConvergedFlagSetRow` per path (ported verbatim from `proof.qnt`
   `:156-177`, presence tests in sentinel form) — the shape track's banked
   reachability core.
   3b. Album-row after `DbLoss` — resolved in Phase 0 (A3, §4.0, outcome
   recorded 2026-11-22): disposition (b), no model fix. Only `init`
   creates the album row (id 0); `DbLoss` wipes it and no action
   re-creates it — but all six `.get(0)` read sites (the five member
   deltas plus `AlbumShareEdit`/`TrashToggle`) carry a
   `metadataPayload.keys().contains(0)` guard (`AlbumShareEdit` also
   `assetById.keys().contains(0)`), so the actions are disabled, not
   undefined, post-`DbLoss` (probe: `TrashToggle` after `DbLoss` fails
   with the action not enabled). The backend matches: album deltas
   no-op against a missing album record/payload
   (`asset_store.rs::apply_album_delta` returns `Ok(())`), and recovery
   rebuilds per-directory albums (`dir_album::get_or_create_dir_album`),
   not a global id 0. Encoding note for the slices: in the core,
   `metadataPayload` is total over `IDS` with an `absent` sentinel, so
   `.get(0)` is always defined — the presence guards must be preserved
   verbatim in sentinel form (`get(0).kind != "absent"`); dropping one
   would execute an album delta against the sentinel instead of
   disabling the action. Checked by the §4.5 differential.
4. Guard-support conjuncts from the five CEGAR rounds: resolvability
   (worker/scan reads resolve), lease-held (leased endpoints have rows and
   records), identity-freshness (skip-unchanged identity match),
   eager-evaluation totality (every `.get` guarded), batch accumulation
   (sweep submissions accumulate, never replace).
5. `SweepRecheckBatchClean`-style batch/generation coherence and
   `NoLostUpload`/`NoPermanentStale`-shaped intake coherence (state forms
   only; no temporal content).
6. `PhaseCoherent` — `phase == 0 or phase == 1 or phase == 2`;
   `scannedRoots` never shrinks (it only `.union`s), while `phase` may
   regress to 0 on the budgeted fault — so the watermark is monotone, not
   the phase; `faults <= 1`;
   `BeginScan` needs `Quiescent` (already in the action; the conjunct records
   the phase-1 exit shape).

Each addition is one round (§4). Do not add two groups in one round.

This list is a starting set, not a guarantee: it is coherence invariants.
The final `I` will also need goal-directed, phase-progress-aware conjuncts
discovered by the round loop — conjuncts of the form "at the phase-2 scan
watermark, per-path agreement holds", broken down per divergence shape. That
is what the heal check in the shape track established graph-exhaustively; it
must now be restated as a global invariant. Expect later rounds to add
these; do not treat the seed list closing as done.

## 4. Check protocol (Apalache inductive + TLC alternative)

### 4.0 Pre-flight (once, before Phase 1)

Control check:

```sh
quint verify --help | grep -i inductive
```

Expect a `--inductive-invariant` flag line. If absent: STOP, report the
installed Quint version (`quint --version`) and do not invent a flag
spelling.

Pre-flight items, each with its outcome recorded in this plan:

- **A1 — baseline pin.** Record `quint test
utils/quint/inductive/entry-canonical.qnt` (the entry binds the core's
  consts; `quint test` on `inductive-core.qnt` directly fails with
  `QNT500: Uninitialized const`, by design — same as `pipeline/`) on the
  unedited byte copy at canonical bounds; expected 70/70. This count is the
  per-slice regression gate (§6). Proof entries at reduced bounds are
  verify vehicles, not the regression gate (18 of the 70 runs assume
  canonical bounds and fail at the reduced instance). If any run asserts
  whole-map structure, give it a sentinel-form mirror in the core during
  the owning slice — none does (A1: all 9 `Map(` hits are in action
  bodies). Outcome (recorded 2026-11-22): typecheck clean; 70/70 via a
  scratch entry in 416 s; flag form confirmed (`--inductive-invariant`,
  string); the tracked `entry-canonical.qnt` re-runs the gate.
- **A2 — Apalache harness.** Start one persistent Apalache server
  (`--server-endpoint`; the runner's pass-through is already supported) for
  all verifier runs of Phases 3–4, and batch verification conditions per
  request instead of one request per conjunct. Calibrate with the TypeOK
  run (§4.1): the spike measured 42 VCs ≈ 190 s cold; with a warm server
  the per-round cost is the step check only, which gives the 30-minute
  stop real headroom. Outcome (recorded 2026-11-22): typecheck clean;
  §4.1 FAILS at initiation (counterexample naming the `assetById`,
  `metadataPayload`, `sweepBatch` totality conjuncts — Apalache surfaces
  the sparse-map mismatch as an initiation counterexample, not a textual
  map-domain error; either failure mode confirms the control, so the
  skip-to-§3 branch is not triggered). Server: reused persistent instance
  at `localhost:8822` (`--server-endpoint localhost:8822`); 234 s wall.
  `G = 2` in the harness is provisional pending A6.
- **A3 — album-row disposition (blocks Phase 1).** Resolve §3.2 item 3b by
  inspection and, where needed, a probe run: is the album row (id 0)
  re-created by any action after `DbLoss`, and are the album-delta reads
  (`metadataPayload.get(0)`) guarded? Outcomes: (a) a `merged.qnt`
  fidelity fix is needed (album reads gain presence guards mirroring the
  code's album-row rebuild) — the fix lands on the model first as its own
  commit, `inductive-core.qnt` is re-copied, and the fix never touches the
  untouchable predicates; or (b) the reads are unreachable in
  violation-relevant states and the total-map encoding makes them total —
  record the behavioral delta (`merged`: undefined read vs core: sentinel
  record) as an encoding note in §3.2 item 3b. If neither disposition
  holds: STOP and report; do not patch the model inside this plan.
  Outcome (recorded 2026-11-22): disposition (b) — all six read sites are
  guarded, probe confirms the actions disable post-`DbLoss`, backend
  no-ops the same case. No `merged.qnt` edit; the encoding note is in
  §3.2 item 3b. Phase 1 is unblocked.
- **A4 — implication cost probe.** Price §5 before building `I`: with
  `initI`-equivalent (draw constrained by `TypeOK`) and
  `--invariant TypeOK` (trivially true), run the implication form once and
  record the cost. Over budget → the §5 stop rule will bite; batch or
  split the implication per conjunct group before Phase 3, not after.
  Outcome (recorded 2026-11-22): deferred to post-Phase-1 — `TypeOK` is
  unsatisfiable on the unmodified sparse core's initial state (§4.1
  control), so the core cannot express the total-map draw `initI`
  requires. The probe runs once `Domains` are real totalities (after the
  last slice), still before any Phase 3 round.
- **A5 — assumption reconciliation.** Bring the §1 assumption list and the
  registry statuses (`assumptions.json`) to agreement: update statuses
  where gate evidence exists, otherwise keep `open`/`unverified` and quote
  them verbatim in the claim (§6). Outcome (recorded 2026-11-22): ASS-6
  stays `open` (no requirement names quiescence; only model-run assertions
  exercise it); ASS-4 stays `unverified` (not a dependency of this claim);
  ASS-7 `unverified` → `partial` (REQ-6/REQ-14 gates verify mechanism and
  config: `config.rs` interval tests, `backstop.rs` missed-file/disabled
  tests, looper coalescing tests, writer watermark test; the user-enabling
  step and full convergence at cadence remain ungate-tested). Also removed
  the stale `shutdown::sigterm_exits_while_backstop_scan_is_running` gate
  refs from REQ-6/REQ-14 (no such test exists in the tree) and regenerated
  `docs/eventual-consistency.md`; `just quint check` green. Opened
  `.plan/quint-catalog-testref-validation.md` (backlog) for the underlying
  gap: `catalog` check requires only non-empty test-name strings and does
  not verify the named tests exist.
- **A6 — `G` derivation probe.** TLC falsification ladder for the maximum
  reachable generation per path at the reduced instance (feeds §2.3).
  Outcome (recorded 2026-11-22): lower bound only — generations 1..5
  observed reachable within ≤7 steps (rungs G0=0..4 all violated at
  G0+1; G0=4 cost 466M distinct states, ~3 h wall, breaching the 60-min
  cap — future long runs must enforce the cap with `timeout`). No passing
  rung: the passing-rung criterion is abandoned as unsound for an
  unbounded counter (any finite `G` saturates eventually; adequacy is
  decided by consecution aliasing via the §2.3 raise rule, not by
  reachability). Working value `G = 7` (headroom over the observed
  spread; intake universe stays small). See §2.3 for the decision rule.

Environment for every verifier run (same as the shape lane):

```sh
export JRE_BIN="$HOME/.quint/jre/bin"; export PATH="$JRE_BIN:$PATH"
export TMPDIR=/home/codesam/tmp/opencode/proof/tmp; mkdir -p "$TMPDIR"
export JAVA_TOOL_OPTIONS="-Djava.io.tmpdir=$TMPDIR"
```

Long runs redirect to `/tmp/opencode/logs/<date>-inductive-<round>.log`;
inspect via `tail`/`grep`. Classify by output text, never exit status.

Apalache hygiene (from the spike's measurements): Snowcat typechecking costs
~200 s per request regardless of content. Run Apalache in server mode
(`--server-endpoint`, pass-through is already supported by the runner) and
batch verification conditions instead of one request per conjunct. Per-round
stop rule: 30 minutes wall — if a round exceeds it, stop, batch or split the
invariant, and record the partial result. Never just wait.

### 4.1 Minimal inductive TypeOK check (first, before any invariant work)

Outcome history (recorded):

- 2026-11-22 (pre-redesign control, A2): FAILS at initiation — counterexample
  on the `assetById`/`metadataPayload`/`sweepBatch` totality conjuncts.
- 2026-11-23 (after slice 6, `Set[int]` decision gate): initiation PASS;
  consecution fails on `files` assignment analysis (slice-7 group pending).
- 2026-11-23 (after slice 7 + the ForceModify fix + the `Domains`
  `setOfMaps` rewrite, the form below): **assignment-analysis errors gone;
  initiation PASS (15 VCs, NoError); consecution UNDECIDED in budget** —
  VCs 0–2 hold, VC 3 exceeded the 1800 s cap at 10 GB heap (16 GB hit the
  host OOM killer; 12 GB killed the server). Apalache reports VC index
  only, not the conjunct; reordering conjuncts changed nothing.

`Domains` is expected to be non-inductive — and the 2026-11-23 hunt
confirmed worse: two of its conjunct groups are violated by _reachable_
states, so no strengthening of `Domains` alone can repair them:

- **Album aggregate drift — resolved 2026-11-23 (`b6523f7f`).** Backend
  verification: the delete path applies `apply_album_delta(count −1,
size −file_size)` for non-trashed album members
  (`flush_tree.rs::remove_asset_record_from_tables`), so `ApiRemove`'s
  skip was a model gap — fixed in `merged.qnt` (guarded like the other
  delta sites). `AppSidecarEdit`/`RotateFinish` skip aggregates in the
  backend too (model faithful there), but `AppSidecarEdit`'s rewrite of
  the content snapshot was itself unfaithful
  (`to_metadata_record` writes only user fields; the snapshot lives in
  `ASSET_BY_ID`) — narrowed to keep the stored snapshot, which also
  removes the drift chain through `RemoveIdOnly`. All gates re-run:
  70/70 both models, audit 42/42, differential clean.
- **Id spill — move source closed; SweepRoot source discovered
  (2026-11-24, `96cf8827` + `9a73a5ec`).** The backend retracts the
  displaced ghost row on move overwrites (REQ-17, gate-tested) and the
  model mirrors it in the four move-family actions — the
  move-over-ghost orphan source is closed. **New blocker, pre-existing:**
  `SweepRoot` (merged.qnt:1172) prunes path rows for missing files while
  stuttering records/payload/dupe/thumb — a mapping-only prune that
  orphans records in reachable states (ExternalDelete → ScanRoot →
  SweepRoot). Backend verification: `sweep_stale_asset_paths` only
  enumerates mappings and submits `SweepRemoveBatch`; the writer drops
  records and mapping together, and no mapping-only prune exists. It
  also lacks the lease/generation re-check the batch chain has
  (`SweepRecheck`), so it can prune a row under an active move lease.
  Reconciliation executed 2026-11-24 (user sign-off given for the
  sweep-structure change): `SweepRoot` deleted from both model copies;
  the `SweepEnumerate → SweepRecheck → SweepRemoveBatchApply` chain is
  the model's only sweep mechanism (matching the backend's single
  mechanism); `step` carries the chain; the 11 runs calling `SweepRoot`
  were rewritten to the chain, with `aspectsMoveCrashHealsFromSidecar`
  additionally gaining its declared `ProcessCrash` step (the run models
  the crash-heal window; the crash releases the volatile move leases —
  the old prune masked this by ignoring leases); `SweepRemoveBatchApply`
  now mirrors the backend's dupe-membership and last-ref thumbnail
  removal; `stepHeal` drops its `SweepRoot` branches; catalog/doc
  corrections (per-chunk submission fact, `sweepPending` as a job-local
  stage — the backend has no such flag). Re-verification: 70/70 both
  models, audit 42/42 (floors deliberately adjusted: `PATHS.mapBy` 13,
  assetByPath initializers 3, dupe/thumb initializers +1 each),
  differential clean in both modes (pipeline mode first exercised),
  proof reachability 6/6, antecedent witnesses 10/10, `Covering`/
  `ShapeSound` green, shape-track heal checks 9/10 green with depths
  unchanged — `initShapeCombination` times out in initial-state
  enumeration, reproduced at pristine HEAD (the recorded cap-bound full
  cross-product family; the durable `initCombinationWitness` remains
  green).
- Consecution holes that are _not_ reachable (constructed-state only):
  kind/key shape-copy coherence (`UploadIndexed`/`WorkerApplySuccess`
  copy `kind`/`albumId`; a key-incoherent domain state writes shapes
  outside the record sets) — these are genuine round-1 conjuncts
  (metadata kind/key coherence as the partner of `AssetIdKeyCoherent`).

Resource calibration (final, instrumented 2026-11-25, resolved): the
single-run consecution check fails from **two checker-side causes**, not
from the model, the invariant, or hypothesis size. (1) quint's inductive
flow runs Apalache's deadlock check, which is semantically wrong for an
inductive check over arbitrary I-states (most are unreachable) and is a
memory bomb here; `"no-deadlock": true` removes it. (2) Even with the
deadlock check off, the _single-run_ consecution over all 372 transitions
dies with unbounded memory growth (RSS 11.3 GB at death, kernel OOM-kill;
reproduced across hypothesis sizes 9× apart, i.e. independent of the
invariant's content and size — the snapshot collapse (SCOPE-19) shrank
the suspected terms by up to 9× with zero effect). **The partitioned
protocol unblocks it** — the tuning docs' own "check different parts on
different machines" pattern: `no-deadlock` + `search.invariantFilter`
(VC batches) + `search.transitionFilter` (transition partitions). VCs
are independent, so partitioned green runs compose to the full
consecution; every partition used here is individually recorded.

**Result: `TypeOK` (the 15-domain invariant) inductively verified
under the DEFECTIVE protocol — RETRACTED pending re-verification**
(the per-VC partition runs were vacuous: the transition filters
omitted step 0 and transitions 1–9; see the Round-4 STOP record).
on the collapsed model at the reduced instance: base case
(`initCompletion ⇒ Domains`) proven in every run; consecution verified
per-VC across the partitions — VC 3 via three solo runs
(`20261125-vc3-t353`/`-t362`/`-tail9`, covering transitions 0–371), and
VCs 0–2, 4–14 via the 16-run batch×partition series
(`20261125-typeok-b*-p*`, all `[ok] No violation found`; summary:
`logs/20261125-typeok-partitioned-summary.tsv`). Per-run cost ~9 min,
translation-dominated; memory modest (RSS ≤ 4.8 GB). This is the check
protocol for the round loop (§4.2): same configuration, one conjunct
group per round. Upstream report candidates remain: the deadlock check
running in inductive mode, and the single-run consecution's unbounded
growth.

**Round 4: STOP — protocol defect found; all partitioned green verdicts
RETRACTED as vacuous.** The worker's negative-control persistence (four
control-design iterations, then a minimal TLA+ semantics probe
`round4/semantics/FilterTest.tla`) exposed it: Apalache's
`search.transitionFilter` words are `step->transition` and the **step-0
(Init) transition must be admitted**; the runner's `P1`/`P2` started at
`1->`, so no execution started, Apalache returned `ExecutionsTooShort`,
and quint reported `[ok] No violation found` for every rung. Decisive
control table: with a genuinely violated invariant, every `1->…`-only
filter yields ExecutionsTooShort; only `(0->.*|1->…)` detects. Second
defect: `P1` misses transition indices 1–9 even after the step-0 fix.
Corrected filters: `P1='(0->.*|1->([0-9]|[1-9][0-9]|1[0-7][0-9]|18[0-5]))'`,
`P2='(0->.*|1->(18[6-9]|19[0-9]|[12][0-9][0-9]|3[0-6][0-9]|37[0-1]))'`.

**Retraction (2026-11-27, independent verification): the "single VC × 186
transitions passes in 9m40s" datapoint is INVALID — vacuous.** The probe
used a `1->(0|…)`-only filter (no step-0 word), the same defect class as
the Round-4 partitioned series; `ExecutionsTooShort` masked as `[ok]`.
Consequence: the "fixed-cost, transition-count independent" conclusion is
unsupported, and the cost mechanism is again unmeasured — per-transition
accumulation and VC fan-out are both live candidates. The only real
corrected-filter cost datapoints are (a) the negative control's real
consecution (~1.5 min/transition, 15 transitions in ~24 min) and (b) the
2026-11-27 fork probes below. The flag-map unencodability finding stands
(setOfMaps at 2,601 keys dies at initiation; 24 min at 1,201; powerset
trivial at 9 ms). The Round-4 STOP record's retraction stands; the
corrected viable configuration is: `no-deadlock` + step-0-admitting
transition partitions + **VC batches of 1–2 per request** (the runner's
existing architecture). The composed five-invariant re-run has NOT
happened: the tasked worker session died on a usage limit with no
committed results — treat any pre-death output as suspect.

**2026-11-27 (fork session): tooling self-tests committed and green.**
`filtertest.qnt` + `protocol-selftest.sh` (`fe7bb8c8`): three control
rungs through the same server+filter pipeline — detect (must report a
violation), pass (must report none), and the broken `1->`-only shape
(must classify VACUOUS via the server's outcome marker). Verdict
classification uses the per-run monitor's `The outcome is:` marker — the
client log does not surface Apalache's outcome at default verbosity, and
`quint verify --verbosity=3` crashes with a BigInt serialization error
(upstream-report candidate). Controls use `--max-steps 1` so
ExecutionsTooShort fires only on genuine emptiness (the model's runs
keep the default bound; stepCompletion's always-enabled Skip keeps
executions at full depth). Runner hardening (`55ee7da4`): verdict
classifier (OK requires real exploration; VACUOUS/DIED/DEADLOCK distinct),
mandatory control rung before any model rung, `gen_filter`-generated
transition partitions (step-0 always admitted, no index gaps), and a
sha256 guard against concurrent tool edits during a series.

**2026-11-27 (fork session): the original's `t20` probe is vacuous on
the preservation check — the filter shape was wrong again.** Config
`cfg-vc3-step0-t20.json` used `search.transitionFilter:
"0->(0|[1-9]|1[0-9])"` — a step-0-ONLY shape with no `1->` words, so
executions could not extend past the initial state. Monitor markers:
check 1 (init) NoError at 15:09, check 2 (preservation, VC 3 ×
transitions 0–19) → `Step 0: picking a transition out of 1` then
`ExecutionsTooShort` at 15:18, check 3 NoError at 15:26. The client
still printed `[ok] No violation found (1172064ms)` — the vacuity
mechanism reproduced independently, this time in a "corrected" probe.
The 19.5-min cost is dominated by the init/implication checks, not
preservation; it is NOT a preservation-cost datapoint. Lesson: every
probe needs the selftest's classifier, not just series.

**2026-11-27 (fork session): the inductive-check semantics are pinned by
fixture probes (`filtertest2.qnt`, commit-pending).** The decisive fixture
separates consecution from reachability: init x=0, step = (x<4 → x+2) or
Skip, invariant x∈0..4 — all reachable executions are safe forever, but
the unreachable invariant-state x=3 violates consecution (3+2=5 ∉ inv).
Results: (E1) `--inductive-invariant` with no filter DETECTS the
consecution-only violation → quint+Apalache genuinely checks consecution
from abstract invariant-satisfying states, not just reachable ones; (E2)
the plain check passes, as designed — the two semantics are separable;
(E3/E4) the transitionFilter's `1->(i)` word governs WHICH transitions are
consecuted (violation found with `1->(0)`, none with `1->(1)`=Skip);
(E5/E6) `search.invariantFilter` does not break detection. Check 2
(preservation) is a depth-2 search: step 0 = the invariant as the abstract
init ("picking a transition out of 1"), step 1 = the step action filtered
by the `1->` word; a passing fixture consecution ends NoError at depth 2.
Also pinned: the consecution pre-state is constrained by the invariant
ALONE — a fixture invariant that does not assign every variable fails
translation with `x is used before it is assigned` (QNT-error in probe A;
the model's TypeOK assigns everything, so this is fixture-only).

**2026-11-27 (fork session): the model's check-2 ExecutionsTooShort under
a filtered consecution is NOT yet classified — three hypotheses, M2b in
flight.** The t10 rung (VC 3 × transitions 0–9, corrected filter
`(0->.*|1->(0..9))`, invariantFilter state(3)) did 5.4 min of real SMT
work at check-2 step 0, then TooShort 4 s later without ever printing
`Step 1: picking a transition out of N`. Transitions 0–9 are the phase-0
ExternalModify/ExternalDelete environment actions, guarded only by
`p.in(PATHS)` — enabled from essentially any state, so "nothing enabled"
is implausible as a genuine fact. Candidate explanations: (a) verdict-
channel artifact — the default bound (10) exceeds the consecution depth
(2), and a passing-but-truncated search reports TooShort (the selftest
controls needed `--max-steps 1` for the same class of reason); (b) SMT
UNKNOWN on the quantifier-heavy 2,601-key consecution query masked as
"no enabled transition" → inconclusive, not a pass; (c) zombie-request
interference. M2b = same config + `--max-steps 2` on a fresh server:
NoError ⇒ (a), the t10 rung is a real green and the protocol is viable
with a bounded verdict channel; TooShort again ⇒ (b), the rung is
inconclusive and the wall is deeper than resource limits. Meantime: a
client-killed request keeps solving server-side (zombie) — M1's capped
request was still holding the solver when M2's request arrived and the
JVM died at check 2 (port 31149 dead, 17:04). Series discipline: fresh
server per rung, or confirm cancellation before the next request.
**2026-11-27 (fork session, later): ExecutionsTooShort is source-pinned —
it means "no transition prepared at some step", not a bound artifact.**
Apalache v0.62.4 source (BoundedCheckerPassImpl.scala, SeqModelChecker.scala,
FilteredTransitionExecutor.scala, TransitionExecutorImpl.scala — fetched to
/tmp/opencode/): (1) `FilteredTransitionExecutor.prepareTransition` keeps a
transition only if the word `$stepNo->$transitionNo` matches the filter
regex; step 0 = Init/CONSTANTS, steps ≥ 1 = Next (the doc comment states
this explicitly). (2) The underlying `TransitionExecutorImpl.prepareTransition`
returns false — transition "disabled" — when the translation yields a
PARTIAL ASSIGNMENT: `assignedVars != vars`, a purely syntactic check, no
SMT (consistent with the model rung's 10 transitions × ~0.4 s ≈ 4 s).
(3) An SMT timeout/UNKNOWN produces `RuntimeError`/`SmtTimeout`, a
DIFFERENT outcome — so TooShort is never a masked solver timeout.
(4) SeqModelChecker fires `ExecutionsTooShort` exactly when
`preparedTransitionNumbers.isEmpty` at a step; under `no-deadlock: true`
the "All executions are shorter than the provided bound" warning is
misleading — the real meaning is "no prepared transition at this step"
(upstream-report candidate). (5) With `discardDisabled` (default on),
prepared transitions get an SMT enabledness check logged at INFO
("Transition #k is enabled/disabled") — M2b's check 2 printed NONE, so
nothing was prepared: **all 10 filtered transitions (ExternalModify/
ExternalDelete × p1..p5) produce partial assignments in check 2**.
M2b additionally falsified the bound-artifact hypothesis: `--max-steps 2`
still ended check 2 in ExecutionsTooShort, with checks 1 and 3 completing
NoError in the same run on a fresh server. Contradiction to resolve: the
model source shows ExternalModify+Stay assigning all 15 declared vars
(files…leasedPaths 12 + phase, scannedRoots, faults 3) — so the partial-
assignment verdict needs explanation (auxiliary nondet vars? a vars-list
mismatch between quint and the model? TransitionFinder splitting?).
M4 = single transition + `common.debug: true` on a fresh server to
surface the DEBUG "produces partial assignment" line. NOTE: transitions
#11, #12, #15–#17 DID reach the SMT enabledness check in an older
campaign log (server-30146.log, "Transition #k is disabled" lines) — so
partial assignment is NOT universal across the transition set; the
ExternalModify/ExternalDelete block is special.

**Resolution 6 (2026-11-27, evening): TypeOK per-VC consecution census
(transition 0, arrays encoding, full instance) — most conjuncts are
cheap, VC 3 is uniquely unbounded.** Rows (verdict / invariant-check
time): VC 0 holds (2.8 min), VC 1 holds (14 s), VC 2 holds (full [ok],
21.6-min rung), VC 3 DIES (connection dropped at 15.2 GB RSS on a 12g
server — fourth independent instance across 4g/12g/16g/24g/28g heaps and both
encodings), VC 8 holds (two NoError markers = checks 1+2; the 12g
server then died during check 3), VC 4 holds (full [ok], 21.4-min
rung), VC 5 DIES (connection dropped, 16g server — second unbounded
conjunct), VC 9 holds (21.6 min), VC 10 holds (21.5 min), VC 11 holds
(21.6 min), VC 12 DIES (connection dropped — third unbounded
conjunct). **Clean census (fresh server per rung): 14 of 15 TypeOK
conjuncts hold their consecution over transition 0; VC 3 is the ONLY
unbounded one.** VC 5 (dupeIndex, the nested-powerset map) and VC 12
(phase) both hold on fresh 16g servers (full [ok], invariant lines
`state invariant 5/12 holds`) — their earlier census deaths were pure
server-accumulation artifacts. VC 3 = `assetByPath.in(PATHS.
setOfMaps(IDS))` confirmed unbounded on a fresh server (census-fresh
rung reached `State 1: Checking state invariant 3` at 10.9 GB, died
~4.5 min into the query). Because each census rung IS the partitioned
preservation proof (init = full TypeOK, one step, ¬VCᵏ′ checked),
TypeOK's preservation over transition 0 is PROVEN for 14/15
conjuncts; only VC 3's preservation proof is missing. Next
measurements: (a) batch scaling on a GOOD VC (VC 1 × 10 transitions,
fresh arrays server) — the per-request init translation (~12 min
under arrays) amortizes over the batch, and the batch size decides
the economics of proving the 14 good conjuncts over all 372
transitions; (b) VC 3 treatment options for the user: reformulate the
assetByPath domain conjunct, upstream-report the specific query shape,
or accept a partitioned proof with VC 3 handled separately
(mini-repro or simulator-level evidence).
**Batch amortization confirmed (M14): VC 1 × 10 transitions in ONE
request = 25.4 min, all 10 transitions' enabledness checks + the
invariant check verified in the run dir's detailed log (Transition #0
through #9 enabled, `state invariant 1 holds`).** 1-transition rung =
21.3 min; 10-transition rung = 25.4 min ⇒ marginal cost ≈ 0.46
min/transition; extrapolated: one conjunct over all 372 transitions ≈
3.2 h in a single request, IF per-request memory allows (the known
single-request unbounded growth bounds the batch size — tune by
RSS-curve, e.g. 40–60 transitions/request ⇒ ~8 batches × 14 conjuncts
⇒ ~4 days serial, ~1.5–2 days on 2–3 servers). VC 1's batch run peaked
at ~11.7 GB RSS (16g server). Remaining decisions for the user: VC 3's
treatment (reformulate assetByPath's domain conjunct / upstream report
with the repro / partitioned proof with VC 3 evidenced outside the
checker), and the batch size. After TypeOK: Rounds 1–4 repeat the
census+batch approach for their NEW conjuncts (Round1 +5, Round2 +5,
Round3 +3, Round4 +7) — init-translation cost grows with the
invariant and needs re-measurement per round. **VC 3 root cause found
by bisection (worker-deepseek, 2026-11-28): the hardness is the
pre-state's `intake.in(INTAKE_UNIVERSE.powerset())` conjunct
interacting with a negated setOfMaps target — assetByPath is NOT
special.** Evidence (all with detailed-log lines, under
/home/codesam/.cache/apalache-lane/probe/vc3/, FINDINGS.md there):
the conjunct alone (P0) completes in 26 ms; a literal value range
changes nothing (P1, and at model scale P6s still dies); the
generations shape completes (P2); the real ExternalModify body is
irrelevant (P4n dies with a no-op step); in the full pre-state the
same ¬files target completes in 14.7 s while ¬assetByPath dies — and
removing the **intake** conjunct from the pre-state takes that same
rung from 576 s / 12.2 GB to 8.2 s (H2 vs H2c). In a 2-var slice
(intake + assetByPath) ¬intake itself is the worst target (17.8 GB)
while ¬assetByPath completes in 568 s — the interaction is symmetric
and context-dependent. INTAKE_UNIVERSE is ~2616 record shapes (the
SMALL³=27 snapshot-dimension factor dominates), so the subset
constraint is a ~2616-quantifier formula in every consecution
pre-state. Per-key reformulation of MAP conjuncts is NOT expressible
(assignment-before-use: `assetByPath is used before it is assigned`
in both attempted forms). Round1 context does not help (P5 dies with
the same signature; `VCGen produced 20`). Minimal repro:
`/home/codesam/.cache/apalache-lane/probe/vc3/model-min.qnt` (177
lines, pruned Domains + no-op step, dies at 18 GB); secondary
`specI.qnt` (70 lines, 568 s for a congruence-tautological UNSAT
query). Model-level facts for the fix: `intake: Set[IntakeItem]` has
no cardinality cap; items are added via `intake.union(Set(item))`
(10 sites) and drained via `filter(i => not (path/gen match))` (6
sites); the init assigns `intake' = Set()`. **Round 2 (intake-domain
alternatives, 2026-11-28): NO sound conjunct replacement exists; the
viable fix is the variable's encoding.** W1/W2 (isSubset form,
per-field forall, exclude-form): INEXPRESSIBLE — Quint has no
`isSubset` (QNT404), and the assignment-before-use rule binds the
INVARIANT (the consecution pre-state), not the init: for a set-typed
variable the pre-state admits only `intake.in(⟨set of sets⟩)` or
`intake == ⟨expr not reading intake⟩`; every per-element formulation
is rejected before SMT. Cost scaling (W3, powerset form kept):
pre-state translation is essentially LINEAR in |INTAKE_UNIVERSE|
(2616 → 312: 314 s → 47 s, 10.5 GB → ~2 GB), but the invariant CHECK
needs a ~22× cut — |U| = 120 completes (397 s, 15.1 GB, ~0.9 GB
headroom at 16g), |U| = 312 still diverges (18.1 GB). The 22× cut is
UNSOUND: W3b's universe forbids reachable snapshot combinations —
SubmitScan/SubmitWatcherIndex copy `files.get(p).{mtime,len,sidecar}`
(each in SMALL) into the queued item (inductive-core.qnt:960-968,
:976-984), so all 27 combos are reachable and consecution would
counterexample immediately. `w4-noi` (intake conjunct + frame removed,
14 VCs): `state invariant 3 holds` in **14 ms** from 0.8 GB — the
intake term is the sole blocker among the 15, and the other
conjuncts' targets are unaffected. CONSEQUENCE: the intake pre-state
term costs EVERY rung ~10.5 GB and ~5 min of translation (the census's
~12-min init overhead is mostly this) — fixing the encoding collapses
the fixed cost of the whole campaign. **SUPERSEDED (2026-11-28, user
question + source check): the map-keyed re-encoding is WRONG and the
model's intake item was over-specified — the fix is a fidelity
CORRECTION, not a re-encoding.** The real IntakeItem
(backend/src/tasks/queue/intake.rs:63-76) is `{path, priority, kind,
generation, mtime: Option, len: Option}` — NO sidecar, NO assetHash;
the real staleness check (worker.rs:109-125, enqueued_identity/
is_stale) compares the file's current (mtime, len) against the
enqueued pair, and is_superseded compares the path's current
generation against item.generation. The model's item fields sidecar
and assetHash correspond to nothing in the queue; correcting the item
shape to the real one cuts |INTAKE_UNIVERSE| ~4-6× (2616 → ~600 with
optional mtime/len: remove ⇒ (absent, absent); watcher/scan ⇒
mtime ∈ {absent} ∪ SMALL, len ∈ SMALL) and the pre-state cost with it
(linear in |U| per the W3 scaling). The map-keyed encoding is
rejected on fidelity grounds: the real queue is a FIFO channel that
KEEPS multiple items per (path, generation, kind) (two watcher events
enqueue two items; is_superseded/is_stale filter at drain time), so
latest-wins would drop the stale-snapshot restart path; the model's
set encoding + corrected item shape is the faithful form. **Round 3
result (2026-11-28): the shape correction is confirmed as a fidelity
fix and a large fixed-cost reduction, but it does NOT dissolve VC 3's
check.** Probe (model-min5, real 5-field item, |U| = 456 measured, 28g
server, twice): consecution translation 314 s → ~51 s and check-start
RSS 10.5 GB → 1.4 GB (the 5.7× |U| cut), yet the ¬assetByPath check
still diverges — died at 19.4 / 20.9 GB with monotonic growth, no
plateau, no OOME (silent external kill) at ~10.7 min. Threshold
picture: |U| = 120 completes (397 s, 15.1 GB), 312 diverges (16g), 456
diverges (28g) — the check cost is superlinear in |U|; the corrected
real model would be |U| = 600 (mtime ∈ {absent} ∪ SMALL, len ∈ SMALL,
remove = (absent, absent)), harder than the probe. Task B applied
anyway under a corrected rationale: fidelity fix (user-initiated) +
the pre-state reduction benefits every rung of the 14 healthy
conjuncts' proof. **Post-correction verification (2026-11-28, the
model's own rungs): VC 1 = [ok] in 709 s (11.8 min, down from 21.3
min; peak RSS ~4 GB vs ~12 GB; check-2 BoundedChecker 65 s; `state
invariant 1 holds`); VC 3 = still diverges** — improved pre-state
(check started at 4.1 GB vs 10.9 GB) but the ¬VC3' query killed the
16g server ~10.6 min in, same silent signature; |U| = 600 is past the
~120-312 threshold as round 3 predicted. Batch economics baseline
updated (fixed overhead roughly halved). VC 3's remaining routes: upstream report with the
quantified scaling repro (model-min + model-min5, |U| threshold data);
a sound |U| reduction via the core's generation-saturation semantics
(reachable item generations may be narrower than 8 — needs the
coalescing analysis; marginal); or carrying VC 3 outside the checker
on simulator/differential evidence (weakest). In flight: the gated
model edit (merged.qnt + inductive-core.qnt + inductive-proof.qnt +
proof.qnt witness) with the authorized audit.py g.intake_universe
update. **Kind-domain fidelity
(source-verified): the real IntakeKind set is Scan{job_id} |
WatcherIndex | WatcherRemove | ExpireCheck | InteractiveAlbum.**
Producers: Scan = submit_index (workflow/mod.rs:147, the walk job —
API or scheduled), WatcherIndex/WatcherRemove = the FS watcher
(batcher/start_watcher.rs:190/209), ExpireCheck = a periodic timer
(tasks/looper/mod.rs:37, no path), InteractiveAlbum = the POST
create_dir_album API (router/post/create_dir_album.rs:106) with a
vestigial no-op dispatch (worker.rs:98-105). The model's
"remove"/"watcher"/"scan" domain faithfully covers the three
file-indexing kinds; the omissions are documented abstractions:
(a) ExpireCheck — periodic and drain-trivial, BUT the real queue
never stays empty (timer items keep arriving): queue-emptiness is
transient, benign for path-convergence unless a conjunct treats empty
intake as stable; (b) InteractiveAlbum — vestigial API no-op; (c)
job_id + priority/lane scheduling (4 lanes, round-robin,
intake.rs:362-384) affect drain order and job-barrier reporting, not
item existence or convergence — the model's nondeterministic drain
pick is a fair abstraction. Upstream report (model-min repro) still
offered in parallel.
Alternatives offered alongside: upstream report first (model-min repro
is strong) to seek a known encoding idiom for record-sets in
inductive invariants; or keep the powerset form and route VC 3-class
conjuncts around the checker (weakest). Operational lessons: a dead
server cascades (every subsequent rung fails in 0 s — the census loop
needs server-liveness awareness between rungs); the 12g heap is tight
(check 3 alone can OOM it after a big consecution) — census servers
now at 16g. In flight: VCs 4–7 (restarted server) and VCs 9–14 (16g
server, vc9 first). Pending the full row set: if only VC 3 (and its
kin among Rounds 1–4) is unbounded, the treatment is targeted —
reformulate or reduce only what VC 3 touches — instead of a blanket
instance reduction.
**Resolution 5 (2026-11-27, evening): FIRST GENUINE GREEN — M13 (VC 1
target, transition 0, arrays, 12g heap) completes consecution in ~21
min.** Detailed-log evidence (run dir 19-15-09): step 0 enabled; step 1
transition #0 enabled (51 s SMT); `State 1: Checking state invariant 0`
→ 2.8 min → `state invariant 0 holds.`; outcome NoError; client
`[ok] No violation found (1276609ms)`. This is the campaign's first
real consecution pass on the model: one TypeOK conjunct is preserved by
transition 0, proven by Apalache at the full reduced instance, with
every guard active (validated filter, monitor, detailed-log citation).
Cost structure at full instance under arrays (12g): per-request
init translation ~12 min (heavier than oopsla19's ~5 min) + per-rung
step-1 enable ~1 min + invariant check ~3 min ⇒ ~21 min for a
1-transition rung. Implications: (a) batching transitions per request
amortizes the 12-min init translation — the batch-size scaling is the
next measurement (the plan's VC-count/transition-count ladders, now
under arrays); (b) full TypeOK at this instance (15 VCs × 372
transitions) extrapolates to months serially — input reduction or
batch-scaling evidence decides. OPEN: the detailed log prints the
checked invariant's post-filter index ("state invariant 0") — the
state(k) filter's mapping to VC k is not yet name-pinned; pin via the
VCGen VC names before trusting the census mapping.
**Resolution 4 (2026-11-27, evening): the 28g arrays rung also dies —
VC 3's consecution is unbounded at this instance; per-VC census in
flight.** M11 (arrays server, 28g heap, validated filter): check 2
started for real (step 0 picked at RSS 10.9 GB, transition #0 enabled,
"State 1: Checking state invariant 3" at 19:07), RSS grew to 25.4 GB in
~8 min, then the server died (client: connection dropped). Neither
encoding completes VC 3's consecution at the full reduced instance on
62 GB RAM; the growth is effectively unbounded (4g OOME → 16/24/28g
silent deaths). Branch point: Phase-1 input reduction OR a per-VC cost
census first — M12 (VC 0) and M13 (VC 1) rungs on fresh 12g arrays
servers test whether OTHER TypeOK VCs complete consecution at full
instance size; if most VCs are cheap, the protocol discharges them and
only the heavy domain conjuncts need targeted reduction or
reformulation.

**Resolution 3 (2026-11-27, evening): the wall is heap exhaustion, and
under the arrays encoding it is a WELL-FORMED verdict.** M10 (arrays
server, VALIDATED piped filter, VC 3, transition 0, max-steps 2):
check 1 NoError (~8 min), check-2 init translation ~5 min (RSS ~11 GB),
transition #0 enabled, then growth to ~11.8 GB RSS and the client
received `Ran out of heap memory: Java heap space` — an explicit JVM
OOME surfaced as an error verdict, server surviving. NOTE: the apalache
server script launched via apalache-mc defaults to `-Xmx4096m`, so M10's
OOME fired at a 4 GB heap (the 11.8 GB RSS is mostly Z3 native); the
earlier silent deaths (M3/M5, 16g/24g heap via the wrapper script) are
plausibly the same exhaustion crashing harder. M11 = same rung on a
28g-heap arrays server (JVM_ARGS override). Also: M9 was invalid — its
config reused the space-joined filter (third instance of the class);
fixed configs are now written through check-filter.sh validation. The
apalache-mc config-file JSON keys are kebab-case and `smt-encoding`
is accepted; `timeoutSmtSeconds`' JSON name is unresolved (both camel
and kebab rejected server-side); quint's whitelist rejects both keys
regardless, so server-level defaults are the only path.
**Resolution 2 (2026-11-27, evening): the single-transition VC-3
consecution rung dies silently mid-solve, twice, monitor-attributed.**
M3 (plain launch, no monitor) and M5 (run wrapper, monitor) both died
during "State 1: Checking state invariant 3" — the VC-3 consecution SAT
query — after: check 1 NoError (~4 min), check-2 init translation
(~5.3 min, RSS ~10.5 GB), transition #0 enabled (49 s, confirmed in the
run dir's detailed.log), then RSS growth 10.5 → 22.0 GB in ~8 min
(≈16 GB JVM heap + ≈6 GB Z3 native off-heap), then silent process death
at a 22 GB plateau (no OutOfMemoryError in the server log, no hs_err
file, no kernel-kill trace; available memory ~21 GB at last reading —
kernel OOM unlikely; the user cgroup's cumulative oom_kill=1 matches the
earlier 37.8 GB Round-3 vcgen death instead). No surviving positive
datapoint yet for a TRUE invariant's consecution at this model size;
the two positive datapoints (checks 1/3 NoError) are non-consecution.
Levers now in flight (quint's config schema accepts both keys, verified
by a rejected-key diff): M6 = same rung + `smtEncoding: "arrays"`
(the 2,601-key setOfMaps/powerset blowup is OOPSLA19-specific) +
`timeoutSmtSeconds: 300` (turns silent deaths into a well-formed
SmtTimeout outcome); M7 = same rung on VC 0 (the cheapest domain
conjunct) with the default encoding + the SMT timeout — per-VC
viability. Also: `common.debug` is REJECTED by quint's config parser at
every level ($.checker.common and $.common both unknown) — the M4b
attempt never ran; the DEBUG channel is the run-dir detailed.log only,
no config needed. **Resolution (2026-11-27, later still): the partial-assignment theory is
RETRACTED — the fork's generated filters were space-joined, so nothing
matched.** The `cfg-real-vc3-t10.json` filter was
`(0->.*|1->0 1->1 … 1->9)` — the enumerated terms joined by SPACES, not
`|`. `FilteredTransitionExecutor` uses `matcher.matches()` (whole-word),
so the word `1->0` fails against the space-joined tail and EVERY step-1
word is rejected → nothing prepared → ExecutionsTooShort in ~4 s. The
run dir's `detailed.log` (DEBUG threshold, in `_apalache-out/server/…`)
shows no "Step 1" lines at all — consistent with pure filter rejection,
not partial assignment and not SMT work. This is the SAME defect class
as round 4 (a syntactically plausible filter that silently rejects
everything), third instance. The hand-written E-probe and M3/M4 configs
used proper `|` alternation — M3's detailed log shows
"Step 1: Transition #0 is enabled" and the VC-3 consecution check
running, i.e. the corrected single-transition rung is REAL. Fixes: the
runner's `gen_filter` now `IFS='|'`-joins and emits `0->.*` for step 0
plus every `1->t` in range including `1->0` (transition 0 = the first
ExternalModify belongs in P1); committed with this entry. The Apalache
DEBUG diagnostics channel is available without any config change: run
dirs under `_apalache-out/server/<timestamp>/detailed.log` carry
DEBUG-level per-transition verdicts ("is enabled/disabled", invariant
indexes) — every future rung should cite its detailed.log, not the
client log. M2b's and t10's verdicts are vacuous-by-filter and remain
retracted; M3/M4b (single transition, proper filter, --max-steps 2,
fresh servers) are the first real consecution rungs — verdicts pending.

**2026-11-27 (fork session): even VCGen-counting probes hit the wall.**
Three `--step Skip` probes (Round1/2/3, full invariant sets, no filter):
Round1 timeout at ~10 GB RSS (45-min cap), Round2 timeout at ~23 GB,
Round3 connection dropped at ~37.8 GB RSS — the death zone. Translation

- initiation alone, with zero transition work, reaches the resource
  wall at Round3 scale; single-request VCGen counting is not viable for
  Round3+.

**Retracted pending corrected-protocol re-verification:** the composed
TypeOK/Round1/Round2/Round3 "verified" claims and the Round4 series
(50/50 vacuous green). What SURVIVES: the simulator-level evidence
(witness falsifications, random-walk violations, the differential, the
70-run suites) and the checker-side findings (deadlock-check bomb;
single-run unbounded growth — both real). The recorded ~9 min/rung
timings were vacuous; the one genuine corrected-protocol measurement
(the negative control's real consecution: ~1.5 min/transition, 15
transitions in ~24 min) implies ~4–5 h per rung for that heavy
invariant — re-baselining on the actual invariants is required before
declaring the corrected protocol infeasible. Untested lever:
`search.invariant.mode=after` (one query per invariant instead of per
transition). Standing protocol requirement added: **every checker
protocol needs a positive negative-control (a known-false invariant
that must be detected) before any green is quotable.**

Round 4's definition stands (7 goal-gate conjuncts, 35 VCs, the goal's
own content under the antecedent); the worker's static prediction:
these conjuncts are likely NON-inductive as-is (a step can drain the
last intake item into quiescence while other paths remain
unconverged) — real counterexamples expected, which is the loop
working.

**Round 1 verdict (2026-11-26, on the faithful model): `Round1 =
TypeOK and KeyCoherent` inductively verified under the DEFECTIVE
protocol — RETRACTED pending corrected-protocol re-verification**
(the composed claim covered VCs 0–18 of 20 and every partition
omitted transitions 1–9 and step 0; see the Round-4 STOP record).
SCOPE-19 (the
snapshot-token collapse) was REMOVED first: its complexity
justification was measured irrelevant (the 9× hypothesis shrink did
not move the single-run wall), while its fidelity costs were live
(token aliasing masking aspect-specific staleness; the merged stale
shapes losing aspect attribution; the RotateFinish re-key narrowing).
The model is restored byte-identically to the pre-collapse state at
`859a480a` (which carries the sweep reconciliation, REQ-17 retraction
and ForceModify fix); `StaleMtime`/`StaleMetaHash`/`StaleSidecar` are
distinct shapes again. Evidence re-run on the restored model:
suites 70/70 both models, audit 42/42, differential clean (250 trace
pairs), shape track 9/10 + cap-bound combination as recorded, and the
partitioned series **TypeOK 16/16** (`partitioned-TypeOK-20261125-2323`)
and **Round1 20/20** (`partitioned-Round1-20261126-0156`) — including
the `AssetIdKeyCoherent`/`MetadataKeyCoherent`/`IdBudget`
consecutions. The drift rule is fully restored: regeneration is
byte-identical to the provenance core (three script gaps fixed:
sweepbatch's dupe/thumb membership rule, negation-form normalization
in assetbyid/metadatapayload). Tooling:
`tools/apalache-server.sh` + `tools/partitioned-typeok.sh`
(`just quint inductive-partitioned`), exercised end-to-end. Round 2
next: the §3.2 item-3 group (the banked reachability rows, now in
their faithful four-field forms) + the album-row conjunct per the A3
resolution, same protocol.

**Round 3 verdict (2026-11-26): `Round3 = Round2 and GuardSupport` —
inductive verification claimed under the DEFECTIVE protocol;
RETRACTED pending re-verification** (the conjunct derivations and
findings stand; the composed green is vacuous per the Round-4 STOP
record). The round loop produced
three real findings: (1) the brief's intake-resolvability form is
false on reachable states (rowless-path items via `ApiUpload` after
`ApiRemove`; torn rows via `RemoveIdOnly` + `SubmitScan`) — the true
residue is record/payload presence agreement over all of `IDS`
(`Resolvable`, `AlbumRowCoherent` generalized); (2) item 4's
"leased endpoints have rows and records" is false on reachable states
(leases on rowless destinations and torn rows; the model matches the
code) — the property lives in the finishers' guards (`MoveRowRewrite`,
`RotateFinish`), not the state; item 4's wording is a finding, not an
invariant; (3) `SweepRecheckBatchClean` is a recheck precondition, not
an invariant — the accumulation residue is
`SweepBatchEpochBound` (queued tokens never exceed the enumerated
epoch), alongside `IntakeEpochBound` (queued generations never exceed
the path's current token — the weakest sound identity-freshness form;
fresh-items-match-the-file is falsified by modify-without-submit,
which is what `WorkerSkipStale` exists for). Eager-evaluation
totality omitted: construction discipline, no state residue.
Witness-falsification pre-filter (7 witnesses) caught three bad
conjunct forms before any Apalache submission. Round 4 next: the
§3.2 item-5 group (NoLostUpload/NoPermanentStale-shaped state
forms).

**Round 2 verdict (2026-11-26): `Round2 = Round1 and the reachability
rows + AlbumRowCoherent` — inductive verification claimed under the
DEFECTIVE protocol; RETRACTED pending re-verification** (the VCGen
forall-distribution finding stands; the composed green is vacuous
per the Round-4 STOP record). 28/28 rungs ran
(`partitioned-Round2-20261126-1259.tsv`; VCs 0–24). Two measurement
corrections recorded: (1) **VCGen distributes a `forall` over a
conjunctive body** — `MetadataKeyCoherent`'s two implications are two
VCs, so the flattened counts are TypeOK 15, Round1 20, Round2 25;
every series must be checked against the server log's "VCGen
produced N" — the round-1 series had uncovered VC 19 (`IdBudget`),
now verified under Round2's stronger hypothesis (supersession, not a
patch). (2) Fragment 3 (the generations domain) had no run on the
restored model — both partitions verified green
(`20261126-typeok-frag3-p*`), completing the composed TypeOK coverage.
The parallel checker (WORKERS mode, 3 servers, `nice 10`, port
auto-selection) is committed and was exercised in a 3-wide smoke; one
concurrent-edit incident (tooling edited while a series ran) corrupted
one rung — re-run clean; discipline: no tool edits while a series is
running. Round 3 next: the §3.2 item-4 guard-support group
(resolvability, lease-held, identity-freshness, eager-evaluation
totality, batch accumulation).

```sh
quint typecheck utils/quint/inductive/inductive-proof.qnt
quint verify utils/quint/inductive/inductive-proof.qnt --main inductive_proof \
  --init initCompletion --step stepCompletion \
  --invariant TypeOK --backend apalache --inductive-invariant TypeOK \
  --server-endpoint localhost:8822 \
  > /tmp/opencode/logs/<date>-inductive-typeok.log 2>&1
```

(`TypeOK` is the `Domains`-only conjunction from §3.2 item 1.) Expected:
base-case PASS with a VC count line (spike reference: 42 VCs, ~190 s);
output must name both initiation and consecution with no counterexample. If
Apalache emits map-domain errors: the redesign is incomplete — STOP, record
the exact variable and error, return to §2. If the flag form differs, use
the exact form from §4.0 and record it here.

### 4.2 Round protocol (the iteration loop)

A **round** is: (a) select the next conjunct from §3.2 (or the violated one
from the previous round), (b) add/strengthen exactly one conjunct, (c)
**pre-filter** the candidate — falsify it cheaply first with TLC at the
reduced instance over `stepCompletion` (minutes); a conjunct that fails
there is wrong: fix it offline, never submit an untested candidate to the
Apalache loop, (d) run typecheck + the §4.1 command with `TypeOK` replaced
by `I`, (e) record: round number, conjunct changed, base verdict, step
verdict, states/VCs, runtime, and — on failure — the violating action and
conjunct.

Attribution: the VC output names the failing action; classify each
counterexample as environment, pipeline, or fault action. A phase-0
environment action means the conjunct is not environment-stable → restate
it in environment-stable form (§3.1). Diagnostic-only narrowing is
permitted as proof debugging: run consecution once with environment actions
excluded to localize a failure — but the quoted verdict is always on the
full `stepCompletion`; a diagnostic run is never quoted as a result.

```sh
quint verify utils/quint/inductive/inductive-proof.qnt --main inductive_proof \
  --init initCompletion --step stepCompletion \
  --invariant I --backend apalache --inductive-invariant I \
  > /tmp/opencode/logs/<date>-inductive-r<N>.log 2>&1
```

Iteration rule: counterexample names action A and conjunct C →
strengthen C (or add C's missing support from §3.2 items 4–5) → next round.
Forbidden moves: narrowing an action guard, capping a counter, removing a
`stepCompletion` branch, touching the goal predicates. Any of these is STOP

- report, not a fix.

### 4.3 Stopping criterion (no counterexample / all VCs discharged)

Done iff in one run: initiation PASS **and** consecution PASS (output names
both, VC counts > 0, no counterexample trace) **and** §5 implication PASS.
Otherwise continue rounds. Hard stop: 20 rounds without converging to a
smaller failure set (last 5 rounds each fail on a different conjunct with no
repeats fixed) → STOP, record the failing VC set, go to §8 fallbacks.

### 4.4 TLC alternative

TLC is the fallback when Apalache stalls on a round (not a replacement for
the inductive check — TLC cannot do induction). Do **not** point TLC at
`initI`: its draw space is the product of the §2.1 domains and TLC would
never enumerate it (see the §5 budget note). Point TLC at a _bounded drawn
family_ instead, as the shape track did:

```sh
quint verify utils/quint/inductive/inductive-proof.qnt --main inductive_proof \
  --init <family init or a pinned witness state> --step Skip \
  --invariant CompletionInvariant --backend tlc \
  > /tmp/opencode/logs/<date>-inductive-tlc-impl.log 2>&1
```

(`Skip` stutter makes this a finite state-property check over that family's
states at reduced bounds.) Expected: `[ok] / No violation found`, queue 0,
complete depth. Use only for anti-vacuity spot checks and per-family
soundness, never as the inductiveness argument or the §5 implication.

### 4.5 Core↔merged differential (standing gate, run after Phase 2)

**Status (recorded 2026-11-23): harness landed and green.**
`tools/differential.py` pairs seeded `quint run --mbt` traces of both
models at identical bindings (path-complete 5-path instance with the
reduced HASHES/SMALL — the 3-path instance is not simulator-runnable:
environment actions evaluate their `nondet` preambles before the
`p.in(PATHS)` guard, `QNT507` on a selected out-of-instance path; Apalache
is unaffected). Recorded gate run: 20 seeds × 100 traces × 10 steps —
**no divergence across 2000 trace pairs (22,000 state pairs)**, action
sequences and goal-relevant projections identical everywhere; 5108
state pairs differ only in asset-id values / allocation cursor (the
SCOPE-17 quotient, not a divergence). Mutation catches proven (a flipped
write and a sentinel swap both fire at the right step).

**Regime (F1).** The identity claim holds below epoch saturation. At
`G = 7` a saturated path coalesces intake items whose generations
straddle the bound, changing intake cardinality and the enabled set —
that is SCOPE-18's "extra work" allowance, not a rewrite delta (verified:
the same seeds at `GEN_LIMIT = 1000` give 100/100 identical traces). The
gate therefore runs a saturation-free horizon (`--max-steps 10`,
measured max token 5) and classifies any saturated batch out of regime.

**Coverage note.** Random-walk coverage is not exhaustive: at the 10-step
horizon 13/20 seeds never select the fault and sweep-removal actions;
the deep action set is covered by the `GEN_LIMIT = 1000` companion run.
The gate re-runs after any later change to either model; it is the
semantic half of the core↔merged bridge, the 70-run suite the assertion
half. Toolchain lesson (F3): `quint typecheck` cannot catch a syntax
error inside an imported module (the parser silently repairs an
unbalanced block at the next top-level declaration — observed on
`ForceModify`); the audit's `quint parse` checks are the structural gate.

Harness design details: pair only identical
`--seed/--n-traces/--max-samples/--n-threads` (all samples of one
invocation share the simulator seed stream — F4);
`Converged`/`AspectsAligned` are compared via a Python port of the
source definitions over both sides' decoded states (F5); the core's
extra `contentHash.in(HASHES)` dupe guard (slice 6) is redundant under
the value domains (F6).

## 5. Goal implication

Prove `I => CompletionInvariant` as a state-property check (no temporal
content: every `I`-state at phase-2 quiescence satisfies the goal):

```sh
quint verify utils/quint/inductive/inductive-proof.qnt --main inductive_proof \
  --init initI --step Skip --invariant CompletionInvariant --backend apalache \
  > /tmp/opencode/logs/<date>-inductive-impl.log 2>&1
```

Expected result: PASS / no violation (Apalache), or per §4.4 the TLC form
with `[ok] No violation found`, queue drained, complete depth. Binary:
PASS → the theorem's clause 3 holds; violation → the counterexample is an
`I`-state violating the goal, so `I` is too weak: add the missing conjunct
(one round, §4.2) and re-run §4.2 + §5. A passing implication with a failing
inductiveness (§4.2) proves nothing alone — quote only all three together.
Budget note: `initI` draws the product of the §2.1 domains — astronomically
large for TLC. Use Apalache here (symbolic); do not run TLC on this check.
The cost is priced in A4 (§4.0) before Phase 3; if over budget, batch or
split the implication per conjunct group before entering rounds. Stop rule:
30 minutes wall → go to F2.

### 5.1.1 The vc=0 counterexample was a universe-modeling bug, not a strengthening need (2026-11-29)

Decoded the vc=0 counterexample concretely: the post-state contained an
ALBUM row with `sidecar = 1` — outside `METARECORDS`, whose album branch
hard-coded `assetHash/modified/fileSize/sidecar = 0`, while `RotateFinish`
writes the file's identity fields into the album row. The fix: widen
`ALBUM_METARECORDS`'s album branch to vary the four identity fields like the
media branch (|U| ≈ 2.6k record shapes). Differential: no divergence across
2000 paired traces; audit 42/42. The three vc=0 repair rungs re-run at 28 GB
(16 GB OOMs on the heavier metadataPayload encoding — the widened universe
makes that setOfMaps ~5× heavier).

Re-classified the rest of the red inventory with the same decode protocol:
vc=8 and vc=10 counterexamples' decoded pre- AND post-states satisfy their
checked conjuncts entirely (sweepBatch all in `{-1}∪0..7`; unprocessable ⊆
PATHS) — the apalache#3509 artifact family. The Round-1 "VC 15 violated"
cell likewise: its counterexample's pre-state had `nextAssetId = 5` outside
IDS — a pre-state violating IdBudget, impossible under a sound pre-state
encoding. Net: of the original red cells, only vc=0 was a real model bug
(now fixed); vc=9 and the rest are checker artifacts (documented upstream);
vc=3 is the divergent class (apalache#3508; the fix candidate verified to
resolve it but with a translation regression of its own, handed to the
other thread).

### 5.1.2 Final TypeOK grid disposition (2026-11-29, evening)

The widened-universe vc=0 cells are checker-infeasible: 16 GB OOM, 28 GB
silent death, 40 GB connection dropped (the METARECORDS fold expansion +
the setOfMaps membership over ~2.6k record shapes — the same
fold-built-universe cost term as apalache#3508/#3509; more upstream
evidence). Disposition: **hand-evidence class**, like vc=9. The source
argument: every `metadataPayload'` assignment constructs its record from
in-universe fields — RotateFinish copies the file's identity fields (each
bounded by FILESTATES) and preserves the aggregates (in-bounds by the
pre-state); the other writes are frames or puts with in-bounds values.
Recorded as a distinct evidence class, not a checker green.

**Final TypeOK preservation state:**

- 13 conjuncts: checker-green over all 372 transitions (the series).
- vc=0: holds by source inspection under the widened (correct) universe;
  the checker cell is infeasible at ≤40 GB (this section).
- vc=9: holds by source inspection; the checker's t72 verdict is the
  apalache#3509 artifact.
- vc=3: divergent on stock (apalache#3508); the fix candidate resolves it
  on the narrow universe (holds, 877 s) — the wide cell OOMs at 40 GB
  (this section); the translation regression is gone and detection is
  intact (this section).

The vc=0 widening stays in the model (it is the correct invariant content;
the differential passed). Consequence to watch: every future rung's
pre-state carries the heavier METARECORDS expansion — the Round-2+ rungs'
affordability must be re-measured before scheduling.

### 5.1.3 Widening-cost de-confounding (2026-11-30): vc=1 t0-99 OOMs at 24 GB on both lanes

Stock held vc=1 t0-99 in 29 min against the _narrow_ universe. Against the
_widened_ universe the same rung OOMs at 24 GB after ~1 h of solving — on
stock 0.62.4 and on the fix build alike (fix OOM 59 min, stock OOM 67 min;
identical signatures). The heaviness is the widening's cost (~2.6k record
shapes through the setOfMaps membership), not a fix regression: on equal
footing both lanes die identically. Consequence: heavy cells are infeasible
at 24 GB widened on either lane — the remaining cross-checks (vc=3's row,
the broken-model detection rung) run solo at 40 GB, one rung per fresh
server.

**Fix-build cross-check battery (2026-11-30, new tip `baf5e414c`): ADOPTED.**
The rebuilt fix passes every rung that can run at available resources:

- fixture detect control: detects (2 s); repro-unbounded: holds (330 s) —
  the #3508-class divergence stays fixed;
- the fix-v1 translation regression is GONE (vc0-t100-199 translates and
  runs; its resource death matches stock's infeasibility signature);
- vc=3 t0 narrow universe: **holds checker-green in 877 s** — the grid's
  last cell proven on the narrow universe;
- detection power intact: narrow vc0-t100-199 **violates in 484 s**, and
  the decoded counterexample is exactly the diagnosed gap (post-state
  album row, sidecar = 1) — same shape as the base build's;
- widened-universe heaviness de-confounded (§5.1.3): identical OOMs on
  both lanes — not a fix cost.

### 5.1.4 The 5 h shot failed: widened vc=3-t0 OOMs at 40 GB (2026-11-30)

Clean heap OOM at the full 40 GiB max — the widened vc=3 cell is
infeasible at every heap this box can give a solo solver (16/24/28/40 GB
all die; 90-min and 5-h caps both exhausted). Final TypeOK preservation
state:

- 13 conjuncts: checker-green over all 372 transitions (the series).
- vc=0: holds by source inspection under the widened universe;
  checker-infeasible at ≤40 GB (§5.1.2).
- vc=3: **holds checker-green on the narrow universe (fix lane, 877 s)**;
  the widened cell is checker-infeasible at ≤40 GB (this section) —
  same evidence class as vc=0. The pre-state encoding cost (fold-built
  record universes through setOfMaps memberships) is the binding
  constraint on both lanes alike, not the fix.
- vc=9: holds by source inspection; the checker's t72 verdict is the
  apalache#3509-class artifact.

### 5.1.5 Round-2 run plan: widened-first, narrow fallback (2026-11-30)

Order: attempt each cell on the widened universe first (it is the real
target); on failure, retry the same cell on the narrow universe. The
narrow retry disambiguates: narrow-holds + wide-OOM = encoding cost;
narrow-violates = real model bug. Excluded from the wide series up front
(known-infeasible): TypeOK vc=0 (all batches), vc=3 (all batches —
narrow hold recorded), vc=1 t0-99/t300-371 (OOM wide, narrow greens
carried), vc=1 t100-199/t200-299 (cap-truncated even narrow — signal
only). The wide series owes Round 2's five new conjuncts (VCs 20–24:
the four reachability rows + AlbumRowCoherent) over the four batches,
plus one VC-15 retest for artifact reclassification. Calibration probe
result (2026-11-30): AlbumRowCoherent t0-99 wide OOMs at 40 GB — the
cheapest new conjunct is infeasible widened, so the remaining wide
batches go straight to narrow retries rather than burning long caps.
VCGen produced exactly 25 conditions on the Round2 run, confirming the
flattened VC count (15+5+5) and the 20–24 index mapping for the new
conjuncts (mapping assumption — see §5.1.6 for the ongoing verification). Narrow fallback result (2026-11-30): the same cell **holds
checker-green narrow in 1662 s** (`state invariant 24 holds`) — narrow-holds

- wide-OOM = encoding cost, not a model bug. First Round-2 cell green
  (narrow). Narrow t0–99 column complete (2026-11-30): VCs 20–23 all hold
  checker-green narrow, 1634–1686 s each — every new Round-2 conjunct
  green on the first batch (ATTRIBUTION SUSPENSE — see §5.1.6).
  Remaining: narrow batches t100–199,
  t200–299, t300–371 for VCs 20–24, then the VC-15 artifact retest.

### 5.1.6 Mapping triangulation and the id-5 escape (2026-12-01)

VC 20 (assumed: DupeCompleteRowAll) violated on t100–199 and t200–299
narrow; VCs 21–24 held both batches (21–23 also held t200–299; VC 24
t200–299 was killed by the job cap, no verdict). Decoded t200–299
witness: pre-state mechanically verified against ALL 25 Round-2
conjuncts (all domain keys, row predicates, KeyCoherent, IdBudget at
the 4-record boundary, all four rows, AlbumRow; intake's 550 items and
all metadata rows inside the narrow universes element-wise) — a
legitimate Round-2 state. The step is a real pipeline allocator
(WorkerApplySuccess shape: coherent record+payload+dupe writes, intake
consumed) firing with all four media slots occupied and the album
absent (`nextFreeId` returns 5, outside IDS); post has id 5 everywhere.
Only `init` creates the album row and `WorkerApplySuccess` has no album
guard, so post-DbLoss rebuilds reach this corner — leaning model/scope
gap (IDS quotient assumed album+3 slots suffice), not pipeline bug.
Reachability-from-init probe and source corroboration still queued.
Mapping triangulation on t200-299 narrow (INV=Round2): states 0, 19, 20
violate (9/27/23 min); states 3, 4, 5 hold (genuine UNSAT completions,
60–80 min — the SMT-timeout string is distinct, so these are real, and
all campaign "holds" greps only match the genuine string).
Soundness control RESOLVED: stock violates the identical state(20)
rung in 1400 s (fix: 1404 s) — both lanes agree, so the fix is
exonerated (no spurious SAT; the sharing change is sound on this
class). What remains is a pure mapping/content puzzle: VCGen
`splitInv` preserves order and Quint's compiled TLA+ keeps source
order, yet the decoded posts satisfy the assumed conjunct. Either way,
the escape itself is genuine: its post violates IdBudget + four
TypeOK domains under every candidate mapping, so both lanes'
violations stand as a real Round-2 gap. Until the mapping is resolved,
ALL Round-2 VC 20–24 verdicts stay flagged unattributed (the narrow
t0–99 column may re-prove already-green TypeOK domains rather than the
new conjuncts).
Hygiene amendment (from this episode): every new invariant gets a
mapping rung (known-violator fingerprinted per index) before any green
is recorded; VCGen counts are necessary but not sufficient. ITF traces
are copied per rung immediately (shared server out-dirs overwrite).
Superseded by §5.1.8: single-conjunct BOTH flags (`--invariant C`
`--inductive-invariant C`) instead — the mapping problem disappears
when each rung checks exactly one conjunct under its own assumption.
All §5.1.5-era R2 VC 20–24 verdicts are VOID for attribution (kept as
cost data only); the narrow t0–99 column is redone self-labeled.

### 5.1.8 What `--invariant` actually governs (2026-12-01)

The five "single-conjunct" redo runs (INV=C, inductive=Round2, no
filter) all reported `state invariant 0 violated` — and the decoded
Album post satisfies AlbumRow. The client log gives it away: step [2/3]
says "preserves the inductive invariant 'Round2'". Quint checks
preservation of the FULL `--inductive-invariant` in consecution no
matter what `--invariant` says (that flag governs initiation); with no
invariantFilter, all 25 VCs are checked and the first-found violation
is reported. So those five runs were full-Round2 consecution checks,
each finding a VC#0 (metadataPayload-domain) hit on t0-99 narrow — the
decoded one is an album row with `itemCount = -1`, outside the narrow
universe. Second genuine finding class (needs a stock twin + source
corroboration: which t0-99 transition drives an album aggregate
negative, and does the pipeline guard it?).
The airtight protocol, used from here: `--invariant C`
`--inductive-invariant C` (SAME single conjunct, no filter). Holds
transfer soundly (C-states ⊇ Round2-states, since C is a Round2
conjunct); violations are decode-validated (pre ⊨ Round2 ⇒ genuine,
else spurious-discarded). Exactly one VC exists per run, so `state(0)`
is forced — self-labeling with no mapping input at all. (Cost note:
weaker pre-state assumption = larger search space; 40 g + caps, and
the narrow t0–99 column, already costed, goes first.)
Old R2 VC 20–24 verdicts: VOID (kept as cost data). Triangulation
holds/violations: VOID for attribution EXCEPT the two decoded escapes,
which are genuine Round2 gaps (label-free: posts violate IdBudget +
TypeOK domains under every candidate mapping). The mapping question
itself is retired — never answered, no longer needed.

Source-code end of the mapping puzzle. VCGen `splitInv` preserves order
and Quint's compiled TLA+ keeps source order (`((((Round1 ∧ Dupe) ∧
Meta) ∧ Path) ∧ Conv) ∧ Album`), so VC #20 should be
DupeCompleteRowAll — yet both decoded witness posts satisfy Dupe on all
three rows while both lanes report violation. Exhausted alternatives:
HASHES confirmed `{0,1}` in the compiled spec; ITF raw values confirm
the decode; the violated SMT logs are 76-byte stubs; the pass-dump
files are not written in server mode; VCGen counts match exactly (25).
The residue: EITHER the Inliner (which runs before VCGen with
`keepNullaryMono`) reorders the inlined conjunction somewhere the
source does not show, OR the filter addresses a different slot than
VCGen order. Deciding between these from the source is uneconomical —
and unnecessary. New rule: every Round-2 rung uses a SINGLE-CONJUNCT
`--invariant` (the conjunct val itself) with `--inductive-invariant
Round2` and NO invariantFilter. One VC exists, so `state(0)` can only
address it: verdicts are self-labeling by construction, while the
pre-state keeps assuming full Round2 (same consecution strength as
before; initiation of the single conjunct from initCompletion is
concrete and cheap). Same rung count as before (one rung per conjunct
per batch was already the shape); the narrow t0–99 column is redone
this way, then the remaining batches. Queued behind the stock control
(one solver at a time); launches when it resolves.

## 6. Test points per step (binary summary)

| Step                         | Command                                                                                    | Pass                                                                         | Stop                                                                                                                           |
| ---------------------------- | ------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| 0 control                    | §4.1 command against the **unmodified** copy                                               | fails (map-domain errors or initiation counterexample on totality conjuncts) | passes initiation+consecution → representation already encodable; skip to §3                                                   |
| 0 pre-flight                 | A1–A6 (§4.0)                                                                               | all recorded; A3 disposition decided                                         | A3 unresolvable → STOP; A4 over budget → batch/split §5 before Phase 3                                                         |
| 1 slice _k_ (7 slices, §2.2) | `quint typecheck .../entry-canonical.qnt`                                                  | no `QNT` error                                                               | any error → fix slice, do not proceed                                                                                          |
| 1 slice _k_                  | `quint test .../entry-canonical.qnt`                                                       | count equals recorded baseline (expect 70/70)                                | count differs → revert slice                                                                                                   |
| 1 dupe decision              | §4.1 command                                                                               | Apalache accepts the encoding                                                | rejects sets → boolean-matrix fallback, re-run slice tests once                                                                |
| 2 epochs                     | `grep -n "generations.get(.*) + 1" inductive-core.qnt` empty; typecheck; suite count equal | all three hold                                                               | any fails → fix, do not proceed                                                                                                |
| 2 witness                    | pinned saturated-comparison `quint run`                                                    | run passes, comparison observed                                              | unobservable → STOP, saturation semantics unsound                                                                              |
| 2→3 differential             | §4.5 paired runs                                                                           | no divergence                                                                | divergence → fix codemod or file model delta, re-copy, re-run slice tests                                                      |
| 3 round N                    | §4.2 command                                                                               | base PASS + step PASS                                                        | new failing VC → next round per iteration rule                                                                                 |
| 3 hard stop                  | round count                                                                                | ≤ 20 rounds and failure set shrinking                                        | else STOP → §8                                                                                                                 |
| 4 implication                | §5 command                                                                                 | PASS / no violation                                                          | violation → one §4.2 round, re-run §4.2 + §5                                                                                   |
| final                        | all of §4.2 (final `I`) + §5                                                               | both PASS in the same revision                                               | quote only the triple (§1 clauses 1–3) with instance, bounds, and assumption statuses verbatim (A5) plus the result chain (§1) |

Regression gate throughout: the 70-run suite on `inductive-core.qnt` stays green
after every edit; `just quint check` / `just quint test` on `pipeline/`
are untouched and must stay green (they do not cover the new directory).
After Phase 2, the §4.5 differential joins the gate: it re-runs after every
later edit to either model.

## 7. File layout and gates

New directory `utils/quint/inductive/` (mirrors the `utils/quint/local/`
precedent: keeps the closed-world `specs`/`step` gates, SCOPE catalog,
traceability, and docs run counts pinned to `pipeline/`):

- `utils/quint/inductive/inductive-core.qnt` — module `inductive_core`: the
  total-map + epoch-token redesign (§2). Starts as a byte copy of
  `pipeline/merged.qnt` (including its runs, so `quint test` is the
  regression gate), then the 7 slice commits. Generated or mirror-checked
  per the §2.2 drift rule — it is a derived artifact of `merged.qnt`, never
  an independent model.
- `utils/quint/inductive/inductive-proof.qnt` — module `inductive_proof`: imports
  `inductive_core` at the reduced instance (one import site), defines
  `TypeOK`/`Domains`, `I`, `initI`, and the implication plumbing (§3–§5).
- `utils/quint/inductive/entries/` — reserved for the canonical-bounds
  import if the scale rung is attempted; empty until then.
- `utils/quint/inductive/tools/` — the per-table codemod scripts (§2.2
  drift rule), the standing `audit.py` invariant check (§2.4 test point 3),
  and the §4.5 differential harness. Committed; the core file is their
  output. The checker-server lifecycle (`apalache-server.sh`) and the
  partitioned inductive-invariant runner (`partitioned-typeok.sh`) live
  here too: the round-loop check protocol (§4.2 amendment) —
  `no-deadlock` via `--apalache-config`, VC batches via
  `search.invariantFilter`, transition partitions via
  `search.transitionFilter`; each partition ≤362 transitions, every
  partition rung individually recorded, the composed verdict = every VC
  of the checked invariant over every transition. `just quint
inductive-partitioned` runs it (advisory; not a merge gate).

Justfile recipe (advisory, nightly — explicitly **not** a merge gate and
changing no existing gate):

```just
# utils/quint/justfile addition (new recipe only; check/test/lint untouched)
[group('quint')]
inductive-check: _install-quint
    quint typecheck "{{ source_directory() }}/inductive/inductive-proof.qnt"
```

State in this plan and in the recipe comment: until G1 lands, the
inductive lane is advisory; `just quint check`, `just quint test`, and
the 70-run suite remain the merge-gate regression. Adding later Apalache
invocations to the recipe needs no gate change provided they stay inside
this recipe.

## 8. Fallbacks and decision gates

Enter only on the stated stop condition; each fallback has its own effort
cap and stop rule.

- **F1 — drawn-family + TLC resource tuning.** If the redesign proves
  infeasible at a specific slice (two failed attempts at the slice's test
  points), return to the shape track: split the cap-bound full
  cross-product family, raise TLC memory/time on scratch only, per-dimension
  attribution as in `.plan/quint-proof-lane-longcat.md` Learnings
  2026-11-22. Effort cap: 3 days. Stop: no new family exhausts → F3.
- **F2 — inductive step stalls past the §4.3 hard stop.** The core↔merged
  refinement question is already answered at F2 entry by the standing
  differential (§4.5), so F2's remaining work is invariant-side: re-derive
  the stalled conjunct set from the shape-track artifacts (`proof.qnt`
  families and reachability invariants), retry with per-group VC batching,
  or accept the scoped shape-track claim as the lane's output. Effort cap:
  1 week. Stop: any irreconcilable semantic delta found late → F3. (The
  model↔code link stays out of scope regardless.)
- **F3 — close the lane.** Keep the shape-track evidence, the 70-run
  suite, and this record. The honest claim remains the scoped shape-track
  sentence plus sampled execution. No further new plan documents.

Decision gate order: §2 slice failure (twice) → F1; §4.3 hard stop → F2
then F3; §2.3 second saturation aliasing → F1 (epochs are the risk point).

## 9. Effort estimate and sequencing

Phase 1 outcome record (2026-11-23):

- **7a `files`: already total.** Init writes every path
  (`PATHS.mapBy`), all 21 writes are `.set`/`.setBy` guarded into
  `PATHS` or fold over `SUBTREE_PAIRS ⊆ PATHS`, removals keep the key
  with `present: false`, no `.exclude`/key-drop site. No rewrite; the
  only `files.keys()` use is `WithinBounds`'s own totality assertion.
- **7b `generations`: landed.** `GEN_LIMIT = 7` + `satSucc` (the bound
  is named `GEN_LIMIT` in the core because `G` collides with the
  harness's `pure val G` under `import .*`, and a `const` would force
  every entry to bind it; the audit pins `GEN_LIMIT == G`). 31 bumps
  replaced; comparisons verbatim; residual `+1` grep empty.
- **7c `intake`: resolved 2026-11-23 (decision A).** The §2.1 premise
  was false: `ForceModify` bumped `assetHash`/`mtime`/`len` by +1
  unbounded and `RotateWriteSidecar` steps `sidecar` to 2 (∉ reduced
  `SMALL`). Resolution: `ForceModify` in `merged.qnt` now draws each
  field from its constant set minus the current value (change and
  in-domain both guaranteed; suite 70/70 on the fixed model), and the
  reduced instance's `SMALL` widened to `0.to(2)` in the harness import
  so `RotateWriteSidecar`'s second rotation is in-domain
  (`pipeline/entry-reduced.qnt` is another lane's vehicle and stays).
  No core rewrite was needed for `intake`: every element constructor
  now draws bounded fields (verified per site), so the
  `IntakeUniverse` conjunct holds by construction; the
  `files`/`assetById`/`metadataPayload` value sets are finite over the
  bounded field sets.
- **7d `nextAssetId`: eliminated.** `nextFreeId` quotient (10
  allocation reads; 300 → 0 token occurrences). Known non-equivalence
  in torn states: `RemoveIdOnly` can leave `assetByPath` pointing at an
  absent record, so smallest-free-record-id may alias an id another
  path still maps to — unreachable in `step`, to be covered by
  SCOPE-17 wording and an invariant-round conjunct.
- **Gate status after slice 7:** initiation PASSES (21 VCs,
  NoError); consecution blocked by assignment-analysis errors
  ("used before assigned") on `files`/`assetById` — the harness
  `Domains` still uses `keys() == DOMAIN` forms where §2.1 requires
  `setOfMaps`, and the `files` value set is unbounded (7c root cause).
  Harness staleness fixed: `nextAssetId` conjunct deleted,
  `sweepBatch` value set now `Set(-1).union(0.to(G))`. The
  `setOfMaps` Domains rewrite waits on the 7c decision.

| Phase | Work                                                                                   | Estimate  | Depends on                    | Parallelizable                                            |
| ----- | -------------------------------------------------------------------------------------- | --------- | ----------------------------- | --------------------------------------------------------- |
| 0     | Pre-flight: control spike, harness, baseline pin, A1–A6 (§4.0–§4.1 on unmodified copy) | 2–3 days  | —                             | A3/A4/A6 partly parallel                                  |
| 1     | Representation redesign, 7 slices via committed codemods (§2.1–§2.2, §2.4)             | 2–3 weeks | 0                             | slices independent across workers; integration sequential |
| 2     | Epoch tokens + comparison sites + polarity argument and G derivation (§2.3)            | 3–5 days  | 0 (joins 1 at the last slice) | no                                                        |
| 2→3   | Core↔merged differential gate (§4.5)                                                   | 0.5–1 day | 1, 2                          | —                                                         |
| 3     | Invariant rounds with TLC pre-filter (§3–§4, ≤ 20 rounds)                              | 1–2 weeks | 2→3                           | no (one conjunct per round)                               |
| 4     | Implication + quoting (§5–§6)                                                          | 0.5 day   | 3                             | —                                                         |

Total: 5–7 weeks for the reduced-instance triple. Canonical-bounds
re-run (same files, new constants) is a +2–3 day rung after Phase 4,
quoted separately. A less capable model executes strictly top-down:
finish each row's test points before the next row.
