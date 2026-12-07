---
status: done
type: feature
priority: high
area: backend
---

## Problem

Roots-mode admission (`get_prefetch.rs`, `personal_only_roots` branch) puts
every grant-covered album into `/my-albums` as a flat tile. A grant on
`username/foo/bar` therefore piles `bar` into the roots grid and destroys the
folder structure. Required: `/my-albums` shows exactly one entry point per
grantor (virtual root `username`); opening it drills into the granted subtree
with folder structure preserved (relative paths below the grantor root;
ungranted intermediates stay non-target labels — unchanged rule).

Prior decisions still stand: same API/auth/shapes, server-exposed roots (no
pure client-side synthesis), main-grid placement, single-grant direct link
where it still makes sense.

Tree state (verified by file reads; `git log` was unavailable in this
session): roots-mode admission present (`filter_items` grant-covered branch +
`has_root_user_share` whole-root carve-out), `AlbumChip` subtitles present, NO
virtual rows, NO strip component, NO `SharedWithMeSection` /
`groupSharedSubAlbums`. Superseded background:
`.plan/virtual-grantor-roots.md` (status `done`, reverted emission
`db10b59c`).

## Recommendation: (a) virtual rows as entry points, admission repurposed for drill-in

- **Reject (b) client-side grouping.** Directly contradicts the standing
  server-exposed-roots constraint. No further argument needed.
- **Reject (c) topmost-granted admission in roots mode.** "Topmost" is
  ill-defined under overlapping grants (root + album grants from one sharer,
  nested album grants, multi-grantor trees) and still flattens structure
  whenever a grantor has two top-level grants. It also leaves the
  intermediates problem unsolved. It is a new grouping primitive with new edge
  cases — the third rewrite we want to avoid.
- **Adopt (a): restore server-emitted virtual rows as the per-grantor entries
  in `/my-albums`; remove sub-album admission from the roots grid; reuse the
  admission predicate for the drill-in view.** All pieces already exist or
  existed: virtual-row shape/predicate/dedup rule (superseded doc §§1–4),
  admission predicate (`generate_filter_admitting_non_root` +
  `grant_covered`), tile subtitles. This is a re-composition, not a new
  mechanism.

## 1 — `/my-albums` roots grid (revert flattening, restore entries)

- Backend: re-add virtual-row emission to `get-albums` per superseded doc §1
  (id `virtual:grantor:<sharer>`, fields as specified, derived from emitted
  granted rows, dedup against a readable real grantor root). Same endpoint,
  same auth, same shape.
- Backend: gate the `personal_only_roots` grant-covered admission OUT of the
  roots query — roots grid admits own roots + real root-grant tiles + virtual
  rows only. Do NOT delete the predicate; it moves to §2.
- Frontend: `MyAlbumsPage` renders virtual rows from `albumStore` (predicate
  `isVirtualGrantorRoot`, prefix `virtual:grantor:` — same as superseded §5).
  Every grantor entry, single- or multi-grant, navigates to the drill-in route
  (§2): one path, no direct album link exception and no inline expansion.
- Testids kept: `virtual-root-<sharer>` on entry cards,
  `virtual-root-album-<id>` on drill-in tiles.

## 2 — Drill-in target: new route `/my-albums/:sharer`

- New route (not album-route reuse, not embedded expansion): album route shows
  one album's contents and cannot render intermediate labels; inline expansion
  duplicates navigation state and has no deep link. A route gives breadcrumb,
  back-button, and shareable deep links for free.
- Route table: add `{ path: '/my-albums/:sharer', … }` alongside
  `createRoute('my-albums', …)`. Static `view/:assetId` child outranks the
  `:sharer` param, so no conflict; note the reserved word (a sharer literally
  named `view` collides — reject/document, same class of caveat as picker
  synthetic keys).
- View: reuse `MyAlbumsPage`/`GalleryMain` with a sharer-scoped query:
  `include_personal=true` WITHOUT `root_album:true`, plus a sharer-scoped
  filter (expression or backend mode flag keyed on the route param — backend
  detail, same `GuardUser` auth). Admission predicate from §1 (relax root
  condition only, still non-trashed album + live share + rest of query) now
  triggers on THIS mode instead of roots mode, additionally constrained to
  `owner == :sharer` rows. No new endpoints, guards, or shapes.
