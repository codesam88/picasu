# Goals and Design

## Basic Principles

### Galleries come and go - photos do not

- option to keep original photos totally untouched (R/O)
- keep added metadata in interoperable formats (adjust folders, add xmp
  sidecars,...?)
- sufficient to backup the photo repo, no worry about DB
  consistency/versioning

### Design around specific use cases and support them well

- personal photo gallery and backup
  - upload pre-processed photos directly to target albums (file sharing with
    global write access)
  - upload to configured ingress folder (automated via app or filesharing,
    sort/manage via gallery, no global write API)

- shared gallery with trusted family and friends
  - manage users and private/shared album access, including to ingress folder

- potentially extend to social streaming/sharing or even federated sharing?

### Keep it robust, low footprint, modular

- best practice devops: memory safe languages, static checks, code smell,
  depency audits
- backend fully self-contained, API supports scripting and alternate frontends
- frontend should focus on major supported use cases, clean and simple

- further processing/features can be done as sidecars working on backend API
  - analyze photos, add tags, make stories

## Detailed Design

### Filesystem and identity

The filesystem below `IMAGE_PATH` is the source of truth. The media files,
their sidecars, and the directory tree are the user's photo repository. An
image or video belongs to the album represented by its containing directory,
and an ordinary move changes that tree on disk.

The database, asset records, content hashes, thumbnails, and other generated
state are an index that helps the application search, group, and present the
repository. They must be rebuildable from the filesystem. A hash match
identifies files that may contain the same bytes; it does not establish user
intent or give one file authority over another. Each indexed media file and
its sidecar remains a distinct filesystem item, even when several files share
a hash.

The distinction between these operations is important:

- **Index/ingest** discovers files and never moves or deletes existing files.
- **Move** moves the selected media file and its sidecar to another album. On
  filename conflict the file is either left in place (`skip`) or moved under a
  unique name (`rename`). No file is ever overwritten.

The backend manages metadata and thumbnails in `STATE_HOME`, and writes
user-authored photo metadata back to the repository as sidecar XMP files.
Derived JPEGs are content-addressed under `STATE_HOME/object/`: grid
thumbnails in `thumb/<hash[0..2]>/<hash>.jpg` (short side 320) and viewer
previews in `preview/<hash[0..2]>/<hash>.jpg` (short side 1080, no upscale).
Videos keep their compressed stream in `compressed/<hash[0..2]>/<hash>.mp4`.
Moving or copying a photo moves or copies its sidecar with it. `.albuminfo` is
an optional, app-specific helper stored next to a directory; it customizes the
presentation of that folder but does not define the folder, its membership, or
its identity. Losing or rebuilding `.albuminfo` must not lose photos.

