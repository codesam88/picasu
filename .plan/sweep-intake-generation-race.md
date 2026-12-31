---
status: done
type: bug
priority: high
area: backend
---

## Resolution (2026-12-31)

Fixed on `fix/ordering-independent-handlers`: the flush-boundary drop, the
sweep's release-is-completion rule, the metadata-only watcher removal (the
sidecar is left for a re-created media file), and a shared index/remove
cleanup so a removal suppressed by a newer submit still happens. Watcher
delivery is covered by e2e (`fs_remove`/`fs_move`). The remove-path redesign
is written up in `.plan/watcher-remove-metadata-only.md`.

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
removal. Fixed by making the handlers order-independent: the removal is
metadata-only (the sidecar is left for a re-created media file), the index
lane performs the same cleanup when it finds its path gone, and the sweep uses
`path_epoch::generation_superseded` (a release is completion, not
supersession). Documented as SCOPE-19.

## Steps

1. Repro `scan_dropped_when_source_vanishes` (red pre-fix, green post-fix).
2. Full suite repeatedly at `-j 8`; stateful module at `PROPTEST_CASES=300`.
3. `SCOPE-19` notes the parallel-handler strategy; `operations.json` OP-1
   guard.
4. Residual: the debounce mint-time ordering (see SCOPE-19).

## Delivery coverage (e2e)

The backend harness never starts the watcher, so the inotify delivery path is
covered only in e2e. Added the mid-scenario `fs_remove` / `fs_move` UI-DSL
verbs (plus `api.response poll: true` for asynchronous delivery) and two
scenarios: `watcher-external-delete-converges` (watcher on; no rescan) and
`watcher-off-sweep-converges` (watcher off; the sweep prunes).

## Reference

- `backend/src/workflow/mod.rs` — `process_file_inner` flush boundary.
- `backend/src/tasks/path_epoch.rs` — `generation_superseded`.
- `backend/src/tasks/batcher/start_watcher.rs` — `handle_removed_file`.
- `backend/src/tasks/actor/album_index.rs` — sweep enumerate/re-check.
- `utils/quint/pipeline/merged.qnt` — `SweepRecheck`, `WorkerRemoveApply`,
  `IntakePickupFileGone`.
- `.plan/perf-investigation.md` item 11 — the A-set sweep redesign (separate).
