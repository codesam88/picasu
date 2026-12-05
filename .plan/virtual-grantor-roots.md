---
status: done
type: feature
priority: high
area: backend
---

## Superseded

Superseded by native granted tiles. The backend virtual-row emission
(`db10b59c`) is reverted, and the prefetch roots mode admits grant-covered
albums directly so `/my-albums` renders them with the normal grid (real
covers, titles, counts) and no synthetic rows. The history below is retained
for reference.

## Notes

Replace the My Albums "Shared with me" section with one virtual root card per
grantor, exposed SERVER-SIDE through the existing `GET /get/get-albums`
endpoint (same `GuardUser` auth, same `AlbumInfo` wire shape, access limited
by the existing grant gates). Client-side synthesis of grantor roots is NOT
used; the frontend renders only rows the server emitted. No new endpoints, no
new guards, no new wire shapes.

## Chosen approach: (c) server-emitted virtual rows in get-albums

Supersedes the earlier client-side-derivation recommendation (overruled by the
user). Options (a) injecting synthetic cards into the prefetch snapshot and
(b) client-side derivation are rejected: (a) would require synthesizing
`AbstractData::Album` snapshot records with fake cover/count aggregates; (b)
is explicitly unacceptable. Approach (c) keeps all grant logic server-side and
fits the existing shape exactly.

## 1 — Virtual-row construction (`backend/src/router/get/get_list.rs`)

After the existing per-album loop builds `album_info_list` (all grant
filtering via `can_read_personal_path_with_user_shares` unchanged), derive one
virtual row per sharer:

- Eligibility: sharers with >= 1 granted row actually emitted in this response
  (`granted_by == Some(sharer)` on emitted rows). Deriving from emitted rows
  (not from the raw share list) keeps existence consistent with readability:
  deleted/unreadable albums yield no rows, hence no virtual root.
- Dedup rule: if the response already contains a real row with
  `dir_path == sharer` (the readable grantor root — root-grant case, or any
  otherwise-visible root), emit NO virtual row for that sharer. Otherwise emit
  exactly one virtual row. A real readable grantor root and a virtual root for
  the same sharer never coexist.
- Fields within the existing `AlbumInfo` shape (no shape change):
  - `album_id`: `virtual:grantor:<sharer>` (backend constant, e.g.
    `VIRTUAL_GRANTOR_PREFIX = "virtual:grantor:"`). Stability: pure function
    of the sharer id, so stable across restarts with no storage.
    Collision-free: real album ids are 64-char lowercase-alphanumeric random
    hashes (`generate_random_hash`); the `:` namespace can never collide.
    Opaque by design: it resolves in NO dir helper (`DIR_ALBUM_CACHE` lookup,
    `get_dir_path_for_album`, `resolve_album_dir_str` all return `None`), so
    every album/row API addressed by it behaves as unknown-id (404-no-oracle),
    exactly like a guessed id. Virtuality is marked by this reserved prefix
    within the existing string field — no new marker field.
  - `album_name`: `Some(sharer)` (raw sharer id; matches the current
    section-group headers, which show the raw id).
  - `dir_path`: `Some(sharer)` (users-home-relative, same form as real rows;
    never a host path).
  - `root`: `Some("personal")`, `owner`: `Some(sharer)`, `granted_by`:
    `Some(sharer)`.
  - `parent_album_id`: `None` (top-level entry).
  - `share_list`: empty (virtual rows carry no shares; nothing leaks).
- `grantsRev`/revision behavior unchanged: emission is a pure function of the
  already-gated row set per request; no cache keys change (get-albums is
  uncached; the prefetch cache already incorporates `grantsRev` and is
  untouched — see section 3).

Why NOT `root:personal:<sharer>` as the id: that namespace is the picker's
client-side synthetic group key and DOES resolve in
`resolve_album_dir_str`/`ParentAlbum` expression matching to the sharer dir,
whose root level the recipient must not read under an album-scoped grant. An
opaque non-resolving id is safe by default.

## 2 — Grid interplay (prefetch snapshot)

Verified against `backend/src/router/get/get_prefetch.rs`: the snapshot is
built exclusively from TREE `AbstractData` records (`filter_items` over
`snapshot_tree_arc`). A get-albums-only virtual row has no TREE record, so it
NEVER enters the prefetch snapshot. Consequences, with NO prefetch change
required:

- The `root_album:true` filter expression, `personal_only_roots` pruning, and
  `row_visible` gates are untouched.
- Timeline stays clean trivially: virtual rows exist only in the get-albums
  response, and Timeline (`include_personal` unset/false) never renders
  albumStore grantor cards. The "granted content never merges into the
  timeline" invariant is preserved by doing nothing.
- Cover art / counts: `AlbumInfo` carries no cover/count fields (covers
  resolve through the snapshot pipeline the virtual row is not part of), so
  virtual-root cards render with a folder affordance + title (same as today's
  section rows / picker nodes), not snapshot thumbnails. No new shapes to
  carry them.

## 3 — Drill-in (existing album/row APIs only)

The virtual `album_id` is never navigated to (it 404s like any unknown id).
Opening a virtual root uses only existing APIs:

- Single granted album for the sharer: card links directly to `route 'album'`
  with that real `albumId` (`/album/<id>`).
- Multiple granted albums: card expands inline, listing each granted album
  with its sub-root path context (`archive/holiday`, derived from the existing
  owner-prefixed `dirPath` of server-emitted rows), each entry linking to
  `/album/<id>`. Ungranted intermediates stay labels, never targets (unchanged
  rule).
