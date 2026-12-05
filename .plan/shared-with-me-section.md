---
status: done
type: feature
priority: high
area: frontend
---

## Notes

Root grants surface as grantor roots in My Albums (prefetch union, pinned).
Album-scoped grants have no entry point there: the grantor root is not
covered, and the granted album is not a root album — so grantees cannot
discover them. Fix: a "Shared with me" section on My Albums rendering granted
subtrees with their path context, plus API tests pinning the listing contract.

## Problem / purpose

joe grants jane `$USERS_HOME/joe/archive/holiday`. Jane's My Albums shows only
her own tree; the grant is invisible until she guesses the album URL.
Discovery must not require knowing the asset id.

## Settled decisions

- Frontend-only listing: `GET /get/get-albums` already returns granted albums
  with `grantedBy` + owner-prefixed relative `dirPath`; the section renders
  from `albumStore` (no prefetch/backend change).
- Section lists **album-scoped grants only** (rel != owner): root grants keep
  browsing through the main grid's grantor root (no duplication).
- Path context from the granted rel itself (no new leak: the grantee already
  receives the full rel): `joe/archive/holiday` renders as group `joe` →
  `archive` → card `holiday` linking to `/album/<id>`. Ungranted intermediates
  are labels, never navigation targets.
- Timeline stays excluded (unchanged); direct `/album/<id>` serving unchanged
  (already covered).

## Implementation steps

### 1 — Backend API tests (no behavior change)

Scope: `backend/src/tests/` (extend `user_share_routes.rs` /
`personal_reads.rs`). Assert: outgoing/incoming/admin list entries carry
sharer/recipient/subject; album-scoped `get-albums` row has owner-prefixed
relative `dirPath` and `grantedBy`; My Albums prefetch omits the non-root
granted album (entry points are the new section, not prefetch); timeline omits
it. Done: `just backend-test` green. Non-goals: serving logic changes.

### 2 — Shared-with-me section

Scope: new `frontend/src/script/utils/sharedAlbumTree.ts` (rel → nested nodes,
owner prefix stripped, ungranted intermediates as labels) + vitest; new
`SharedWithMeSection.vue` (grantor groups, album cards link to `album` route);
`MyAlbumsPage` renders it when non-empty and ensures `albumStore.fetched`.
Done: `just frontend-check` (tsc/eslint/prettier)
+ vitest green. Non-goals: cover art, in-grid mixing.

### 3 — E2E + docs close-out

Scope: extend `personal-grant-album-scope.yaml` (joe→jane flow: My Albums
shows joe section with archive/holiday path, card navigates, sibling stays
hidden, timeline clean); `docs/frontend.md` shared-section note; mark done.
Done: full `just frontend-playwright` green.

## Open risks

1. Root-grant subtrees and section entries coexist for overlapping grants;
   covered albums reachable both ways — accepted, same rows.
2. Deleted/revoked grants disappear on next `fetchAlbums`; in-session
   staleness follows the existing re-sync rules (logout/in-place revoke
   refetch).