- Rendering: real granted album tiles at relative paths with real
  covers/counts (admission serves native rows); `AlbumChip` subtitle shows the
  path relative to the grantor root (`foo/bar`), ungranted intermediates as
  labels only (unchanged rule); breadcrumb back to `/my-albums` (extend the
  existing `GalleryBar` `root === 'personal'` mapping with the sharer scope).
- Album-scoped grants: every entry opens the drill-in; a single granted album
  is one tile there. Root grants unchanged: real root tile, NO virtual row
  (existing `has_root_user_share` carve-out + dedup rule).

## 3 — Prune semantics (unchanged, falls out of existing gates)

- Revoke / trash-last-row / move-out-of-scope / delete: granted rows drop from
  `get-albums`, virtual row disappears by the emitted-rows derivation; in-grid
  drill-in rows drop via the same `fetchAlbums` full re-sync. No new
  invalidation (same as superseded §4).
- Timeline: untouched — drill-in mode is never sent by timeline views;
  `allow_user_shared=false` there as today.

## 4 — Tests / e2e / docs

- Backend: restore virtual-row unit/integration tests (superseded §6: emission
  fields, id stability + non-resolution, root-grant dedup, revoke pruning);
  add drill-in admission tests (sharer-scoped mode admits granted non-roots of
  that sharer only, still rejects trashed/unshared/other-sharer rows; roots
  mode no longer admits non-roots).
- Frontend vitest: `isVirtualGrantorRoot` + entry rendering; drill-in route
  param → query mapping; picker-invisibility of virtual rows (unchanged
  expectation).
- E2E (`frontend/tests/playwright/scenarios/personal-grant-*.yaml`):
  `album-scope` asserts `virtual-root-<sharer>` entry + drill-in navigation
  with structure preserved (sibling hidden, intermediate label non-target,
  timeline clean); `root-flow` + `two-grantors` assert NO virtual row for
  root-granted sharers; add/extend a drill-in scenario (revoke inside drill-in
  prunes entry on refetch).
- Docs: `docs/frontend.md` (My Albums granted tiles → entry + drill-in),
  `docs/design.md` + `docs/authz-model.md` (roots vs drill-in admission
  modes), keep vocabulary `User Share (sharer/recipient/subject)`.

## 5 — Sequencing: keep vs revert (no third rewrite)

Keep:

- `AlbumChip` subtitles (`5801b55b`) — reused verbatim for relative-path
  context on drill-in tiles.
- `get-albums` `grantedBy` marking + `albumStore` foreign-row guard — source
  for virtual-row derivation and drill-in filtering.
- `has_root_user_share` + whole-root carve-out — root-grant entry behavior
  unchanged.
- Admission predicate machinery (`generate_filter_admitting_non_root`,
  `grant_covered`, `row_visible`/`allow_user_shared`) — re-triggered on
  drill-in mode instead of roots mode.

Revert / restore:

- REVERT roots-mode sub-album admission (the flattening branch) — roots grid
  goes back to roots-only.
- RESTORE virtual-row emission in `get-albums` (+ `MyAlbumsPage` entry
  rendering) per superseded §§1/5, with multi-grant cards navigating to
  `/my-albums/:sharer` instead of inline expansion.

Single atomic change (backend emission + admission re-trigger + route/view +
e2e/docs); rollback is a single revert. No migration, no API versioning.

## Resolved decisions

1. Multi-grant entry behavior: plain navigation to `/my-albums/:sharer`.
2. Navigation is uniform: every album-scoped grantor entry goes through the
   virtual root and drill-in, including single-album sharers; the top-level
   `/my-albums` shows the caller's own root plus one virtual entry per
   album-scoped grantor.
3. Root grants stay on the real root tile (no virtual row), unchanged.
4. Drill-in mode is keyed by the `sharer` prefetch query param; a share-role
   caller cannot use it.

## Follow-up (2026-12-06)

Two UX gaps closed on the delivered feature; history above retained.

- Grantor entries are native tiles in the grid scroll flow. The
  `virtual:grantor:` rows still cannot enter the worker snapshot, so
  `VirtualGrantorRoots` now renders one album-chrome tile per grantor above
  the virtualized buffer inside the gallery scroll container. Each tile shows
  the topmost granted album's cover (resolved through the existing
  sharer-scoped prefetch plus the row's serving token), the sharer as title,
  and the live granted-album count as subtitle. Single- and multi-grant
  sharers use the same tile and both open the drill-in.
