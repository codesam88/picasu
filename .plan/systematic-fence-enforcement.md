---
status: backlog
type: chore
priority: medium
area: backend
---

## Problem

Index-pipeline consistency is enforced by convention at a few well-known
sites: the per-file try-and-abort (`workflow/mod.rs`), the stale-path sweep
(`album_index.rs`), and content-refcount derivative deletion
(`flush_tree.rs`). Nothing prevents a new call site from skipping the
convention. The `index-move-scan-race` review found the same defect class at
every site that touches a path outside it:

- the scan's dir-album pass creates and reindexes album rows with no lease
  (`album_index.rs:248-270`);
- `reindex_dir_album` reads `.albuminfo.xmp` before it leases, so a concurrent
  edit is overwritten (`edit_album.rs:136-139` vs `:111`/`:114`);
- a flush is enqueued after the last `path.exists()` and applied later by the
  writer, with no version carried (`workflow/mod.rs:263`);
- derivative files are written before the row that references them exists, and
  no reachability check removes them when that row never lands
  (`process/index.rs:82,122`).

## Goal

Make the invariants mechanical rather than conventional:

1. **Mutation holds a lease.** Every filesystem mutation on a watched path or
   directory acquires a `path_epoch` lease and bumps the generation. Enforce
   by routing mutations through a helper that takes the lease, plus a dylint
   rule that flags direct `std::fs::rename` / `remove_file` / `create_dir*` in
   `backend/src` outside an allowlisted module.
2. **Effect validates at commit.** A queued write carries the generation it
   was computed from, and the serial writer re-validates before applying.
   Enforce by making the generation a required field of `WriteOp::Flush`, so a
   flush cannot be constructed without one.
3. **Reads use the open handle.** A record's hash, metadata and derivatives
   come from the one open handle, not a re-read by path.
4. **Content-addressed artifacts are reachability-checked.** Files under
   `object/{thumb,preview,compressed}` exist only while a row references their
   content hash, or are removed by a GC. Enforce by a test that every
   `object/` tier has a GC, and by running the GC after the scan's writer
   barrier so no in-flight write can be collected.
5. **Stage async, then lease+check+commit.** Anything computed before the
   final fence check (image derivatives, compressed video) is written to a
   temp sibling and published by rename only after the check passes; a skip
   aborts the temp. Enforce by a `StagedFile` type whose `Drop` removes the
   temp, so publishing without the check is the only way to bypass it. Landed
   for the scan pipeline in `index-move-scan-race`; the same shape applies to
   any future async staging.

## Non-goal

Changing the watcher's debounce or ordering model. This is about making the
existing invariants impossible to miss.

## Steps

- S1: inventory every filesystem mutation site and every `object/` write, and
  record which already hold a lease.
- S2: introduce the lease-taking mutation helper; migrate the sites that lack
  one (dir-album creation, album prune, watcher rename rewrite).
- S3: add the generation field to `WriteOp::Flush` and validate it in the
  writer.
- S4: add the derivative reachability GC and its tier-coverage test.
- S5: add the dylint rule that fails direct filesystem mutations outside the
  allowlist; wire it into `just backend-check`.
