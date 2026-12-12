---
status: in-progress
type: meta
priority: high
area: testing
---

# Eventual consistency (program meta-task)

Original modeling direction for the index pipeline: enumerate events and
operations and match them to the code, sample the pipeline model, then prove
convergence and impose the derived requirements. This file tracks the goal and
its open items; the enumeration history lives in
`quint-event-operation-coverage.md`.

## Goal

Prove the index pipeline: every filesystem and API event converges the redb
projection (rows plus derived artifacts) to the filesystem, reads of missing
or in-flight assets degrade gracefully, and the UI presents each consistency
gap honestly instead of as authoritative data.

Verdicts (S6/S7, 2026-11-10; catalog `utils/quint/pipeline/goals.json`):

- **G0 [COMMITTED] — safety floor**, narrowed to what is evidenced: the index
  removes or relocates an asset only in response to an explicit user action,
  and auxiliary/derived writes are atomic. Anchors:
  `thumbnail.rs:write_atomically`, `sidecar_edit.rs:write_bytes_atomically`,
  `xmp_write.rs:write_sidecar_content`. Torn-byte reads are an explicit
  non-goal of this model; the `API_READ_*` faults track serving behavior.
- **G1 [COMMITTED] — quiescent convergence**, anchored to `Converged` and the
  33 runs (`utils/quint/pipeline/eventual-consistency-goal.qnt`). Conditional
  on quiescence plus a completed scan; the scan premise is owned by the
  periodic backstop below.
- **G2 [COMMITTED] — bounded convergence.** N = one backstop interval after
  quiescence: convergence by the end of the first backstop scan cycle that
  starts after changes stop (two scan cycles at most counting a scan already
  in flight). Anchored by `boundedConvergenceTest`; holds while the user
  enables the backstop (`ASS-7`).
- **G3 [QUEUED] — read-after-write.** The upload path waits on the flush
  batch; assign and delete have no verified barrier. Needs an inbox-lag model
  or a per-route barrier gate.
- **G4 [DROPPED as a goal]** — the missing/in-flight serving contract is a
  product decision, not a provable property. Kept open in the backlog and in
  the `API_READ_*` faults.

**Fairness owner (decided):** two scan triggers. (1) A rescan on the watcher's
`Flag::Rescan` signal (inotify overflow, S3) repairs known gaps; it exists
only while the watcher is enabled. (2) A per-root periodic backstop scan,
which the user enables at regular intervals (`ASS-7`) and which supplies G2's
bound. With the watcher off, the backstop is the sole trigger. REQ-5 and REQ-6
track the two triggers; REQ-7 tracks scan-vs-assign exclusion.

## Scope

The pipeline covers filesystem inputs (watcher plus scans) and API mutations
that run while indexing is in flight (assign-album and directory moves,
upload, delete). The redb index is a rebuildable cache; the filesystem is the
source of truth (`docs/design.md`). Presentation states (skeleton, dimmed
stale, tombstone, retry) are part of the goal; visual design is not.

## Rules (settled)

These constrain the design; they are not assumptions about the world.

1. Watcher plus periodic rescan, never watcher alone. The rescan interval is
   the documented upper bound on convergence.
2. Debounce and order submissions; a change observed mid-pipeline supersedes
   queued state, never applies over it (generation counters; stale items are
   dropped, never applied).
3. Reads never observe partial writes (temp file plus rename, or immutable
   content-addressed paths). A torn read is corruption, not staleness.
4. Presentation distinguishes no-data from stale-data: skeleton only on first
   load, keep and mark old content on refetch, explicit error/retry and
   tombstone states.
5. Stale values must look stale where acting on them matters.

## Status (2026-12-12)