- The drill-in is a hierarchy rather than a flat grid. `buildGrantedAlbumTree`
  derives grantor-relative folder levels from the already-authorized granted
  rows; ungranted intermediates are expandable, non-target labels, leaves
  reuse the native album tile (with the relative-path chip subtitle) and link
  to `/album/<id>`, and the breadcrumb follows the expanded folder path. The
  drill-in snapshot contains only granted albums, so the hierarchy loads those
  rows through the existing data worker and causes no new API or auth surface.

Tests: `grantedAlbumTree.test.ts`, updated `VirtualGrantorRoots` and new
`GrantedAlbumTree` browser tests, and the `personal-grant-*` e2e scenarios now
drive tile entries and intermediate folder expansion.

## Visual parity follow-up (2026-12-06)

The entry tile and drill-in diverged from the standard album presentation; the
fix reuses the same tile component and footprint instead of bespoke styling.

- Entry tiles use `NativeAlbumTile` at the standard square album size via the
  shared `albumTileSize` helper and `useAlbumTileSize` composable, matching
  real root album tiles (the previous 3:2 entry tile was larger).
- The drill-in is no longer an expand-in-place hierarchy. Every level renders
  the standard album grid: granted albums are native tiles linking to
  `/album/<id>` (grantor-relative subtitle kept), and intermediate folders are
  native folder tiles with identical chrome that navigate one level deeper.
- The drill-in route gained a repeatable sub-path
  (`/my-albums/:sharer/:subPath(.*)*`), so every level is deep-linkable and
  the breadcrumb follows the URL. `buildGrantedAlbumTree` still derives the
  tree; `grantedLevelNodes` selects the current level.
- Tests assert square tile parity and leveled navigation in vitest and
  `personal-grant-album-scope.yaml`.

## Single-tile follow-up (2026-12-06)

A granted album with granted child albums was rendered twice at its level:
once as a folder tile (the node had children) and once as its album tile. With
grantor data shaped like `food` plus `food/2022` and `nature/animals` plus its
subtree, `/my-albums/:sharer` showed three top tiles instead of two.

- `GrantedAlbumTree` now renders a folder tile only for a pure intermediate
  (`album === null`). A node that is itself a granted album renders only its
  album tile (`/album/<id>`), even when it also has granted children: the
  standard album view already shows that album's contents and child tiles, so
  the drill-in folder for the same node was redundant.
- Pure intermediates keep navigating deeper in the drill-in; breadcrumb, route
  paths and test ids are unchanged (`granted-folder-<path>` only where no
  album exists, `virtual-root-album-<id>` for albums). The tree still keeps
  child nodes so direct deep links to a granted album's subtree continue to
  resolve.
- `GrantedAlbumTree.browser.test.ts` adds a regression case (granted album
  with a child album renders exactly one tile and opens `/album/<id>`); the
  existing scenarios had no assertion encoding the double render.

### Album chip alignment (2026-12-06)

Album chips with a granted-relative-path subtitle overflowed the fixed
`small`/`comfortable` VChip height: two 18px lines sat inside a 22px chip, so
the title rendered above the chip background and the subtitle below it.

- `AlbumChip` now sizes the chip to `height: auto` and reserves two 18px lines
  for its content, so the title keeps the same baseline with or without a
  subtitle and both lines stay inside the chip. Plain album and folder chips
  keep an empty second row (no span is rendered for a missing subtitle).
- `MainBlock.browser.test.ts` pins the granted label/subtitle text, the
  absence of an empty subtitle span, no vertical overflow, and an identical
  title offset from the bottom-anchored chip with and without a subtitle.

## Title-only tiles follow-up (2026-12-06)

Granted tiles must render exactly like normal album tiles. The second chip
line was removed everywhere, including the reserved two-line height: album
chips render their title only, granted or not.

- `AlbumChip` dropped its `subtitle` prop and the reserved two-line layout; it
  is a plain single-line label chip again.
- `ChipsContainer.grantedSubtitle`, `NativeAlbumTile.chipSubtitle`,
  `VirtualGrantorRoots`' `subtitle` field and the drill-in chip subtitles are
  gone. `grantorEntries`/`grantedSubPath` remain for the tree and
  `topmostGrantorEntry` for the entry cover; nothing subtitle-specific is left
  dead.
