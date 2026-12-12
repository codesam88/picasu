---
status: open
type: feature
priority: high
area: testing
---

# Event/operation coverage (quint)

## Problem

Events and operations are enumerated in
`utils/quint/pipeline/{events,operations}.json` and matched to backend markers
and model tags, but the matching has gaps and bugs: OP-10/11/12 have no
`@operation` tag in `merged.qnt`, OP-8 carries a `NO TEST` property, guards
are free text with no REQ link, and there is no reverse-coverage requirement
(every event claimant, every guarded OP tagged). The history of how the
enumeration and the sampled pipeline model were built moved here from the
original modeling task.

## Goal

Every event and operation maps to code and to the model where the model covers
it, with machine-checked matching and an explicit decision for every gap.

## Subtask

`quint-catalog-revision.md` carries the catalog bookkeeping (tags, NO TEST,
exemptions, modelled-scope statement).

## History (moved from eventual-consistency)

## Steps

- **S1 [DONE]: Map the events** — `utils/quint/pipeline/events.json` (23
  events, all established: FS/API boundary events plus 4 agreed catastrophic
  events — `WATCHER_GAP`, `PROCESS_CRASH`, `DERIVED_STORE_LOSS`, `DB_LOSS`; no
  implementation-internal steps as entries), validated against
  `utils/quint/pipeline/catalog.schema.json`, `just events-check` gate, wired
  into `check`. The `SubtreeMove` model action and the four unmodeled
  catastrophic events are resolved in
  `utils/quint/pipeline/eventual-consistency.qnt` (see Decisions); 12 TODO
  code_refs remain (implementation not built). Each entry carries
  `description`, `effects` (settled state), and `faults` (error cases with
  status). Goals and assumptions converted to the same catalog style
  (`utils/quint/pipeline/goals.json`, `utils/quint/pipeline/assumptions.json`,
  `just catalog-check`): goals G0–G4 with anchors and decision fields,
  assumptions ASS-1..7 with owner/status (model refs live in the generated
  map). the `assumptions.md` registry was removed (registry moved to the JSON
  catalog, methodology rules moved into `utils/quint/README.md`);
  `TRACEABILITY.md` was replaced by `utils/quint/pipeline/traceability.json`
  (written by `just spec-check --generate`, machine-readable only);
  `docs/eventual-consistency.md` is generated from the four JSON catalogs by
  `just docs-eventual-consistency`. Multi-file crash survey recorded:
  filesystem-first/DB-last ordering throughout, `rotate_image` the
  thumbnail-before-sidecar exception. Requirements agreed in-catalog and
  derived with gates at S10: atomic sidecar/albuminfo writes (implemented,
  gate pending); per-row thumbnail checksum (regenerate on mismatch); orphan
  `.xmp` logging on restart/scan (log-only, no action during in-flight
  mutations; log-only observation of an in-flight assign is expected); upload
  stale-tmp sweep (residue-free landing). Decisions adopted: crash-safe assign
  ordering (copy sidecar first, move, delete old); rotate ordering (sidecar ->
  thumbnail -> DB; sidecar is the rotation source of truth, present sidecar
  forces reprocess). Watcher-absent reads modeled (`ReadMissing`,
  `scanOnlyConvergenceTest` green).
- **S2 [DONE]: Establish overall goals** — The Goal and Rules above record the
  settled direction; goal candidates G0–GN were proposed there, and
  committing, queuing, or dropping each was S6. Related reading:
  `docs/briefs/inotify-filesystem-watcher.md` (watcher mechanics),
  `docs/briefs/formal-spec-enforcement.md` (enforcement pattern, ISA-worked
  example).
- **S3 [DONE]: Honor the rescan flag** — implemented. `handle_event` in
  `start_watcher.rs` checks `event.need_rescan()` and submits a full rescan of
  the affected root (`index_album_with_root("/", false, Some(mode))`); mode
  selection via `rescan_mode_for`. Covered by `rescan_event_submits_a_scan`
  and REQ-5 (status `verified` in `requirements.json`).