User state that the filesystem cannot express on its own — today the trash
flag — is a managed property in the sidecar (`picasu:Trashed`, alongside the
app's other managed properties), so it is rebuilt with the record instead of
dying with the database cache. The database remains a cache of the file plus
its sidecar for those fields; it is never the only copy.

User identity follows the same rule with the roles swapped: the account record
(`<DATA_HOME>/auth/users.redb` — id, password hash, role, home) is the
persistent copy and the only one; the gallery index database holds nothing
about it. What the index database keeps for authentication is runtime state —
the capabilities that must not work any more (a logged-out session, a redeemed
invite) — and that state is disposable: losing it revokes nothing that
matters, because the tokens it describes are already dead. A token is a
self-contained capability: it carries the role, the expiry and the user's
token version, so the server never has to remember that a session exists.

Database updates and filesystem operations are not one atomic transaction. A
journal records the intended filesystem operation and its progress; startup
recovery and indexing rebuild or reconcile generated state from the
repository. No operation may report success until its required filesystem
changes are durable, and a partial operation must remain visible for repair
rather than silently deleting user files.

### Roots (shared vs. personal)

See [`uix-conventions.md`](uix-conventions.md) for the breadcrumb, roots grid,
and drill-in conventions.

- The gallery has two independent filesystem roots: `IMAGE_HOME`
  (shared/public, visible to every logged-in user) and `USERS_HOME` (personal,
  holding one subtree per user under `USERS_HOME/<segment>`). They must not
  equal or nest in either direction; boot rejects a bad combination
  (`storage::files::validate_path_roots`).
- `USERS_HOME` itself (the `UsersRoot`) is never listed, addressable, movable,
  shareable, or scannable; only its per-user subtrees are. Personal subtrees
  are visible only to their owner or to recipients holding a live user share
  (`visible_to`/`write_gate`); there is no stored owner column, prefix
  derivation is the source of truth.
- Roots are presentation-only synthetic entries: no album DB record exists for
  `IMAGE_HOME` or `USERS_HOME/<user>` itself, and neither root directory is
  movable or scannable. The frontend builds the two pinned nodes ("Shared" and
  "My Albums") from the album `root`/`owner` fields plus the session user.
  When `users_home` is unset, only "Shared" is shown.
- All frontend-visible paths stay root-relative: relative to `IMAGE_HOME` or
  `USERS_HOME`, or album `assetId`s, and the settings upload default follows
  the same tagged rule. No host absolute path crosses the API: `get-albums`,
  `get-export`, `get/metadata`, and `get-data` serve the stored root-relative
  form. The admin-only settings surfaces (`get/path-completion`,
  `get/admin/config`) remain absolute because they select the host roots
  themselves.
- Synthetic root album ids (`root:shared`, `root:personal`,
  `root:personal:<segment>`) resolve to directories through
  `process::dir_album::resolve_album_dir_str`; every use is then gated by
  `visible_to`/`write_gate` on the resolved path, so a root id never bypasses
  owner checks (admins receive no exception).
- `/my-albums` runs the prefetch roots mode (`include_personal=true` plus a
  `root_album:true` selector): own roots and real whole-root grantor roots
  only. A sharer with album-scoped grants gets one server-emitted `get-albums`
  virtual grantor entry instead, rendered as a native tile in the grid's
  scroll flow, and opening it runs a sharer-scoped prefetch (`sharer=<id>`,
  `include_personal=true`, no `root_album` selector) that admits live-granted
  albums owned by that sharer. Admission relaxes only the root condition: the
  row must be a non-trashed album, owned by the named sharer, covered by a
  live user share, and still match the rest of the query (type, trash,
  search). The drill-in derives its folder tree client-side from those granted
  rows; every level renders with the standard album grid, using the same
  square tile chrome and size as real root albums. Intermediate folder tiles
  navigate one level deeper within the sharer scope, granted album tiles link
  to `/album/<id>`, and the repeatable route path makes each level
  deep-linkable. The drill-in renders its trail in the toolbar title area (no
  page title, no in-content breadcrumb row), and it shares the
  `My Albums / <sharer> / …` trail with a granted album view reached from it.
  Album views generally render their resolved trail in place of the page title
  (the title link is only the empty-trail fallback), so an own root shows
  `My Albums / <username>` in place of the title rather than repeating the
  root label beside it. Granted album segments link to `/album/<id>`,
  ungranted intermediates to their drill-in level, and long trails collapse
  their middle while pinning the two leading crumbs. A whole-root grant marks
  its real root only and suppresses the virtual entry, so its albums are
  reached by navigating that tile rather than flattened into the roots grid.
  The timeline path keeps `allow_user_shared` false and never reaches either
  mode.
- The configured upload default is stored as a tagged root-relative string:
  `global/<rel>` or `personal/<segment>/<rel>`, with a trailing slash
  (`global/`, `personal/<segment>/`) selecting the root itself. Legacy
  untagged values are treated as relative to `IMAGE_HOME`. Resolution
  (`storage::files::resolve_upload_folder`) runs against the current homes, so
  a home move needs only `config.toml` plus a restart (home-move safety), and
  `init::initialize_folder` creates the target from the tagged value.
- The index stores locations as `(root, rel)` only, never host absolute paths:
  every `AssetRecord` carries its owning `root` (`Global` or
  `Personal { owner }`) and a `/`-separated `rel`, and the `ASSET_BY_PATH` key
  is the length-prefixed encoding of that pair. A personal `rel` includes the
  owner segment (`alice/vacation`). Only runtime caches keep absolute keys:
  `DIR_ALBUM_CACHE` maps resolved directories to album ids, is rebuilt at
  startup, and is never persisted.
- A stored location is turned back into an absolute path only at a boundary,
  through `get_resolved_image_home` / `users_dir_for`. Composition,
  comparison, cache keys, and display rebuilds use the lexical
  `AssetLocation::absolute_path` (no syscall; the exact inverse of ingest).
  `AssetLocation::resolve` is the canonicalizing form: it re-checks symlink
  containment under the owning root and is the accessor used when a path
  serves a file from the filesystem.
- A home move (`IMAGE_HOME` / `USERS_HOME` in `config.toml`) plus a restart
  re-resolves every row against the new directories with no database rewrite;
  the stored `(root, rel)` never changes. Pinned by
  `home_move_re_resolves_rows_without_rewriting_the_database`.
- A rebuild is the only upgrade from an index that stored absolute paths: it
  drops those rows instead of converting them and re-indexes the filesystem
  plus sidecars. Pinned by
  `rebuild_drops_legacy_absolute_rows_and_scans_ignore_them` and
  `rebuild_repopulates_the_root_relative_index_from_the_filesystem`.
- Symlink containment is one rule for indexer, watcher, and serving:
  canonicalize then relativize on ingest. `AssetLocation::from_absolute`
  resolves symlinks and refuses a target outside both roots (`Outside`), the
  `users_home` root itself (`UsersRoot`), or an invalid owner segment
  (`InvalidOwner`); directory walks do not descend through symlinked
  directories. `AssetLocation::resolve` repeats the canonicalize-and-contain
  check before a stored path is served from the filesystem, so a `rel` whose
  target later escapes is refused (`Escape`). Derived-state processing may
  rebuild the lexical path instead, which is safe because `rel` was canonical
  at ingest.
- User-share subjects are album ids, not paths. An id stays valid across the
  root-relative location rewrite and a home move because resolution goes
  through the album record's stored root; user-share predicates compare
  canonical absolute paths derived from records. No user-share row stores a
  host path. See [`authz-model.md`](authz-model.md) for the read-gate
  semantics.
- Empty directories are first-class albums: `create_dir_album` inserts the
  dir-album record at creation, the indexer records every directory at
  `depth() > 0` including empty ones, and the stale sweep prunes only
  directories missing from disk, never childless ones. Picker-created folders
  are therefore never lost; externally created or moved empty dirs are picked
  up by the watcher.

#### Identity and serving invariants

An `assetId` identifies one physical indexed file and is used for asset
records, storage lookups, and asset-token maps. A content hash identifies the
bytes and is used for content-addressed compressed objects and hash-bound
serving URLs. They are both stable strings at the HTTP boundary but are not
interchangeable values. A content hash must never be substituted with an
`assetId` when constructing a compressed-object URL or `GuardHash` claim.

The public HTTP API is an interface for the backend and alternate frontends,
not only an implementation detail of the shipped SPA. Its generated OpenAPI
description, mounted routes, request/response schemas, security behavior, and
error responses must describe the same interface. Changes to one of these
surfaces require the others to be regenerated or checked together.

### Importing and filesystem synchronization

- Basic functions:

  - Single image indexing via `index_image(src)`
    - src path relative to `IMAGE_HOME`
    - the album is always resolved from the file's parent directory

  - Folder indexing via `index_path(src)`
    - src path must be relative to `IMAGE_HOME`
    - loop recursively over src path and execute `index_image(src)` on every
      image file

- On re-indexing, images with an existing hash may be grouped in the generated
  index and share thumbnails. Every physical file remains visible in its
  actual album. Its sidecar remains paired with that file; indexing must not
  overwrite one file's sidecar or metadata with another file's metadata.

- A watcher or upload that encounters an existing hash still adds the physical
  file by default. It must not silently discard a file merely because it is a
  duplicate: filesystem sync tools can intentionally maintain copies and can
  re-send a file after a temporary disappearance.

- Missing or changed files discovered by a watcher are reconciled after a
  debounce period. A sync tool may temporarily remove or replace a path while
  transferring it. A changed media file is treated as removal of the old
  indexed item followed by indexing the new file; it is never an in-place
  mutation of the existing record. The event is recorded as a filesystem
  change and surfaced to the user; it is not treated as permission to delete
  another indexed file or its metadata.

- The duplicate view groups files by hash and shows their paths, albums,
  sidecars, and metadata differences. Per-group cleanup actions are an
  explicit, separate operation with preview and recovery; they must never run
  as a side effect of moving or uploading files.

### Moving / Deleting

- User may move a selected file or selection of files to another album. The
  selected physical files and their sidecars move under `IMAGE_PATH`; other
  same-hash files remain untouched. A normal move never deduplicates or
  deletes another file as a side effect.

- Filename conflicts never overwrite bytes or sidecars. `skip` leaves both
  source and destination untouched. `rename` moves the source under a
  deterministic unique name (`photo-001.jpg`, then `photo-002.jpg`) and
  reports the final path.

- A selected file may be deleted explicitly. The file and its sidecar are
  removed only after confirmation. Generated records and thumbnails may remain
  only as temporary cleanup state; the filesystem is authoritative.

- Deletion is two phases. **Delete** is a soft delete: it sets the trash flag
  and moves the item into the trash view, and the file stays on disk so the
  deletion is recoverable. **Permanently Delete** removes the file and its
  sidecar. The trash flag is durable — the app writes it into the sidecar as
  the managed `picasu:Trashed` property (albums record it in
  `.albuminfo.xmp`), and a rebuild reads it back, because the filesystem
  cannot otherwise express "the file is still here on purpose". Only an item
  whose file is gone is deleted outright; trashing never deletes, and a
  rebuild of generated state never resurrects a file but does keep a trashed
  file trashed.

- Moving a directory into a target with the same child name is a single
  `fs::rename` operation. `skip` leaves both source and target untouched.
  `rename` moves the source directory under a unique sibling name. No
  recursive directory merge or file flattening occurs. The source directory is
  always moved as one unit.

- Directory indexing and the watcher do not move files. They reconcile the
  index with the filesystem and report changes for explicit operations.

- When an indexed file is removed, watcher removal handling resolves the
  recorded path through the path index and prunes the asset record, duplicate
  membership, and derived state. It does not compute a content hash to find a
  replacement record and does not remove another same-hash file.

- Manual indexing performs the same stale-path reconciliation under the
  indexed directory after scanning for new files. A moved or renamed file is
  reconciled by path without recomputing unrelated thumbnails. The sidecar is
  part of the physical file and stays paired with it.

- Scheduled reconciliation and hash verification remain useful operational
  safeguards, but they are separate from watcher and manual-index behavior.

### Album Properties

- Initial album names are derived from the respective path names
- Users may move albums, set the pretty name and set the album image
- Album properties are saved per directory in a file .albuminfo: albumimage =
  path/to/image albumname = pretty name albumnotes = {markdown text?}

### Photo Properties

- photo properties are managed in sidecar files: {basename}.{ext}.xmp
- sidecar files are are moved together with the original file
- Customizable data/dialogs:
  - tags/labels
  - description
  - rating
  - ...?

## Further ideas

- photo app should work as local gallery with cache
- integrate/interoperate port knocking

- stories - generate virtual albums (tags?) based on similar location/date
- streams - support social streaming and sharing endpoints (activitypub?
  chatbots?)

- storage and transfer optimizations
  - push compressed images on mobile, replace with high-res original later
  - report storage per album, keep track of raw vs post-processed/compressed
  - offer some reasonable default compression ratios
  - detect duplicate / redundant, offer to select best