- Baseline: the Round4 inductive convergence proof at PATHS=3 and PATHS=4 is
  merged on main (PR #237). It is conditional on ASS-3/6/7 and
  SCOPE-2/6/13/17/18, proves quiescent safety over the model, and is
  instance-bounded; liveness/fairness stays out (ASS-6 partial).
- Pipeline model consolidated: `pipeline/merged.qnt` replaces the six modular
  specs; gates are `just quint lint/check/test/selftest` plus the
  path-triggered Quint CI workflow. Requirement ids run REQ-1..18 (REQ-17 move
  retraction, REQ-18 lock-order).
- Event/operation enumeration and catalog matching still have gaps and bugs;
  tracked in the child plans below.

## Open items

- `quint-event-operation-coverage.md` (open): event/operation enumeration and
  matching to code and model; carries the S1-S10 history.
- `quint-catalog-revision.md` (open): catalog bookkeeping — OP tags, OP-8 NO
  TEST, exemptions, modelled-scope statement.
- `quint-albums-as-assets.md` (backlog): whether directory albums are assets.
- `quint-mbt-driver.md` (open): model-based testing driver.
- Backend defects found by the proof work: `dir-album-ghost-overwrite.md`
  (open), `sweep-intake-generation-race.md` (open, high).
- Open questions with no child plan: watcher-error recovery (S4),
  missing-asset serving contract (formerly G4), ASS-4 derived-store
  disjointness, and the full-model `quint verify` bake-off (Apalache vs TLC).

## Method

Prove first, impose after (`docs/quint-modeling.md`, Strategy). The model may
lean only on approved assumptions plus the registered scope delimiters;
anything else is a hidden assumption and blocks the merge. Enforced by
`just spec-check` over committed files (machine-readable
`@assumes`/`@requires`/`@scope` tags, registries in
`utils/quint/pipeline/assumptions.json`, `utils/quint/pipeline/scope.json` and
`utils/quint/pipeline/requirements.json`, generated
`utils/quint/pipeline/traceability.json` map) — node only, deliberately not
CI-wired. Requirements are not reverse-covered by model tags: they derive from
committed goals and are gated by implementation tests. Human judgment keeps
three jobs: strategy choice, assumption and goal correction, and the soundness
review of each classification.

### Curation loop (how new items enter and stay honest)

1. **Propose**: new ASS/SCOPE with owner, status, and a falsifier (ASS) or
   gate (REQ); speculative items stay out of `utils/quint/pipeline/` until
   reviewed.
2. **Human review**: approve, reword, or reject. Unapproved content never
   merges — `just spec-check` fails untagged definitions and unregistered IDs,
   but only a human judges truth.
3. **Annotate**: tag the model elements (`@assumes`/`@requires`/`@scope`); the
   generated `utils/quint/pipeline/traceability.json` map must stay green.
4. **Impose**: a REQ moves `open` → `imposed` → `verified` only with a live
   gate; a gate is code plus a test that fails without it.
5. **Revisit**: every step-back re-examines unowned ASS, gateless open REQs,
   and SCOPE items whose justification no longer holds; findings become open
   questions or new steps, never silent drift.

## Requirements

Derived registry: `utils/quint/pipeline/requirements.json` (REQ-1..14), all
`open` — obligations derived from committed G0/G1/G2, each with an owner and
the gate test that would impose it. `just catalog-check` enforces the
derivation direction: only committed goals may source a requirement, and every
committed goal must source at least one. `@requires` tags resolve against the
registry again (none are needed today: the model prescribes the behaviour
rather than assuming it). A requirement moves `open` → `imposed` when its gate
test exists and `verified` when that gate is green. REQ-1 is conditional: the
hash short-circuit is not in the current tree, so rescans reprocess and clear
sidecar-derived state; the requirement covers re-enabling it. The 2026-11-09
removal stands as history: the earlier registry was filed before any
requirement had model evidence.

## Assumptions

World-given premises live in `utils/quint/pipeline/assumptions.json` with
their formal elements in
`utils/quint/pipeline/eventual-consistency-assumptions.qnt` — nothing is
restated here. Each entry there carries owner and status; model refs come from
the generated traceability map. This plan tracks only the open findings
(unowned or unverified premises), which live in the open backlog — not in a
shadow registry here.

## Maintenance

Single source rule: `utils/quint/pipeline/` holds content (assumptions, scope,
catalogs, mapping); this plan tracks status, decisions, and open questions
only. No prose duplication — point at files.

- Update triggers: every status change, every new decision, every new open
  question. Never claim done without the gate green (`just spec-check`,
  `just catalog-check`, `just quint-check`, `just events-check` as
  applicable).
- Review trigger: any ASS without a verified owner gets revisited on every
  step-back; unowned items are findings, never background.
- SCOPE items live in `utils/quint/pipeline/scope.json` with bound, why_safe,
  and lifting step; a scope item whose justification stops holding becomes an
  open question here.

## Out of scope

- Apalache/TLC, Shuttle, DST, Loom, Kani, Stateright.
- Visual or UX design of the presentation states (states themselves are in
  scope).
- Changing the single-binary, self-contained deployment shape: no Watchman
  daemon or other external services (see brief).
- CI wiring for `just spec-check` (deliberate: just rule only, for now — see
  Method).
