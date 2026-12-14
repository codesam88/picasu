---
status: in-progress
type: bug
priority: high
area: backend
---

## Problem

`just backend-test` flakes at high nextest parallelism in
`backend/src/tests/eventual_consistency_stateful.rs`:
`{random,concurrent}_op_sequences_converge` fail with
`[final] row existence diverged ... left: true, right: false` — a deleted
file's row survives the final rescan. Green at `-j 4` / `-j 2` and in
isolation; CI (4 vCPUs) is green.

## Root cause (the flake)

The watcher is not running under the test harness, so a raw `fs::remove_file`
carries no intake item and no generation bump. `process_file` had already
captured its snapshot (open/hash/index) for the uploaded file; the test then
deleted the file; the flush still ran. The try-and-abort only fires when the
generation moved or the path is leased, and the old pre-flush check only fired
when `stage_index` itself returned ENOENT. So a row was minted for a gone file
after the final rescan's sweep had already enumerated, and it survived that
scan.

Reproduced deterministically with the `scan_gate` flush-boundary pause:
`backend/src/tests/scan_abort.rs::scan_dropped_when_source_vanishes`.

## Fix

`workflow::process_file` drops the snapshot at the flush boundary when the
source is gone (`aborted() || !path.exists()`), not only when `stage_index`
failed. The sweep owns removal; a scan must not mint a row for a vanished
file.

## Related: generation mint order (production, watcher enabled)

The path generation is minted when a handler runs, not when the event is
observed, so the watcher debounce can mint a stale re-index after a later
removal. Fixed separately by making the handlers order-independent:
`handle_removed_file` re-checks `path.exists()`, and the sweep uses
`path_epoch::generation_superseded` (a release is completion, not
supersession). Documented as SCOPE-19.

## Steps

1. Repro `scan_dropped_when_source_vanishes` (red pre-fix, green post-fix).
2. Full suite repeatedly at `-j 8`; stateful module at `PROPTEST_CASES=300`.
3. `SCOPE-19` notes the flush-boundary check; `operations.json` OP-1 guard.
4. Residual: the watcher-remove handle-to-flush window (see SCOPE-19).

## Reference

- `backend/src/workflow/mod.rs` — `process_file_inner` flush boundary.
- `backend/src/tasks/path_epoch.rs` — `generation_superseded`.
- `backend/src/tasks/batcher/start_watcher.rs` — `handle_removed_file`.
- `backend/src/tasks/actor/album_index.rs` — sweep enumerate/re-check.
- `utils/quint/pipeline/merged.qnt` — `SweepRecheck`, `WorkerRemoveApply`,
  `IntakePickupFileGone`.
- `.plan/perf-investigation.md` item 11 — the A-set sweep redesign (separate).