- Vitest browser tests now assert a single title line for granted and plain
  tiles; `personal-grant-album-scope.yaml` no longer asserts relative-path
  subtitles.

## Breadcrumb and header follow-up (2026-12-06)

Two chrome inconsistencies in the delivered drill-in; the grid tiles and
hierarchy behavior are unchanged.

- The drill-in toolbar showed the sharer name as the page title, duplicating
  the breadcrumb. It now renders the base `My Albums` title (the roots view is
  unchanged), so the breadcrumb is the only place the grantor is named.
- Breadcrumbs are uniform across the grantor flow. `buildGrantorBreadcrumbs`
  builds `My Albums / <sharer> / <path…>` from the granted rows: a granted
  album segment links to `/album/<id>`, an ungranted intermediate to the
  matching drill-in level, and a whole-root grant keeps its album as the
  trailing crumb. The drill-in breadcrumb uses the same trail; the album view
  reached from a grantor renders it too, while own and global albums keep
  their previous trail.
- Long grantor trails use the house shortening rule shared with
  `ServerFilePicker` (`breadcrumbDisplayItems`): the pinned head is
  `My Albums` plus the sharer, the middle folds into one overflow marker, and
  the last three crumbs stay visible. The sharer is never collapsed away while
  another crumb remains.
- Tests: unit coverage for the shortening rule and trail targets, a
  `GalleryBar` browser test for the title and granted album trail, an extended
  `GrantedAlbumTree` browser test for the `My Albums` root crumb, and
  `personal-grant-album-scope.yaml` now asserts the title, crumb presence and
  the album-view prefix.

## Breadcrumb placement follow-up (2026-12-06)

The drill-in trail still rendered as a second row in the page content below a
toolbar that showed only the `My Albums` title. The toolbar now carries the
trail itself.

- `GalleryBar` detects the sharer drill-in (including sub-paths) from the
  route and renders the grantor trail in the existing toolbar title area
  instead of the plain page title. Targets and the pinned
  `[My Albums, sharer]` collapse rule are unchanged.
- `GrantedAlbumTree` no longer renders an in-content breadcrumb row. The
  `granted-breadcrumb` container and `granted-breadcrumb-<path>` item test ids
  moved to the toolbar, so e2e keeps addressing the same elements; the
  album-view trail is untouched.
- Browser tests assert the toolbar trail and its placement, the absence of a
  content breadcrumb row, and the collapse rule. `personal-grant-album-scope`
  now counts one trail and no longer asserts a drill-in page title.

## Granted album title duplicate follow-up (2026-12-06)

Opening a granted album still rendered the plain `My Albums` page title beside
the grantor trail (`My Albums / My Albums / <sharer> / <album>`): the album
branch of `GalleryBar` always rendered its title link and then the trail.

- The album view now replaces its title with the grantor trail, matching the
  drill-in: `page-title` is absent whenever the trail is a grantor trail, and
  own/global albums keep the existing title and unprefixed trail.
- The album-view trail carries the same `granted-breadcrumb` container test id
  as the drill-in and omits the leading divider in that case, so the toolbar
  shows exactly one row and one `My Albums` segment.
- `GalleryBar.browser.test.ts` asserts the absent title, one trail, one
  `My Albums` segment and intact targets, and pins the own-album title. No
  `personal-grant-*` assert encoded the doubled crumb.

## Own/global album title duplicate follow-up (2026-12-07)

The same duplication remained on own and global album views: the album branch
always rendered the `My Albums` (personal) or `Albums` (global) title link
beside a trail whose first crumb was the same root label, producing
`My Albums / My Albums` (and the same for sub-albums).

- The album view now follows the granted treatment: a non-empty trail replaces
  the page title, and the title link renders only as the fallback when the
  trail is empty (the album row is missing from the store).
- The leading divider is gone for every album trail (condition unified to
  `index > 0`), so an ungranted own/global trail no longer starts with a
  dangling `/` once the title is removed.
- Drill-in and granted-album behavior, test ids, the own-root `My Albums`
  label and sub-album trails are unchanged. `page-title` remains in non-album
  views and in the empty-trail fallback.
- `GalleryBar.browser.test.ts` replaces the own-album-title expectation with
  browser cases for the own root (single `My Albums`, no title, album-view
  target), a sub-album (`My Albums / parent / child`, no leading divider), a
  global album (trail replaces the `Albums` title) and an unknown album (title
  fallback). No e2e encoded the doubled crumb.

