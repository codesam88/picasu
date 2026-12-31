---
status: done
type: bug
priority: high
area: backend
---

## Goal

Make the watcher-observed remove path version-correct and metadata-only, and
align the Quint operations/events. The findings table (orphans / duplicates /
sizes) is deferred.

Related: `.plan/sweep-intake-generation-race.md` (the flake this branch
already fixed). This plan revises the remove handler that fix touched.

## Why

The filesystem is authoritative and has already changed when the watcher
fires, so the remove handler must update rows/metadata only — never delete a
media file or a sidecar:

- case 1 (media + sidecar removed): the FS deleted both; the row goes.
- case 2 (media removed, sidecar remains): the row goes; the sidecar is left
  (a finding, later).
- case 3a (media replaced): the sidecar must survive so the re-created media
  inherits it. `prune_asset_path` deletes it, and an earlier draft's `exists`
  guard returned `None` — both lose the sidecar or contaminate the new asset
  with the old metadata.

And the index x remove pair must be idempotent: a newer submit can suppress
the queued removal, so the index item must perform the same cleanup when it
finds the path gone. Otherwise the suppressed removal is lost and the stale
row survives until a backstop.

## Changes

1. `handle_removed_file` (`start_watcher.rs`): drop the earlier `exists` guard
   and `prune_asset_path`; clear the record's path via `clear_asset_path`
   (`process/path.rs`), keep the `Insert`/`Remove` decision, touch no FS
   object. Remove `prune_asset_path` / `remove_asset_file` (only caller).
2. Shared cleanup: `apply_removal` (`tasks/queue/worker.rs`) resolves the
   record, clears its path and hands the row to the writer.
   `process_watcher_remove` and `process_watcher_index` both call it; the
   index calls it when the path is gone (before or after `process_file`), so a
   removal suppressed by a newer submit still happens. The generation
   suppression is unchanged.
3. Sidecar events (case 3b): the watcher currently drops `.xmp` paths
   (`is_valid_media_file` gate). Map a sidecar create/modify/remove to a
   sibling-media re-index so the sidecar's metadata is adopted or dropped.
4. Quint:
   - `events.json`: `FS_DELETE` effects = row + derivatives removed, sidecar
     left (an orphan is a finding, later); establish `FS_SIDECAR_CREATE` /
     `FS_SIDECAR_MODIFY` / `FS_SIDECAR_DELETE`.
   - `operations.json`: `OP-12` guards/effects; a home for the sidecar events.
   - `merged.qnt`: `WorkerRemoveApply` drops the FS delete and leaves the
     sidecar; `IntakePickupFileGone` becomes a removal (shared with
     `WorkerRemoveApply`); the sidecar actions.
   - `SCOPE-19` / `ASS-3` notes.

## Tests

- `handle_removed_file_leaves_the_sidecar`,
  `handle_removed_file_does_not_delete_a_live_media_file` (the 3a regression).
- `watcher_index_cleans_up_a_vanished_path` (red pre-fix, green post-fix).
- A sidecar modify/delete triggers a sibling-media re-index.
- Keep `generation_superseded_truth_table` and
  `scan_dropped_when_source_vanishes`.

## Deferred

Findings table (+ `auto_delete_orphan_sidecars` knob, API/UI); duplicate and
oversize/undersize findings.

## Superseded

An earlier draft proposed a per-path sequencer (option A). The shared
index-cleanup makes the index x remove pair idempotent, so no ordering token
is needed: whichever of the two runs, the cleanup happens.

## Status (2026-12-31)

Done on `fix/ordering-independent-handlers`: the metadata-only remove, the
shared index/remove cleanup (a suppressed removal still happens), and the
sidecar events. The findings table remains a separate, deferred task.