- The granted album pages themselves (`AlbumContentsPage` basicString
  `or(album:id, parent_album:id)`, `allow_user_shared` album-navigation path)
  behave exactly as today — direct `/album/<id>` serving is already covered
  and unchanged.

## 4 — Prune semantics (fall out of existing gates, no new logic)

- Revoke: next `fetchAlbums` full re-sync drops the granted rows (existing
  clear-and-rebuild), so the derived virtual row disappears too; in-session
  revoke reuses the existing `onUserShareRevoked` refetch in `Gallery.vue`. No
  new invalidation.
- Trash of a granted album: virtual row persists iff >= 1 granted row for the
  sharer remains in the response (same rule as section visibility today —
  per-row trash handling is unchanged; no new filtering).
- Move-out-of-scope: moved dirs fail `can_read_personal_path_with_user_shares`
  and drop from the response; last-row-out removes the virtual root.
- The virtual row confers NO access: all reads stay per-row gated; the id
  itself resolves nowhere.

## 5 — Frontend changes (render server rows, no synthesis)

- Delete `frontend/src/components/Gallery/SharedWithMeSection.vue`.
- New strip component in `MyAlbumsPage.vue` (above/within the main view):
  renders rows from `useAlbumStore('mainId')` matching the virtual predicate
  (`album_id` starts with the `virtual:grantor:` prefix — one documented
  predicate, e.g. `isVirtualGrantorRoot`, next to `groupSharedSubAlbums`; no
  new shapes). Single-grant direct link; multi-grant inline expansion reusing
  `groupSharedSubAlbums` output for that sharer. `basicString`
  (`and(type:"album", trashed:false, root_album:true)`) unchanged.
- `groupSharedSubAlbums` itself needs NO change: virtual rows have
  `dirPath == sharer` (`rel === sharer`), which the existing predicate already
  skips (they are roots, not sub-albums).
- `albumStore.fetchAlbums`: no change needed — virtual rows carry `grantedBy`,
  so they pass the existing foreign-row guard; the defensive drop of unmarked
  foreign rows is unaffected.
- `AlbumPicker.vue`: verified safe without changes — its local `isRootAlbum`
  classifies `dirPath == owner` personal rows as roots, and roots are skipped
  as nodes (the sharer group header already covers them), so the virtual row
  is invisible there; destination refusal keys off `grantedBy != null` (line
  ~648), which virtual rows carry. Add a regression test pinning
  picker-invisibility if cheap.
- Vocabulary stays `User Share (sharer/recipient/subject)`.

## 6 — Tests / e2e / docs (same change, rollback-safe)

- Backend tests (`backend/src/tests/`, extend `user_share_routes.rs` /
  `personal_reads.rs` style): album-scoped grant emits exactly one virtual row
  with the exact fields above; root grant emits the real root and NO virtual
  row; revoke removes it; unrelated user sees neither rows nor virtual row; id
  stability (two calls + pure-function unit test of the constructor); virtual
  id resolves in no dir helper (`None`).
- Frontend vitest: `isVirtualGrantorRoot` + strip rendering from fixture rows
  (virtual + real-root dedup case); `userShareGroups.test.ts` unchanged
  expectations hold.
- E2E `frontend/tests/playwright/scenarios/personal-grant-*.yaml`:
  `personal-grant-album-scope.yaml` (replace `shared-with-<sharer>` /
  `shared-album-<id>` asserts with `virtual-root-<sharer>` + entry navigation;
  sibling hidden; timeline clean), `personal-grant-root-flow.yaml` +
  `personal-grant-two-grantors.yaml` (assert NO virtual root for root-granted
  sharers; grid-root navigation unchanged).
- Docs: `docs/frontend.md` (User Shares section — replace the
  `SharedWithMeSection.vue` paragraph), `docs/design.md`, authz-model docs:
  document server-emitted virtual grantor roots, the id namespace, and the
  dedup rule. `.plan/shared-with-me-section.md` stays `done` (history).

## Verification

- `just frontend-check` + `just frontend-test`.
- `just backend-test` (cargo nextest, `PICASU_WEAK_PWHASH=1`), incl. new
  virtual-row tests.
- Targeted playwright: `personal-grant-album-scope.yaml` (virtual-root entry +
  navigation), `personal-grant-root-flow.yaml` /
  `personal-grant-two-grantors.yaml` (dedup).
- Manual: admin/pepe sandbox — pepe grants `pepe/nature` (album scope) to
  admin; as admin, `/my-albums` shows a `pepe` virtual root card in the main
  view; opening it reaches `nature`; sibling content hidden; revoke removes
  the card on refetch.

## Sequencing (rollback-safe)

Single change: backend emission + `MyAlbumsPage` swap + section removal +
e2e/docs updates together. Rollback is a single revert. No migration, no API
versioning (same endpoint, same shape — old clients ignore the extra row as
just another granted album row pointing at an unresolvable id they never
navigate to... note: old clients WOULD list it via any granted-rows listing;
acceptable within one atomic rollout).

## Resolved decisions

1. Single-grant cards link directly to `/album/<id>`.
2. Virtual rows render as grid-styled cards within the My Albums main view;
   they cannot be native prefetch-grid items (no TREE record).
3. Testids are `virtual-root-<sharer>` on root cards and
   `virtual-root-album-<id>` on expanded entries.
