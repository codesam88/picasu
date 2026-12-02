---
status: done
type: feature
priority: high
area: frontend
---

## Notes

The working spec for the task: problem, goal, implementation steps. Refine
these sections in place as understanding changes; append only short dated
lines for settled decisions. Keep it concise — progress chatter and
back-and-forth belong in commit messages, not here.

## Problem / purpose

`IMAGE_HOME` (public/shared root) and `USERS_HOME` (per-user personal roots)
are enforced in the backend but not presented as roots in the gallery.
`GET /get/get-albums` returns only subdirectories, never the roots themselves,
so the folder view has no selectable top-level entry for "shared" vs "mine".
The album dialogs diverge: assign/restore both show a hardcoded "Move to
Album" title, upload uses a different dialog with no picker, the create-folder
affordance scrolls away, and the rename/skip radio group is large with no
remembered default.

## Grounding

- Backend config: `backend/src/model/config.rs` (`image_home`, `users_home`,
  `PICASU_IMAGE_HOME`/`PICASU_USERS_HOME`); backfill defaults `users_home` to
  `<data_home>/users` when unset.
- Path authority: `backend/src/storage/files.rs` (`classify_path`,
  `visible_to`, `write_gate`, `users_dir_for`, `validate_path_roots`).
  Equal/nested roots rejected; `UsersRoot` never visible/addressable.
- Watcher: `backend/src/tasks/batcher/start_watcher.rs` uses one
  `RecommendedWatcher` subscribed to both roots, with
  `submit_to_debounce_pool` gating to under-a-root paths and `rescan_mode_for`
  classifying global/personal/auto.
- Listing: `backend/src/router/get/get_list.rs::get_albums` skips
  `UsersRoot` and foreign personal albums, returns `root:
  "global"/"personal"` + `owner`, `dir_path` relative to the owning
  root. No synthetic root entries; indexer (`album_index.rs`) only
  records `WalkDir` entries at `depth() > 0`, top-level dirs get
  `parent_album_id: None`.
- Frontend dialog: `frontend/src/components/Modal/AssignAlbumModal.vue` is the
  single move/assign/restore dialog. Title hardcoded "Move to Album"; driven
  by `modalStore` (`showAssignAlbumModal`, `assignAlbumBatch`); tree roots are
  albums with no parent in the map; "create new album" block lives inside the
  scroll container; rename/skip radio (`onConflict`) lives below the scroll
  region; actions in `BaseModal` footer. Callers: `ItemEditAlbums.vue`,
  `ItemBatchEditAlbums.vue`, trashed-context menus labelled "Restore to
  Album..." (`SingleMenu.vue`, `BatchMenu.vue`, `AlbumMenu.vue`).
- Upload: `DropZoneModal.vue` infers target (`presignedAlbumId`), no picker;
  `UploadOptionsModal.vue` (title prop "Upload Options") lists files +
  auto-rename toggle; `UploadModal.vue` is progress only.
- Settings: `frontend/src/db/settingsDb.ts` + `constStore.ts`
  (`scopedThemeUserId` only themes per-user); timeline personal toggle is
  `localStorage` `picasu-timeline-include-personal`
  (`script/utils/personalTimelineToggle.ts`); `UserSettingsModal.vue` title
  prop "Settings".
- Stores: `frontend/src/store/albumStore.ts` drops foreign-owner albums;
  `AssignAlbumModal.vue:visibleAlbums` re-filters; `root` field on `AlbumInfo`
  unused by modal; pages filter `root_album:true` (`AlbumsPage.vue`,
  `MyAlbumsPage.vue`).

## Settled decisions

- Root labels: "Shared" (`IMAGE_HOME`) + "My Albums" (caller's personal root
  under `USERS_HOME`). No upload guidance copy: target selection is
  self-evident, no hint line.
