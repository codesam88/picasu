---
status: done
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

## Root cause

The path generation is compared as a proxy for event order, but it is minted
when a handler runs, not when the event is observed. The watcher debounce
(`submit_to_debounce_pool`, 1 s) mints the index generation at timer-fire time
(`submit_watcher_index` -> `next_generation`), so a create/modify followed by
a delete inside the window mints the removal first and the stale re-index
second:

```
t=0.00 Create(P)  -> pool[P] = t0                 (no generation minted)
t=0.10 Delete(P)  -> next_generation(P) = 1        (removal enqueued)
t=1.00 timer     -> next_generation(P) = 2        (stale index enqueued)
       removal dequeued: current=2 != 1 -> dropped (worker.rs:231)
       index dequeued: file gone -> ENOENT swallowed (workflow/mod.rs:163)
       sweep: enum Some(2) -> recheck None -> skip (album_index.rs:619)
```

Event order is `create, delete`; generation order is `remove=1, index=2`. The
removal is dropped by a submit that is newer in mint order but older in event
order. The sweep then reads the index's release as a supersession and skips
the prune, so the row survives the scan.

The same class has a mirror image: `handle_removed_file` never re-checks
`path.exists()`, so a removal whose spawned task is delayed past a later
re-create's index mint is not superseded and prunes a row for a live file.

## Goal

A missing-file row is pruned by the scan that observes the file missing, and a
live-file row is never pruned, regardless of handler timing. Correctness must
not depend on the generation mint order.

## Fix (order-independent handlers)

1. `handle_removed_file`: return `None` when `path.exists()` — a stale removal
   must not prune a file that is back. Matches the model's `WorkerRemoveApply`
   (`not(files.present)`).
2. Sweep re-check (asset and dir-album): `path_epoch::generation_superseded`
   drops a candidate only when a *different* generation is current. A release
   (`Some -> None`) is not a supersession. The model's `SweepRecheck` is
   conservative (its `generations` never releases), which the settled-state
   properties admit; see SCOPE-9.
3. Leave the index's ENOENT outcome to the sweep (the model's
   `IntakePickupFileGone` no-op); the sweep is now reliable.

## Steps

1. Reproducer A: `handle_removed_file` on a path that exists again must not
   prune (integration test, deterministic).
2. Reproducer B: the sweep generation rule — extract the inline rule into a
   testable predicate and assert a release is not a supersession (unit test,
   deterministic; the real enumerate -> re-check window is timing-shaped).
3. Fix 1 and 2; both reproducers green.
4. Regression: the two proptests at `-j 8`, plus the existing sweep lease
   test.
5. `utils/quint/pipeline/operations.json`: record the parallel-handler
   strategy.
6. `docs/eventual-consistency.md`: add the three parallelism levels (via a
   SCOPE entry + `just quint docs`), and align SCOPE-9 wording with the
   release-vs-supersession rule.

## Reference

- `backend/src/tasks/path_epoch.rs` — generations, `superseded`.
- `backend/src/tasks/queue/worker.rs` — `process_watcher_index` /
  `process_watcher_remove` generation release and `is_superseded`.
- `backend/src/tasks/batcher/start_watcher.rs` — debounce pool, removal.
- `backend/src/tasks/actor/album_index.rs` — sweep enumerate/re-check.
- `utils/quint/pipeline/merged.qnt` — `SweepRecheck`, `WorkerRemoveApply`,
  `IntakePickupFileGone`, `WorkerSkipSuperseded`.
- `.plan/perf-investigation.md` item 11 — the A-set sweep redesign (separate).