- **S4 [OPEN]: Recover from watcher errors** — first conclusion. The watcher
  `Err` arm only logs (`error.rs:254`). Retry plus scheduled rescan and watch
  re-establishment, so a half-watching state cannot persist silently. Same
  model-plus-code-plus-test shape as S3; not yet in `requirements.json`
  (candidate requirement under G1).
- **S5 [BACKLOG]: Audit tool (optional, deferred).** Crawl-vs-rows comparison
  (`watchmanctl audit` pattern) as the operational convergence check. Revisit
  after S3/S4.
- **S6 [DONE]: Lock the goal set and the fairness owner** (2026-11-10). G0
  committed (narrowed, code anchors, torn reads declared a non-goal); G1
  committed (conditional on quiescence plus a completed scan); G2 queued
  pending S7; G3 queued pending an inbox model or a per-route barrier gate; G4
  dropped as a goal (the 404 contract is a product decision, kept open).
  Fairness owner: rescan on the watcher's `Flag::Rescan` signal while the
  watcher is enabled (S3) plus a per-root periodic backstop that the user
  enables at regular intervals (`ASS-7`).
- **S7 [DONE]: Strategy selection** (2026-11-10). NO-WATCHER is a modeling
  baseline (the scan-only convergence runs), not an implementation option; the
  deployment target is the hybrid: watcher fast path, rescan on `Flag::Rescan`
  while the watcher is enabled, and the user-enabled regular backstop
  (`ASS-7`). Convergence bound: one backstop interval after quiescence (two
  scan cycles at most). Consequence: blocking mutating API during scans (the
  former NO-WATCHER requirement) is not imposed; what remains is
  scan-vs-assign coordination, since the rescan and backstop scans do run
  concurrently with API mutations.
- **S8 [DONE]: Encode per-root sweep.** Decided: sweep is constrained to the
  scan root. Encoded in `utils/quint/pipeline/eventual-consistency.qnt`:
  `sweepPending` is keyed by root, `ScanRoot` marks the root pending,
  `SweepRoot` prunes only that root; `perRootSweepTest` pins the isolation.
- **S9 [DONE]: Proc-scoped convergence.** Decided: `Converged` covers
  processable files only; unprocessable files are logged, not indexed.
  Encoded: `unprocessable` state, `MarkUnprocessable`, `WorkerOpenFails`
  writes nothing, and both `Converged` and `NoPermanentStale` exclude
  unprocessable paths; `failingForeverTest` pins it. The unprocessable-files
  contradiction (formerly REQ-2) is closed at the model level.
- **S10 [DONE]: Derive requirements from committed goals** (2026-11-10). 14
  open obligations in `utils/quint/pipeline/requirements.json` covering
  sidecar identity, file and directory rename, per-root sweep verification,
  the rescan signal, the periodic backstop, scan-vs-assign coordination,
  thumbnail checksum, orphan logging, tmp sweep, rotate/assign ordering,
  atomic sidecar writes, and the G2 cycle semantics (non-overlapping,
  drain-complete cycles) that make the one-interval bound well defined. Each
  carries an owner and its gate test; the channel is active again in
  `spec-check`/`catalog-check`.
- **Open backlog (no home yet):** watcher-error recovery (S4; not yet in
  `requirements.json`); missing-asset serving contract (500 today vs the 404
  contract; formerly G4 — decide 404/placeholder and derive a requirement);
  expire/interactive lanes in the spec (SCOPE-3 collapses them); `NoTornRead`
  plus worker micro-stages (model v2; the worker stays collapsed for now);
  verify walk roots never cover the derived store (ASS-4 assumed-true,
  untested — falsifier: a watcher event originating from the derived tree);
  Dylint enforcement for the skip guard (revisit with the hash short-circuit,
  if the predicate spreads past its single call site).
- **Catalog/tracking revision (open, bookkeeping):** the baseline landing left
  the tracking registries short of the code and needs one deliberate pass:
  OP-10/OP-11/OP-12 have no `@operation` tag in `merged.qnt`; OP-8 carries a
  `NO TEST` property; `specs-check` prints four `no-backing` exemptions on
  every run; there is no single modelled-scope/exclusions statement tying the
  gaps to SCOPE/ASS ids. Each gap gets a decision (tag, exempt with reason, or
  drop) recorded in the catalogs; this ticket tracks status only.