- Physical: `IMAGE_HOME` and `USERS_HOME` stay separate roots, already covered
  by one `RecommendedWatcher` with two subscriptions. Keep that shape; S0 only
  adds per-root rescan/error attribution where cheap, plus traversal hardening
  and empty-dir registration. No nesting (already rejected at boot).
- Logical: `IMAGE_HOME` = shared root visible to every logged-in user.
  `USERS_HOME/<segment>` = one personal root per user, visible only to its
  owner. No stored owner column; prefix derivation stays source of truth.
  Multi-user sharing of a personal tree is out of scope, but no step may
  hard-code single-owner assumptions beyond `visible_to` / `write_gate`.
- Roots are presentation-only synthetic entries: no album DB record for
  `IMAGE_HOME` or `USERS_HOME/<user>` itself, no scannable/movable root dir.
  Frontend builds the two pinned nodes ("Shared", "My Albums") from the
  existing `root`/`owner` fields + session user.
- All frontend-visible paths stay root-relative: relative to `IMAGE_HOME` /
  `USERS_HOME`, or album `assetId`s. No host absolute paths cross the API; the
  settings upload default follows the same rule (root-tagged relative path or
  target album id), which retires the `ServerFilePicker` host-path exposure.
- Picker tree starts fully collapsed. The only auto-expanded path is the
  source album of the current selection, when the selection has a single
  source album; multi-selection or no-source contexts expand nothing.
- Empty directories are first-class albums: `create_dir_album` inserts the
  dir-album record at creation, the indexer records every `depth() > 0`
  directory including empty ones, and the stale sweep only prunes dirs missing
  from disk, never childless ones. Picker-created folders are therefore never
  lost; S0 only adds immediate watcher registration for externally
  created/moved empty dirs (currently ignored until rescan).

## Open questions

None. Resolved 2026-11-30: labels "Shared" + "My Albums"; no upload hint copy;
keep the existing one-watcher/two-subscription shape; upload default is
root-relative (no host paths in any picker).

## Solution strategy

Chosen: backend keeps path authority unchanged, splits watcher subscriptions
per root for independent rescan/failure, and documents the two-root invariant;
frontend introduces a shared folder-picker (`BaseModal` shell + Vuetify
`v-treeview`, fed from `albumStore` via `parentAlbumId`) for target album +
create + conflict toggle, used by move/assign/restore with caller-supplied
title/action, reuses the same picker for upload target selection with a
"Select" action and no conflict toggle, and persists the conflict default per
user. This replaces the bespoke flattened `v-list` in `AssignAlbumModal.vue`
(no expand/collapse, always fully rendered) with the already-available but
unused `v-treeview` (`vuetify ^4.3.4`, globally registered via `main.ts`); no
other generic picker exists to reuse (`ServerFilePicker.vue` is a
server-filesystem navigator, `GalleryBar.vue` is breadcrumbs only).

Rejected:

- DB records for root albums: makes synthetic roots movable/shareable and
  breaks "root never addressable" invariant; presentation-only nodes avoid
  migration.
- `$IMAGE_HOME/.users/...` single tree: re-mixes private data into the public
  tree and loses volume separation; already rejected in
  `personal-user-albums.md`.
- Client-only root filtering without `root`/`owner`: spoofable; server already
  scopes, frontend only pins/defends.

## Implementation steps

Each step is independently reviewable, TDD (failing test first), with docs and
OpenAPI artifacts regenerated in the same change where the API changes.

### S0 — Watcher hardening + empty-dir registration

Scope: `tasks/batcher/start_watcher.rs` (keep one watcher, two subscriptions;
add per-root rescan/error attribution only where cheap),
`tasks/actor/album_index.rs` (`resolve_scan_roots`), `model/asset.rs`
(`canonicalize_path`), `storage/files.rs`, `process/dir_album.rs`. Reject `..`
before join in scan-root resolution; containment check at canonicalization
call sites; watcher `Create` and unpaired-`To` arms register directory paths
via `get_or_create_dir_album` (parent-first) instead of file-only collection.
Done: unit tests for nested/equal rejection, `..` refusal, per-root rescan,
externally created empty dir appearing without a full rescan;
`just backend-test` green.

