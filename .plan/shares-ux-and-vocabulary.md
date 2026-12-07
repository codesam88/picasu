---
status: done
type: feature
priority: high
area: frontend
---

## Notes

Unify the sharing vocabulary (User Share = between-user grant, Public Share =
bearer link) across UI, docs, code, API, and stored formats, and rework the
sharing surfaces around it: tabbed `/shares` page, Share Album dialog options,
`/config` scoped to global admin views. Refine in place; keep concise.
Supersedes the "Personal Share" working title used during I1–I6 (now User
Share).

Follow-up: the `/shares` page and its nav entry were removed; the User Shares
and Public Shares panels now render as tabs in the user Settings modal
(`UserSettingsModal.vue`), with `ChangePassword` below them.

## Settled decisions

- Canonical vocabulary: **User Share** / **Public Share** (concepts, UI
  strings, docs, new identifiers). "Personal Share" is retired.
- Tabs read **User Shares | Public Shares** (as specified, not aligned to
  "Personal").
- Rename scope is **everything, including the API** (Tier 0+1+2+3).
- Grant management moves to `/shares` (User Shares tab: outgoing only; inbound
  browsing stays in My Albums granted roots). `/config` keeps **admin cleanup
  only** (all-user-shares view) — no user-facing grant UI there.
- Outside the user's own personal albums the User Share option is **disabled
  with a reason** (greyed + tooltip), never silently hidden.
- Nav Sharing item points at `/shares` (not `/config`).

## API design (proposed, breaking — unreleased, no migration)

User shares (renamed from `/post/grants` et al; same semantics):

- `POST /post/user-shares` (create; caller == sharer)
- `GET /get/user-shares/outgoing`, `GET /get/user-shares/incoming`
- `GET /get/admin/user-shares` (admin cleanup list)
- `DELETE /delete/user-shares` (revoke own),
  `DELETE /delete/admin/user-shares`

Public shares keep their existing paths (`/post/create_share`,
`/put/edit_share`, `/put/delete_share`, `GET /get/share/token`); documented as
the Public Share API. No symmetric rename (churn without benefit on an
already-`share`-named surface).

Stored rows: `PersonalGrant` → `UserShare { sharer, recipient, subject,
permission }`, `GrantSubject` → `UserShareSubject` (same adjacently-tagged
wire shape). Pre-unification rows (external tagging, `grantor`/`grantee`
keys) stay readable through the existing legacy decode fallback, extended
for the key rename. No versioned migration: the feature is unreleased.

## UI design

- `/shares` (LinksPage): tabs User Shares | Public Shares. User Shares tab
  hosts outgoing grants only (revoke per row). Inbound browsing stays in My
  Albums granted roots; no incoming list is kept. Admin cleanup stays in
  `/config`.
- Album Share flow (`ItemShareAlbum` → share dialog): two options, User Share
  | Public Share. User Share disabled with reason outside the caller's own
  personal tree (foreign granted albums included); subject pre-selected to the
  album, grantee via the user-list autocomplete.
- `/config`: Sharing tab becomes admin-only (all-user-shares cleanup);
  non-admin `/config` shows the Server tab only. Nav Sharing item routes
  non-admins to `/shares`.

## Implementation steps

### 1 — Backend rename (mechanical, compiler-checked)

Scope: `model::personal_grant` → `model::user_share` (`UserShare`,
`UserShareSubject`, `sharer`/`recipient` fields), storage helpers, grant
routes → `/post/user-shares` etc., openapi annotations, legacy decode fallback
extended to old keys, backend tests, scenario YAML `api.*` URLs that name
grant routes. Done: `just backend-test` green, `just openapi-check` clean
(spec diff is the rename itself + removed `GrantSubjectRequest`). Non-goals:
behavior changes (assert byte-identical semantics via the unchanged e2e
assertions).

### 2 — Frontend rename + surfaces

Scope: `api/grants.ts` → `api/userShares.ts` (UserShare types), route helpers,
`GrantManagement` → `UserSharesPanel` (+ `AdminUserSharesPanel` kept for
`/config`), AlbumPicker `scope`/`forbidGranted` comments, LinksPage tabs,
album Share dialog options with disabled-with-reason, nav retarget, ConfigPage
tab scoping. Done: `just frontend-check` (tsc/eslint/prettier) + vitest green.
Non-goals: new grant semantics.

### 3 — E2E + docs close-out

Scope: update the six `personal-grant-*.yaml` scenarios (new URLs, new
tab/option flows; add album-dialog option coverage), drop `/config`
incoming-row assertions in favor of My Albums granted-root card assertions
(incoming list no longer has a UI home), terminology in `docs/auth*.md`,
`docs/frontend.md`, `docs/design.md` (User/Public Share, "Personal Share"
retired note), `docs/auth-matrix.md` regen. Done: full
`just frontend-playwright` green, `just docs-check` green, plan set `done`.

## Open risks

1. API rename breaks any out-of-tree client pinning `/post/grants` — accepted
   (unreleased feature, no compatibility promise yet).
2. Stored-row key rename relies on the decode fallback; a missed legacy shape
   fails closed (deny), never open.
3. `share_mintable_to` and other `grant`-named internals are renamed too; grep
   for stragglers (`grant`, `Grant`) must come back clean except the legacy
   fallback and historical comments.
