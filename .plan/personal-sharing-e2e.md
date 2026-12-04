---
status: done
type: feature
priority: high
area: testing
---

## Notes

E2E coverage for identity-bound personal grants (v1 read-only). Backend pins
exist (`personal_grant_routes`, `personal_grant_lifecycle`, `share_ownership`
grantee cases); nothing drives the UI flow or the two-user interaction. Refine
in place; keep concise.

## Problem / purpose

No YAML scenario grants access between two users and observes the outcome: the
Settings Sharing tab, the shared-with-me roots, revoke while viewing, and the
re-share/move refusals are all unexecuted in a browser. A backend regression
that breaks the grantee view would pass every gate until a human clicked
through it.

## Settled decisions

- Cases live in `frontend/tests/playwright/scenarios/` (Zod-validated YAML,
  `just frontend-playwright`).
- Base case drives the real UI (Settings Sharing tab); corner cases may mix UI
  with API/fixture setup for speed — each case records which.
- Multi-user sessions in one scenario only if the interpreter supports
  re-login; otherwise split per-user scenarios with fixture/API handoff
  (verify first, do not assume).
- Refusal UX is pinned as implemented (message vs absent control), never as
  wished-for: check the UI first, then assert that.

## Cases

### 1 — Root-grant base flow (UI end to end)

Alice seeds a personal album + photo. In Settings Sharing she grants her
personal root to bob (user-list autocomplete + scoped personal picker). Bob
logs in: shared-with-me section lists alice's tree, album opens, photo serves.
Bob's timeline does not merge the granted photo; alice's views unchanged.
Grantee display name shows the grantor.

### 2 — Sub-album scope (UI + API)

Grant covers one sub-album only. Bob sees that album and its photos; a sibling
album and a root-level photo stay invisible (absent rows, no 403 surface).
Covers the union rule without re-testing the backend pin.

### 3 — Revoke while viewing (UI)

Bob opens a granted photo; alice revokes. Bob's next navigation/prefetch
re-seeds: the photo/album is gone, bob is still logged in (no login redirect,
no share-password modal). Pins the distinct 401 refetch path.

### 4 — No re-share, no move-in (UI refusals)

Bob opens the share flow on a granted album (refused, message or absent
control — pin actual) and picks a granted album as a move destination in
AlbumPicker (refused with message, no request). Owner-side: only own albums
are valid grant subjects (selecting a granted row in the grant picker is
refused).

### 5 — Trash keeps, delete prunes (UI + API)

Owner trashes the shared album: bob loses visibility while trashed; restore
returns it (grant intact). Permanent delete removes it for bob with no
resurrection (recreating the same path mints a new album id and does not
revive the grant).

### 6 — Two grantors group (UI)

Carol also grants bob a subject. Bob's shared-with-me groups by grantor (alice
group, carol group), each navigable.

## Gates

New scenarios green via `just frontend-playwright` (filtered runs while
developing, full e2e before merge); `just frontend-test` vitest unaffected;
`just docs-check` if scenario docs touch the matrix.

## Non-goals

Bearer-share flows (covered); write grants (phase 3); cross-site mounts (Track
B); backend pins already covered in I1–I5.