### S1 — Roots in folder view as selectable targets

Scope: `store/albumStore.ts` (keep `root`/`owner`, expose `visibleRoots`), new
`AlbumPicker` component (`BaseModal` + tabbed `v-treeview`: `Global Albums`
rooted at `/`, `Personal Albums` per segment own-first, nested items from
`parentAlbumId`), `AssignAlbumModal.vue`, `AlbumsPage.vue`/
`MyAlbumsPage.vue`, breadcrumb. All nodes collapsed by default; the source
album's tab opens and its path expands only for a single-source selection;
selectable roots; move/create accept a root as parent; cover/metadata cards
unchanged. `/albums` is a static `parent_album:"root:shared"` filter;
`ParentAlbum` resolves synthetic root ids by directory identity in the
backend, so the view is independent of incidental root records and mixed
stored path forms (frontend root-record guessing reverted 2026-12-01). Done:
vitest for tabbed roots, collapsed-by-default (only source path expanded),
empty-personal-tree, foreign-owner hiding; backend tests for root-id
resolution and mixed path forms; playwright move-to-root and
create-subdir-under-root.

### S2 — One picker for move/assign/restore/upload + settings default

Scope: `AssignAlbumModal.vue` -> shared picker, `ItemEditAlbums.vue`,
`ItemBatchEditAlbums.vue`, `SingleMenu.vue`, `BatchMenu.vue`, `AlbumMenu.vue`,
`DropZoneModal.vue`/`UploadOptionsModal.vue`,
`Page/Config/StorageAndSync.vue`, `api/createDirAlbum.ts`,
`api/assignAlbum.ts`. Title (`Move to Album` / `Assign Album` /
`Restore to Album` / `Select Album`) and action label (`Move` / `Select`)
become caller props; a `conflictMode: shown | hidden` prop hides the
rename/skip toggle for pure-select contexts (upload target, settings default).
Settings "Browse" drops `ServerFilePicker.vue` (server-path browser, leaks
host paths, image-root-only) for the shared album picker returning a
root-relative target (root-tagged relative path or album id), no hint line;
`ServerFilePicker` stays only where a true server path is required, if
anywhere. Done: vitest for title/action/conflict props; playwright
assign/restore/ upload-pick/settings-default flows; no `get_fs_completion`
host-path exposure from the upload-default flow; settings default resolves
through the same root-relative path authority as all other album paths.

### S3 — Fixed create affordance

Scope: shared picker footer (`BaseModal` `#actions` area or sticky footer
above it). "New folder" input + button always visible, creates under current
selection (root or album) via `POST /post/create_dir_album`. Done: UI test
that the button stays visible with a long overflowing tree.

### S4 — Compact conflict toggle + per-user default

Scope: shared picker, `db/settingsDb.ts`, `constStore.ts`,
`UserSettingsModal.vue` (or config page control). Replace radio group with a
compact toggle (auto-rename on / skip-existing off) + one-line summary +
tooltip detail. Default `rename`, persisted per user (`onConflict:<userId>`,
fallback `rename`), applied to move and upload paths. Done: vitest for
persistence/fallback; playwright toggle + remembered default across sessions.

### S5 — Assurance, docs, rollout

Scope: `docs/frontend.md`, `docs/design.md` (two-root invariant),
`docs/config.md` if env text changes, `backend/openapi.json` only if S0
changes the API (not expected). No migration: presentation-only roots;
disabled mode (`users_home` null) shows Shared only. Done:
`just frontend-check`, `just frontend-vitest`, `just backend-test`,
`just docs-check` green; playwright matrix covers two-user isolation (each
sees Shared + own, not each other's).
