---
status: done
type: bug
priority: high
area: backend
---

## Problem (corrected 2026-12-31)

The original report (2026-11-02) is largely fixed by later work: `8c210915`
added per-path leases and generations plus the per-file try-and-abort, and
`2f5a0067` made ENOENT during indexing a clean skip. `process_file` swallows
ENOENT when the path is gone, `index_task` does not mark a `pending` row when
the source vanished, and the flush is gated on `aborted() || !path.exists()`.
The filed ERROR-plus-grey-row symptom no longer occurs for a plain vanish.

What survives is a family of narrower windows, mostly at the directory/album
level and at the flush commit boundary:

1. `reindex_dir_album` reads `.albuminfo.xmp` before it leases, so a
   concurrent album edit can be overwritten by the scan's stale read
   (`router/put/edit_album.rs`). Not self-healing.
2. The scan's dir-album pass creates and reindexes album rows with no lease or
   existence re-check (`tasks/actor/album_index.rs`).
3. The flush is enqueued after the last `path.exists()` and applied later by
   the writer, with no version carried (`workflow/mod.rs`).
4. Derivatives are written before the row that references them exists; when
   the row never lands the content-addressed files are orphaned
   (`process/index.rs`, `process/video.rs`). Not self-healing.
5. `stage_index` re-reads by path after hashing the open handle.
6. Watcher index/remove cleanup and the dir-album prune have the same
   check-then-act shape.

## Fix shape (settled)

- #1: give `reindex_dir_album` the same try-and-abort as `process_file_inner`
  — capture the directory generation before reading the sidecar, and skip the
  reindex when it moved.
- #4: staged publication. A derivative is encoded into a temp sibling and
  published by atomic rename only after the flush gate passes; a skip aborts
  (removes) the temp. Generalises `write_via_temp` into a held `StagedFile`
  and is the reusable "stage async, then lease+check+commit" primitive.
- #3 and the rest: `.plan/systematic-fence-enforcement.md`.

Closed for #1 and #4 by this branch. #2, #3, #5 and #6 remain open and are
carried by `.plan/systematic-fence-enforcement.md`.

## Steps

1. Reproducer for #4: pause a scan after its metadata stage (existing
   `workflow::scan_gate`), delete the source, release; assert no derivative
   files remain for the content hash. Red before the fix.
2. `StagedFile` in `process/atomic_write.rs` (stage / commit / drop-abort) and
   a `StagedFiles` collection; migrate `thumbnail::write_atomically` to the
   shared temp tag.
3. `thumbnail::stage_image_derivatives` + `commit`; `process_media_info`
   returns the staged set; `IndexOutcome` carries it.
4. `process_file_inner`: on a skip abort the staged files, on the flush path
   commit them before the flush.
5. Video: stage the compressed form the same way (`generate_compressed_video`
   writes to a temp, `-f mp4` so the temp name does not select the muxer);
   commit before the second flush.
6. Extend `init::sweep_temp_files` to the derivative temp tag so crash residue
   is still collected.
7. Reproducer for #1: pause the album reindex after its read, apply a
   concurrent edit, release; assert the edit survives.
8. Gates: `just backend-test`, `just backend-check`, `just docs-check`.
