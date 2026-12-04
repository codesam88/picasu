---
status: in-progress
type: feature
priority: high
area: backend
---

## Notes

Working spec for identity-bound personal sharing. Track A first; local only.
Depends on `.plan/root-relative-asset-paths.md` (grant subject resolves via
`(root, rel)`; absolute resolved only at the filesystem boundary). Refine in
place; keep concise.

## Problem / purpose

There is no way to give another user durable access to a personal tree: shares
are per-album bearer capabilities that any holder can copy and pass on, carry
no grantee identity, and cannot express "all of Alice's personal albums"
without minting one link per album.

## Settled decisions

- Track A first; cross-site federation stays out of scope.
- Subject is the personal root plus selectable sub-albums.
- V1 read-only; full (move/delete/curate) deferred to phase 3. Schema reserves
  `permission` but v1 stores `read` only; `write_gate` stays owner-only.
- Local instance only; no cross-site grant in this plan.
- Grants live only inside the grantor's personal space: moving the subject to
  public/global or another user's scope removes the grant.
- Trash is a flag: grants survive trash/restore, pruned on real delete or
  out-of-scope move.
- Share mint: owner==caller for personal, any logged-in user for public;
  grantee on foreign personal cannot mint.
- Revoke is immediate via per-grantee `grantsRevision` in prefetch cache key
  and `ClaimsSnapshot.grantsRev`; renewal and `get-data` reject on mismatch
  (distinct 401 → client refetches, no logout).
- Timeline excluded v1: granted items appear only in shared-with-me roots,
  never merged into timeline even with `include_personal=true`.
- Usernames visible to logged-in users (picker free-type + list); hidden from
  share/anonymous holders. `GET /get/users` becomes `GuardUser` with
  role-filtered fields (admin: full `UserSummary`; non-admin: `userId` only).

## Solution strategy

Chosen: identity-bound grant table `{grantor, grantee, subject: Root |
Album(id), permission: read}` consulted in `visible_to` and in
listing/prefetch. Grants are revocable per user, never copyable, and compose
with the existing filesystem-source-of-truth prefix ownership. `AlbumInfo`
keeps its shape `{root, owner, dirPath rel, parentAlbumId}` plus a `grantedBy`
marker; the picker builds trees locally as today.

Naming: `grantor/grantee/grant/grantedBy` stay; `subject` (not scope),
`permission` (not access, avoids share-flag collision), `grantsRevision` per
grantee (not version, avoids token `ver` collision; token field `grantsRev`).

Rejected alternatives:

- Bearer share-as-root (one link for the whole personal root): copy escalation
  with no per-user revoke; leak of the link equals leak of the tree. Decisive
  drawback: cannot revoke one user without rotating for all.
- Whole-root symlink/copy into grantee tree: duplicates storage or watcher
  state and diverges on rename/move. Decisive drawback: breaks
  filesystem-source-of-truth and doubles indexing cost.

## Iterative plan

Each increment ships independently with observable behavior and gates.

### I1 — Storage and read gate

Scope: `storage/db.rs` (grant table + per-grantee `grantsRevision`, atomic
bump on grant write), `model/` grant struct, `storage/files.rs`
`visible_to` grant-aware (read only). `write_gate` unchanged (owner-only).
Validation at grant time: subject resolves to `Personal{owner==grantor}`;
self-grant, duplicate, and unknown-grantee rejected; overlap is union (root +
sub grants coexist, revoke closes only its subject). Done: round-trip +
bump + overlap + self/duplicate/foreign-subject unit tests; `just
backend-test` green. Demo: `visible_to` unit-level only, no API change.
Non-goals: sub-album UI, write flag, re-share (default deny).

### I2 — Read path with immediate revoke

Scope: `get_list.rs` (`grantedBy` marker, keep granted rows),
`get_prefetch.rs` (`row_visible` grant-aware, timeline excludes granted,
`personal_only_roots` grant union for MyAlbums only), `expression.rs`
`ParentAlbum`, `dir_album.rs` resolve (bare `root:personal` stays caller;
grantor tree only via `root:personal:<grantor>` or granted `albumId`), cache
key + `ClaimsSnapshot.grantsRev`, renewal/`get-data`/`get-rows` and
`renew-hash-token` mismatch reject. Done: grantee lists granted roots in
MyAlbums; revoke kills next prefetch and outstanding snaps; foreign personal
still 404-no-oracle; `just backend-test`. Non-goals: Settings UI.

### I3 — Share-mint and user-list hardening

Scope: `create/edit/delete_share` require owner==caller for personal (public
unchanged), `get/users` → `GuardUser` with role-filtered fields. Done: grantee
cannot mint on foreign personal; non-admin list returns ids only, share/anon
401; `openapi-check` + matrix regen. Non-goals: admin grant edit (except
cleanup view in I4).

### I4 — Settings, picker, admin cleanup

Scope: grant CRUD routes + Settings manage view (add by userId + subject via
`AlbumPicker` select mode, revoke per row), `albumStore` keep-granted +
shared-with-me section grouped by grantor, admin all-grants view
(delete/adjust for disabled grantors). Picker: no shape change; granted rows
reuse `childrenOf`/`pathToAlbum`; granted subject never usable as grant
subject or move destination (re-share/write denied with message). Done: owner
grants/revokes end to end; `just frontend-test`; `openapi-check`. Non-goals:
expiry/password, group grants.

### I5 — Lifecycle and scan guardrails

Scope: prune grants on real delete and out-of-scope move (same write, revision
bump); trash/restore keeps grants; user delete prunes both sides, disable
no-action; Scan Now/watcher unchanged (no widening); revoke/prune deletes DB
rows only, never files; `DIR_ALBUM_CACHE` re-key paths covered by existing
move handling. Done: move to public drops grant + bump; delete prunes;
`just backend-test`. Non-goals: trashed sweep/quota (separate backlog).

### I6 — Docs, matrix, assurance

Scope: `docs/authz-model.md` (AUTH-17/18 grant extension), matrix regen,
negative tests: foreign omitted, revoke kills prefetch + renewal, version
reject (not 300s wait), cross-owner write denied, admin-as-user no bypass,
`shareList` no leak, bare-root never yields grantor, move-prune, trash-keeps.
Gates: `just backend-test` (`PICASU_WEAK_PWHASH=1` nextest), `just
frontend-test`, `just check`, `just docs-check`. Non-goals: federation.

## Open risks

1. Re-share by grantee: default deny; needs explicit decision before any
   forward-grant flag.
2. Grantor `shareList` visibility: granted albums must not leak via grantor
   filtering.
3. Scan roots: granted trees must not widen Scan Now or watcher subscriptions.
4. Ex-employee: disabled grantor's grants stay readable until delete; noted,
   no action v1.
