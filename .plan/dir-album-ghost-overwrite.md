---
status: open
type: bug
priority: high
area: backend
---

## Problem

`process/dir_album.rs::write_album_to_db` inserts the new album's path and id
into `ASSET_BY_PATH`/`ASSET_BY_ID` without checking what was mapped there. A
row already mapped at that path loses its only path reference. Because the
sweep enumerates by path, the displaced record is then unreachable forever:
its `ASSET_BY_ID` row, `METADATA_TABLE` payload, dupe membership and album
member/delta state all leak.

Reachability: index a media file at `P`; delete `P` externally before the
sweep; create a directory at `P`; watcher `register_created_dirs`
(`tasks/batcher/start_watcher.rs`) or any `get_or_create_dir_album` caller
(e.g. the create-dir-album API, `ensure_personal_home`, deduplicate, album
index) registers the dir album. Reproducer (added as
`dir_album_create_over_ghost_retracts_displaced_row`): before the fix the
displaced media record and payload survived while `ASSET_BY_PATH[P]` named the
album; after the fix both are retracted in the same transaction.

This is the same defect class as the move-overwrite orphan fixed in
`retract_overwritten_mapping` (`storage/asset_store.rs`), which handles
`move_asset_mapping` and `apply_dir_move_plans_with_albums`.

## Critical review of the landed move fix (PR #237)

Outcome: sound-with-nits after three reviews.

- A kind-based skip for displaced albums was unsound: it reintroduced the
  orphan for container rows. Replaced by an in-transaction drain (members
  first, then the container), so member aggregate deltas still see the album
  record.
- A defer-to-sweep variant was also unsound: after the move the destination
  directory exists, so the album sweep's existence filter and the re-keyed
  dir-album cache both exclude the ghost container. Draining closed it.
- Nit fixed: the drain now drops a membership row unless its record still
  names the displaced album, instead of deleting a record that moved on.

Residual caveats recorded, not all fixed:

1. The move functions rely on callers to guarantee the destination held no
   file before the move. That is enforced where the pre-state is observable:
   `move_asset_into_album` / `move_album_into_album` check
   `base_dest.exists()` before renaming (Skip/Rename on collision), and the
   watcher relies on rename(2) semantics (it fails on a non-empty directory).
   Re-asserting it inside `apply_dir_move_plans_with_albums` was tried and
   reverted: after a completed dir move the moved member files legitimately
   exist at their destination paths, so a post-hoc existence check rejected
   five existing dir-move tests. The precondition is now documented at that
   function.
2. The overwrite invariant is still not applied at every insert site; this
   task is the remaining known one and is fixed here (option A).
3. Draining assumes a displaced container's members are ghosts, which follows
   from the destination being absent; no test exercises a live member set.

## Applied in the same change

- A: `write_album_to_db` retracts the displaced mapping through
  `retract_overwritten_mapping` before inserting, in the same transaction (and
  before opening the path/id tables, since redb allows one handle per table
  per transaction).
- Precondition documentation in `apply_dir_move_plans_with_albums`.
- Test: `dir_album_create_over_ghost_retracts_displaced_row` (RED before the
  fix, GREEN after).

## Recommended follow-ups

- B (class): route every path-mapping insert through one primitive that
  retracts whatever it displaces, so a future insert site cannot reintroduce
  the orphan. Blast radius: flush/scan/album creation paths.
- D (coverage): extend the model with directory entities and the
  file-to-directory type-change transition. SCOPE-7 keeps paths flat and the
  dir-album lane is out of scope, which is why the inductive checker could not
  express the precondition; this is a coverage gap, not a checker defect.
- C (do nothing) rejected: a supported external flow permanently leaks rows.
