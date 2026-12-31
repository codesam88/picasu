---
status: done
type: feature
priority: medium
area: backend
---

## Goal

An external `.albuminfo.xmp` change updates the album row, symmetrically with
a media `.xmp` change re-indexing its sibling media.

## Design

The watcher maps `.albuminfo.xmp` create/modify/remove to a debounced album
re-hydrate for the parent directory. `submit_album_sidecar_rehydrate`
debounces on the directory and enqueues `IntakeKind::WatcherAlbumRehydrate`;
the worker calls `edit_album::rehydrate_dir_album`, which resolves the album,
re-reads `read_albuminfo`, and applies `custom_title`/`title` (dir-name
fallback), description, tags, rating, manual cover, and `is_trashed` through
`edit_album::update_album`. A scan also re-hydrates each directory album so a
missed watcher event converges.

A repeated re-hydrate whose row already matches the sidecar is a no-op, so
Picasu's own album-edit sidecar write echo does not loop. An absent sidecar
resets the row to defaults without recreating the file. Cover/trash follow the
sidecar marker: a manual cover is applied/cleared, and trash updates the album
identity record.

## Tests and model

- Regression test: `album_sidecar_events_rehydrate_create_modify_remove`
  covers create, modify (tags, rating, cover, trash), idempotent repeat, and
  remove -> defaults with the sidecar left absent.
- Quint: `FS_ALBUM_SIDECAR_CREATE/MODIFY/DELETE` events, the
  `ExternalAlbumSidecarChange`/`RehydrateAlbum` actions, and the
  `albumSidecarRehydrateTest` run; `docs/eventual-consistency.md` regenerated.