## Own-root username crumb follow-up (2026-12-07)

Own trails lagged behind grantor trails: the own personal root rendered as
`My Albums`, so an own album trail was a bare chain with no view crumb. Own
trails now mirror the grantor shape.

- The own personal root row labels itself with `row.owner` (the caller's
  username) instead of `My Albums`; the `My Albums` view crumb
  (`to: '/my-albums'`) is prepended to the walked trail, so an own root shows
  `My Albums / <username>` and an own sub-album
  `My Albums / <username> / … / <album>`.
- The parent-chain walk and the existing last-four shortening cap are
  unchanged; the view crumb prefixes the shortened walk. Granted trails,
  drill-in trails, global trails (`Albums / …`), the unknown-album title
  fallback, and the picker/My Albums grid tile labels are untouched.
- `GalleryBar.browser.test.ts` own-root/sub-album cases assert the
  two-crumb-plus shape, `My Albums` (`/my-albums`) and username
  (`/album/<ownRootId>`) targets, no page title and no leading divider. No e2e
  encoded the old single own-root `My Albums` crumb; `personal-grant-*`
  assertions are unchanged.
- Docs: `docs/frontend.md` and `docs/design.md` trail descriptions now state
  the own `My Albums / <username>` shape.

## Global-root view crumb follow-up (2026-12-07)

Replacing the global album page title with the trail dropped the home label: a
global trail rendered `<root> / …` with no leading view crumb.

- `GalleryBar`'s parent-chain walk now records whether it terminates at a
  global root (`root === 'global'`, no parent) and prepends the `Albums`
  (`/albums`) view crumb to the shortened trail, mirroring the own `My Albums`
  rule. Own, granted and drill-in trails, the last-four shortening and the
  unknown-album title fallback are unchanged; a walk broken by a missing row
  gets no prefix.
- `GalleryBar.browser.test.ts` global root and sub-album cases assert
  `Albums / <root> / <album>` targets, no page title and no leading divider.
- No e2e encoded the prefix-less global trail; the album-view scenarios
  neither assert nor depend on it. The docs describe the own shape only, so
  they are unchanged.

## Breadcrumb and entry flicker follow-up (2026-12-07)

Navigating between albums (and in and out of the grantor drill-in) flashed the
toolbar: the album branch rendered its stock fallback title (`Albums` /
`My Albums`) while the trail resolved to empty, then swapped to the full
trail. The roots page had the matching gap: grantor entries and the
virtualized grid visibly emptied and repopulated during a (re)fetch.

- `albumStore.fetchAlbums` builds the filtered map locally and assigns it in
  one swap. A fetch that parses and filters successfully therefore replaces
  the previous complete set without an observable empty interim; a failed
  fetch keeps the previous rows and `fetched` unchanged as before.
- A gallery unmount no longer empties the album store. `invalidate()` marks
  the set stale (so the next prefetch refetches) but keeps the rows, so the
  toolbar trail, `VirtualGrantorRoots` entries and the drill-in tree render
  the previous set until the new one lands. Without a session there is no next
  viewer, so `invalidate()` drops the rows; explicit logout and session
  teardown still use `clearAll`.
- `GalleryBar`'s album branch renders neither the fallback title nor a trail
  while the store is empty and unfetched. It reserves the title slot with a
  fixed-height placeholder (`page-title-placeholder`) instead, so resolving
  the trail does not shift the toolbar. Once rows exist (including a stale
  refetch set) today's trail/fallback logic applies unchanged.
- The grid showed an empty area while the prefetch was unresolved or while a
  known snapshot waited for its first row layout. `Gallery.vue` now renders
  `GalleryLoadingPlaceholder` for that window: a zero-height sticky slot pins
  the existing fixed-geometry skeleton cells to the viewport at every scroll
  position, still below the grantor header. Prefetch/row semantics are
  unchanged; only the interim rendering is gated.
- Tests: `albumStore` unit cases for the in-flight swap, failed refetch and
  invalidate (with and without a session); `GalleryBar` browser cases for the
  reserved placeholder (no title, no crumbs) and for navigating on a stale but
  populated store without a fallback flash; a `VirtualGrantorRoots` case
  keeping entries while `fetched` is false; `gridLoading` predicate cases and
  placeholder geometry/pinning cases. No e2e assertion encoded the old interim
  gap.
