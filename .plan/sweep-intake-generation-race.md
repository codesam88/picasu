---
status: open
type: bug
priority: high
area: backend
---

## Problem

`just backend-test` flakes at high nextest parallelism (observed at the 8-wide
default on an 8-core box) in
`backend/src/tests/eventual_consistency_stateful.rs`:
`{random,concurrent}_op_sequences_converge` fail with
`[final] row existence diverged ... left: true, right: false` — a deleted
file's row survives the final rescan. Green at `-j 4` / `-j 2` and in
isolation; CI (4 vCPUs, nextest default 4) is green. Reproduced on `ef5bde64`
before the unsafe-elimination work, so it is not a regression from that
branch.

## Mechanism

`sweep_stale_asset_paths` (`backend/src/tasks/actor/album_index.rs:590`)
enumerates `ASSET_BY_PATH` rows whose file is missing, then re-checks each
candidate before pruning:

- skip when `path_epoch::current_generation(path) != generation_at_enum`;
- skip when `path_epoch::is_busy(path)` (exact or ancestor lease);
- skip when the file exists again.

The intake releases a path's generation *after* processing
(`backend/src/tasks/queue/worker.rs:204`). Under load, a release lands in the
enumerate → re-check window; the sweep reads the changed generation as a
supersession and skips the prune. The test's single final rescan then observes
the stale row. At low parallelism the intake drains before the sweep, so the
generation is already `None` at enumeration and the prune proceeds.

## Goal

A missing-file row is pruned by the scan that observes the file missing, even
when the intake for that path completes concurrently. Convergence must not
depend on the runner's parallelism.

## Steps

1. Reproduce deterministically: a focused harness that holds the intake
   generation across the sweep's enumerate → re-check window (or a lease /
   `PROPTEST_CASES` fixture) and fails today.
2. Fix the guard: distinguish "a newer submit superseded this path" from "the
   intake completed and released the generation" (for example a monotonic
   submit count checked against the last-completed generation), or
   re-enumerate / re-check after the intake drains. Keep the `is_busy` lease
   semantics unchanged.
3. Regression test: the repro fails before and passes after; run the two
   proptests repeatedly at `-j 8`.
4. Align `docs/eventual-consistency.md` and `utils/quint/pipeline/` if the
   convergence contract or the `WorkerSkipSuperseded` / sweep assumptions
   change.

## Open questions

- Does the fix belong in the sweep guard, or should the scan job wait for the
  intake to drain before the sweep (barrier scope)?
- Is a generation release a supersession? The model's `WorkerSkipSuperseded`
  and the sweep assumptions must stay consistent with the code.

## Reference

- 2026-12-12: CI backend job failed once on PR #237 head `8cf00154` with the
  same signature (`[final] row existence diverged` in
  `concurrent_op_sequences_converge`). Local `just backend-test` and a local
  `-j 8` run were green, so the flake is timing/parallelism shaped.
- `.plan/eventual-consistency.md` — scan-vs-assign coordination (REQ-7) and
  the convergence bound.
- `backend/src/tasks/path_epoch.rs` — generations, leases, `superseded`.
- `backend/src/tasks/queue/worker.rs` — intake generation release.
- `.plan/perf-investigation.md` — earlier full-suite hang notes for the same
  test.