- **Album-as-assets (decision needed):** the model treats directory albums as
  membership/payload state, not assets, so a file-to-directory change at one
  path cannot be expressed (SCOPE-7 flat paths; dir-album lane out of scope).
  Recorded separately in `.plan/quint-albums-as-assets.md`.

## Decisions

- 2026-11-08: S3 and S4 accepted as the first code conclusions; audit tool
  deferred as optional.
- 2026-11-08: No Watchman adoption (C++ daemon breaks the self-contained
  shape); keep the `notify` crate and implement the recovery patterns on top
  of it.
- 2026-11-08: Event catalog lives in `utils/quint/pipeline/`, validated by a
  dependency-free `.mjs` script. Hazard fixes wait until the overview exists,
  except S3/S4 which the overflow evidence already justifies.
- 2026-11-09: Prove-first method adopted (`docs/quint-modeling.md` Strategy):
  model proves under approved assumptions plus tracked strategy requirements;
  requirements are imposed on the code after. Enforced by `just spec-check`
  (closed-world audit, generated traceability, no CI wiring).
- 2026-11-09: REQ-4 (store concurrency) resolved: delegated to redb, not
  tracked or proven — the pipeline model serializes before the store. Left
  with the REQS removal.
- 2026-11-10: Requirements derived and the channel re-enabled: 14 open
  obligations in `utils/quint/pipeline/requirements.json`, sourced only from
  committed goals. `catalog-check` enforces that a requirement derives from a
  committed goal and that every committed goal derives at least one
  requirement; `@requires` tags resolve against the registry again. All 14
  stay open until their gate tests exist.
- 2026-11-10: G2 committed. N = one backstop interval after quiescence
  (convergence by the end of the first backstop cycle that starts after
  changes stop; two scan cycles at most counting a scan already in flight),
  anchored by `boundedConvergenceTest`; conditional on the user-enabled
  backstop (`ASS-7`).
- 2026-11-10: Model hardening. Every run that settles in `Converged` now also
  asserts `NoLostUpload` and `NoPermanentStale`; the skip runs pin their
  intake states; `skipStaleTest` pins the FS_MODIFY_INFLIGHT gap
  (`not(NoPermanentStale)`); the per-root sweep runs assert the ghost is
  tolerated only while its root is pending. `boundedConvergenceTest` added as
  the G2 anchor (one backstop interval after quiescence; two scan cycles at
  most).
- 2026-11-10: S7 done. NO-WATCHER is a modeling baseline only, not an
  implementation option; deployment target is the hybrid (watcher fast path +
  `Flag::Rescan` while the watcher is enabled + user-enabled regular
  backstop). Convergence bound: one backstop interval (`ASS-7`). The former
  NO-WATCHER requirement to block mutating API during scans is dropped;
  scan-vs-assign coordination remains, because rescans run concurrently with
  API mutations in the hybrid.
- 2026-11-10: S6 done. Goals: G0 committed (narrowed to explicit
  removal/relocation plus atomic auxiliary writes, code-anchored; torn-byte
  reads declared a model non-goal), G1 committed (quiescent convergence,
  `Converged` + the runs), G2 queued (bound pending S7), G3 queued (needs an
  inbox model or per-route barrier gate; upload waits on the flush batch), G4
  dropped as a goal (the missing/in-flight serving contract becomes a product
  decision). Fairness owner: rescan on the watcher's `Flag::Rescan` signal
  while the watcher is enabled (inotify overflow, S3, unimplemented), plus a
  per-root periodic backstop that the user enables at regular intervals
  (`ASS-7`, unverified). With the watcher off the backstop is the sole
  trigger; the one-interval bound is conditional on the backstop running.
- 2026-11-09: New model `utils/quint/pipeline/eventual-consistency.qnt`
  replaces `utils/quint/pipeline/index-pipeline.qnt`: every catalog event maps
  to an action, including recovery (`ScanRoot`/`SweepRoot`, `ProcessCrash`,
  `LoseThumbs`, `DbLoss`), directory rename
  (`ExternalRenameDir`/`ApiAssignDirMove`), file rename as remove+create
  (`ExternalRenameFile`), and sidecar events carrying sidecar identity (the S8
  prescription). Per-root sweep and proc-scoped convergence encoded (S8/S9);
  bounds grow to five paths and two roots; SCOPE-6 (completed-write crash
  abstraction) and SCOPE-7 (flat directory paths) added. 32 runs green under
  `just quint-check`; the requirements channel stays dormant.
- 2026-11-09: Requirements channel removed as premature:
  `utils/quint/pipeline/REQS.md` and `utils/quint/pipeline/REQS-NO-WATCHER.md`
  deleted, no archive; `@requires` tags stripped (8 sites) and the five
  definitions they solely grounded re-tagged (`AppSidecarEdit`/`uploadTest`/
  `apiRemoveTest` → SCOPE-5, `ReadMissing` → `@exempt observer`,
  `WorkerOpenFails` → `@exempt no-backing` pending the new model).
  `utils/quint/pipeline/SCOPE.md` converted to
  `utils/quint/pipeline/scope.json` (validated by `just catalog-check`);
  `spec-check` fails any `@requires` tag while the channel is dormant. New
  requirements derive only from the proven model.
- 2026-11-09: Assumptions pruned to world-given premises (ASS-1..6); atomic
  writes, unprocessable handling, read-after-write coherence, and store
  concurrency promoted to REQs; scan exclusivity recorded as QUINT-REQ-NW-1,
  not an assumption. Spec split into state/assumptions/goal/pipeline modules
  composed with native Quint imports.
- 2026-11-09: Per-root sweep and proc-scoped convergence recorded as decided;
  encoding in the model still queued. In-flight drain for REQ-NW-1 and REQ-4
  linearization scope left as open questions, not decisions.
- 2026-11-09: Goals split into proposals (G0 safety floor, G1 quiescent
  convergence, G2 bounded, G3 read-after-write, graceful-degradation contract)
  — each needs a commit/queue/drop decision plus anchoring in the model (S6)
  before it constrains anything. Fairness ownership recorded as an open gap,
  not an assumed property.
- 2026-11-09: Plan tracks status/decisions/open questions only;
  utils/quint/pipeline/ hold content (single-source rule). Maintenance
  triggers: update on every status change or new decision/question; review
  every unowned ASS and every gateless open REQ on each step-back.
- 2026-11-09: Plan upleveled from item tracker to procedure tracker:
  Goals/Assumptions/Requirements sections point at utils/quint/pipeline/ files
  and record only status, owners, and open questions; per-item state
  (including owner/status) lives in the specs annotations. Added explicit
  curation loop (propose → human review → annotate → impose → revisit).
- 2026-11-10: Single tracker. `index-protocol-spec.md` retired (its completed
  implementation ladder and superseded contract list are in git history); the
  Dylint note moved to the open backlog. The eventual-consistency brief folded
  into this file, whose Goal and Rules now carry its content.
- 2026-11-10: Hash short-circuit removed from this branch. The implementation
  is preserved on `backup/hash-short-circuit`; the model's skip actions and
  REQ-1 remain as the contract for re-landing it with sidecar identity. Until
  then rescans reprocess and clear sidecar-derived state, so the
  sidecar-deletion hole is not in the shipped code.
- 2026-12-12: The convergence baseline landed on main (PR #237): goals are now
  G1-G4 (G0/G5 dropped), the modular specs are replaced by
  `pipeline/merged.qnt`, and the gates are `just quint check`/`test` plus the
  path-triggered Quint workflow. Older names in this ticket (`spec-check`,
  `events-check`, `eventual-consistency*.qnt`) are history; the open backlog
  above carries the current cleanup items. The album-as-assets question is
  tracked in `.plan/quint-albums-as-assets.md`.
