# Authentication Model

This is the formal model of Picasu's authentication and authorization. It is
the source from which the enforcement rules and the security tests are
derived: `docs/auth.md` describes the mechanism, this document defines what
must be true of it.

The model is bounded to **authority, guards, routes, token derivation, and
share state**. Routing, storage, and image processing are out of scope.

## 1. Trust assumptions

- **Unforgeable tokens.** A token cannot be minted without `auth_key`;
  validation pins HS256. Tokens are therefore treated as authentic capability
  assertions.
- **Trusted perimeter.** The deployer's network or reverse proxy is the trust
  boundary (self-hosted threat model).
- **DB is the only mutable state.** There is no session store; every request's
  authority comes from its token and the DB.
- **A guard is a total decision.** It either establishes a capability or
  rejects; there is no "partial" acceptance.

## 2. Domains and notation

| Symbol        | Meaning                                                                                                                        |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `A`           | albums, identified by album id                                                                                                 |
| `X`           | assets, identified by asset id                                                                                                 |
| `T`           | snapshot ids (millisecond epoch integers)                                                                                      |
| `album(x)`    | the album an asset `x` belongs to                                                                                              |
| `scope(t)`    | the album a snapshot `t` is scoped to (⊥ = unscoped/admin)                                                                     |
| `F ⊆ {M,D,U}` | a share's flags: `M` metadata, `D` download, `U` upload (recorded but not enforced — shares are read-only regardless of flags) |
| `sh`          | a share record `⟨a, F, e, w⟩`: album, flags, expiry `e`, password `w`                                                          |

A share is **live** iff it exists in the DB and `e = ⊥ ∨ now ≤ e` and (if
`w ≠ ⊥`) the presented password equals `w`.

## 3. Authority

Authority is a set of capabilities with a lattice order defined by what they
permit:

```
Act  ::= list(t) | read_meta(x) | read_thumb(x) | read_orig(x)
       | write_meta(x) | write_album(a) | upload(a) | read_config | manage
Res  ::= T ∪ X ∪ A
Cap  ::= ⊤ | Share(a,F) | Snap(a,F,t) | Asset(x,o) | ⊥
```

`holds : Cap → 2^(Act × Res)` is the permission set; the order is
`c ⊑ c' ⟺ holds(c) ⊆ holds(c')`, with `⊥` empty and `⊤` all of `Act × Res`.

| Cap           | `holds(c)` (conditions in brackets)                                                                                          |
| ------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `Share(a,F)`  | `list(t)` `[scope(t)=a]`, `read_meta(x)` `[x∈a ∧ M∈F]`, `read_thumb(x)` `[x∈a]`, `read_orig(x)` `[x∈a ∧ D∈F]`, `read_config` |
| `Snap(a,F,t)` | `list(t)`, `read_meta(x)` `[x∈a ∧ M∈F]`, `read_thumb(x)` `[x∈a]`, `read_orig(x)` `[x∈a ∧ D∈F]`                               |
| `Asset(x,o)`  | `read_thumb(x)`, `read_orig(x)` `[o]`                                                                                        |
| `⊤`           | `Act × Res`                                                                                                                  |
| `⊥`           | `∅`                                                                                                                          |

`bound : Cap → 2^Res` is the resource scope a capability is confined to:

```
bound(⊤)           = Res
bound(Share(a,F))  = {a} ∪ {x | album(x)=a}
bound(Snap(a,F,t)) = {t} ∪ {x | album(x)=a}
bound(Asset(x,o))  = {x}
bound(⊥)           = ∅
```

## 4. Guard denotation

A guard denotes a partial map from a request to the capability it establishes,
`⟦g⟧ : Req ⇀ Cap`. Undefined means the guard rejects.

| Guard               | `⟦g⟧(req)`                                                                                                                                                                                                                                                                                                                                                                                                                     |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `GuardAdmin`        | `⊤` if the request carries a user identity with the admin role (cookie)                                                                                                                                                                                                                                                                                                                                                        |
| `GuardUser`         | the request's `User` identity (admin or not) if its record is live; rejects share tokens                                                                                                                                                                                                                                                                                                                                       |
| `GuardPresenter`    | the request's `User` identity if its cookie identity record is live (`⊤` under the admin role, the viewer identity otherwise); else `Share(a,F)` if it resolves a **live** share `⟨a,F,e,w⟩`                                                                                                                                                                                                                                   |
| `GuardSnapshot`     | `Snap(a,F,t)` if it decodes a snapshot token `⟨caller,a,F,t⟩`, `t` equals the query `timestamp`, and the resolved presenter's identity equals `caller` (user id) or the embedded share (share pair); `caller` is empty only for share-minted tokens                                                                                                                                                                            |
| `GuardHash`         | `Asset(x,o)` if it decodes an asset token `⟨x,o,t,caller,sh⟩`, `hash(x)` equals the URL path segment, and the resolved presenter's identity equals `caller` (or the embedded share for share-minted tokens)                                                                                                                                                                                                                    |
| `GuardHashOriginal` | `Asset(x,o)` if it decodes `⟨x,o,t,caller,sh⟩` with `o = true`, `x` equals the URL path segment, and the resolved presenter's identity equals `caller` (or the embedded share)                                                                                                                                                                                                                                                 |
| `GuardMutate`       | `⊤` if read-only mode is off                                                                                                                                                                                                                                                                                                                                                                                                   |
| `GuardReauth`       | `⊤`-with-proof if the request carries a live session identity of any role and the `X-Picasu-Password` header verifies (constant-time) against that caller's stored argon2id hash; `⊥` otherwise (401 for no/invalid session, 403 for missing/wrong password). Authority is not granted here — it comes from the route's other guards (lift = `GuardAdmin` ∩ re-auth, password change = `GuardUser` ∩ `GuardMutate` ∩ re-auth). |

A route `r` has a guard set `G(r)`. Every guard must accept:

```
accepts(r,req)  ⟺  ∀ g ∈ G(r): ⟦g⟧(req) ≠ ⊥
A(r,req)        =  ∪ { holds(⟦g⟧(req)) | g ∈ G(r) }      -- permissions
B(r,req)        =  ∩ { bound(⟦g⟧(req)) | g ∈ G(r) }      -- resource scope
```

`A` is the union because any accepting guard may authorize the action; `B` is
the intersection because the target must lie in every guard's scope. For
`GET /object/imported/<x>`,
`B = bound(GuardPresenter) ∩ bound(GuardHashOriginal)`, which requires `x` to
be in the share's album _and_ equal the token's asset.

A guard denoted `⊤`-with-proof (such as `GuardReauth`) is a proof-carrying
gate, not an authority source: it contributes `⊤` to `A` and `Res` to `B`, so
it neither widens the permission set beyond what the route's other guards
establish nor narrows the resource scope; its only effect is on `accepts`,
which requires the proof to pass. No route carries it alone.

## 5. Route conformance

Each route declares what it does and on what resource:

- `needs(r) ⊆ Act × Res` — the permissions the handler exercises.
- `target(r, req) ∈ Res` — the resource the handler operates on, which for a
  share-guarded route must be **derived from the guard's claims**, not from
  untrusted input.

**Conformance (C1).** A route conforms iff for every request:

```
accepts(r,req)
  ⟹  needs(r) ⊆ A(r,req)
  ∧  (act(r), target(r,req)) ∈ A(r,req)
  ∧  target(r,req) ∈ B(r,req)
```

C1 is the central condition. Its three clauses are, respectively: the guards
are strong enough (AUTH-11, AUTH-12), the specific action on the target is
permitted (AUTH-5), and the target lies in every guard's scope (AUTH-4,
AUTH-6, AUTH-7, AUTH-8). When `accepts` is false the request must be denied
(AUTH-2, AUTH-3).

## 6. Token derivation

Tokens are minted only along the delegation chain; each derivation attenuates.

```
prefetch:   Share(a,F)          ⊢  Snap(c,a,F,t)        (scope(t)=a; c = presenter id, or "" for a share)
get-data:   Snap(c,a,F,t)       ⊢  Asset(x, o := D∈F, c, sh)   (x∈a)
renew(t):   cap(t)              ⊢  t'                   (payload(t')=payload(t); caller equality per AUTH-10)
```

**Attenuation (A1).** For every derivation `c ⊢ c'`: `holds(c') ⊆ holds(c)`
and `bound(c') ⊆ bound(c)`.

For the chain this yields
`holds(Asset(x,o)) ⊆ holds(Snap(a,F,t)) ⊆ holds(Share(a,F))`, so an asset
token can never read an original the share hides and never leaves its album.

## 6.5 Personal areas (ownership)

Personal areas are not a new capability in the lattice above: a session
identity still denotes `⊤` for its holder. Ownership is a path-level predicate
applied in addition to capability checks, derived from the filesystem on every
request.

**Principals.** For data access an admin is a regular user: no cross-user
album, photo, or share visibility. The relevant principals are `owner(u)` (the
user whose personal subtree a path lies under), `non-owner` (any authenticated
user with `u ≠ owner`), and `admin-as-user` (an admin acting on data,
identical to a non-admin user of the same id). Anonymous share holders and
snapshot bearers have no personal area and no ownership (`caller = ""`).

**User shares.** A user share (the retired "Personal Share" working title)
`⟨sharer, recipient, subject, read⟩` (subject = the sharer's personal root or
one of their dir-albums) widens the read predicate for one recipient only.
Like ownership it is not a new lattice capability: it is a DB row consulted by
`visible_to`/`row_visible` at read time, never copyable, revocable per
recipient (revision bump), and invisible to `write_gate`. V1 stores `read`
only; re-sharing (a recipient issuing a further user share) is denied by
default. The subject is stored as `Root` or an album asset id, never a path:
an album id survives the root-relative location rewrite and a home move
because resolution goes through the album record's stored root, and visibility
compares canonical absolute paths derived from records.

**Ownership derivation.** Configured roots: `image_home` (public) and
`users_home` (personal). Personal areas are on by default: fresh installs
resolve `users_home` to `<data_home>/users` on first launch and existing
configs without it are backfilled once at startup and persisted (an explicit
empty value or equal/nested roots still fail boot). `users_home` is unset only
in tests and offline CLI flows. `classify_path(canonical)` returns `Public`,
`Personal { owner }`, `UsersRoot`, or `Outside`. Canonicalization and the
symlink containment rule are the single design-wide rule (see
[design.md](design.md) Roots); `classify_path` re-canonicalizes defensively
before classifying. `owner` is the first path segment directly under
`users_home` after canonicalization; the path is otherwise uninterpreted. The
filesystem is the source of truth: no stored owner column exists, and moving
or renaming directories changes ownership accordingly, so a rebuild from disk
preserves it. When `users_home` is unset, every path classifies as `Public` or
`Outside` and the personal gates pass through. `users_home` must not equal or
nest `image_home` in either direction (rejected at boot). The root itself is
never an album, addressable, movable, shareable, or scannable.

**Per-operation scoping.**

- _Reads_ (`get-albums`, prefetch/get-data, fs completion, tags/counts):
  public paths are visible to every caller; a personal path is visible to its
  owner or to a recipient holding a live user share (AUTH-17); `UsersRoot` is
  never exposed. A non-owner without a user share does not receive a 403 — the
  album is absent from `get-albums` and yields no rows.
- _Timeline opt-in:_ personal rows (media and albums) appear in the
  prefetch/timeline only when `include_personal = true` **and** the caller
  owns them; other users' rows are already excluded by visibility. The flag
  defaults to `false` and is enforced server-side regardless of any
  client-supplied filter or `basicString`; the cache key includes the caller
  and the flag. The only UI for the flag is the "Include personal items in
  timeline" switch in Settings → Display (`FrontendConfig`, off by default and
  persisted per browser in localStorage); the timeline route sends whatever
  the switch holds while every other view sends an explicit value. When the
  flag is on and the query selects root albums (the MyAlbums view), only the
  caller's own personal roots are returned — global roots are dropped.
  User-shared foreign rows never enter the timeline at all: they appear only
  in album-scoped queries and in the MyAlbums root union (AUTH-17). Pinned by
  `prefetch_include_personal_toggle_is_server_enforced`,
  `prefetch_root_albums_respect_include_personal_flag`, and
  `prefetch_my_albums_personal_only_excludes_global_root` in
  `backend/src/tests/personal_reads.rs`, plus the toggle on/off steps in
  `frontend/tests/playwright/scenarios/personal-user-albums-isolation-flow.yaml`.
- _Writes_ (create/move/assign/delete/upload/flags): `write_gate(caller,
source, dest)` refuses `UsersRoot`, foreign personal paths, and
  cross-owner pairs, with no partial effect (refusal happens before the
  first rename). Admins receive no exception.
- _Shares:_ create/edit/delete requires `share_mintable_to(caller, album
  path)`; a personal album is shareable only by its owner, and a live read
  user share never permits minting (a recipient is refused exactly like an invisible
  caller, AUTH-19). Share listings are filtered to `created_by == caller`.
  Resolving a share on a personal album works for anonymous holders exactly as
  for public albums (the share is album-scoped).
- _Scan:_ admin Scan Now walks the global root plus all personal subtrees per
  the `root` selector (`"global"`, `"personal"`, `"auto"`); the `users_home`
  root itself never gains an album record and is pruned if one exists. An
  unknown selector is a 400; requesting `"personal"` while `users_home` is
  unset is a 400. Known limitation: moving files while a scan is running can
  race the background indexer, leaving error noise and grey placeholder rows;
  moving after the scan finishes is fine.

**404-vs-403 (no oracle).** Management of a foreign personal album's shares
and any operation naming an invisible personal album returns 404 ("Album not
found"), not 403, so existence is not leaked. Listing and read paths simply
omit the row.

**Home provisioning.** `ensure_personal_home(id)` creates `<users_home>/<id>`
and its dir-album record when `users_home` is set; it is a best-effort no-op
when unset. It runs on the two user-creation paths (`create_user` and
`provision_user_with_home`); admin role changes do not re-provision. Users
created before `users_home` was set (or via the offline CLI) are covered by
the next admin Scan Now, which also indexes empty directories.

## 7. Invariants

Each is a named formula over the model. `AUTH-n` are the identifiers the rules
and tests cite.

**AUTH-1 — Type soundness.** `decode_g(tok) ≠ ⊥ ⟹ typ(tok) = expected(g)`,
where `expected` maps `GuardAdmin` → `session` (identity token, admin role
required), `GuardPresenter`/`GuardUser` → identity token of any role,
`GuardSnapshot` → `snapshot`, `GuardHash`/`GuardHashOriginal` → `asset`.
Decoding a token as a type it does not declare fails.

**AUTH-2 — Rejection is propagated.** For every route, `¬accepts(r,req)`
implies the request is denied. (The `GuardResult` wrapper catches a guard
error, so the implementation must re-establish this by propagating with `?`.)

**AUTH-3 — Denial is an error, not a fall-through.** A guard that rejects
establishes no capability (`⟦g⟧` undefined) and returns an `Outcome::Error`
with the declared status. `Outcome::Forward` is used only to select the next
ranked route, never to deny — a denial must not be re-enterable as a different
route with a weaker `needs`.

**AUTH-4 — Witness binding.** In C1's third clause, `target(r,req)` is
computed from `⟦G(r)⟧(req)`'s claims; equivalently,
`target(r,req) ∈ bound(cap)` for the established `cap`. A target read from the
body or query is a violation.

**AUTH-5 — Flag soundness.** `(read_meta(x), x) ∈ needs(r)` via a share cap
requires `M ∈ F`; `(read_orig(x), x)` requires `D ∈ F`. Uploads require a user
session (`GuardUser`) — the share `U` flag is recorded but confers nothing.
Follows from §3; the implementation must realize it.

**AUTH-6 — Album scoping.** For any `(act, x)` with `act ∈ {read_*}`
established by a share cap, `album(x) = a`. Share caps establish no writes, so
there is no share-established `write_album` to scope.

**AUTH-7 — Snapshot binding.** `⟦GuardSnapshot⟧(req) = Snap(a,F,t) ⟹ t =`
`query_timestamp(req)`; a token for one snapshot cannot read another.

**AUTH-8 — Asset binding.** `⟦GuardHash⟧`/`⟦GuardHashOriginal⟧` accept only
when the URL path resource equals the token's `hash`/`assetId`; an asset token
authorizes exactly one asset.

**AUTH-9 — Live identity, immutable capabilities.** Identity resolution
re-reads the DB (`GuardPresenter` requires a live share). Minted capabilities
are immutable and remain valid until `exp`; revoking a share prevents new
identity and renewal but does not retract outstanding tokens. A renewal
re-validates the embedded share before re-issue. For users the role is re-read
per request: demotion, disable, or removal takes effect before expiry (disable
bumps the token version so outstanding sessions die at once; login of a
disabled user is rejected exactly like a wrong password). Promotion requires
re-login (the token-embedded flag gates first). Sharing is an independent
per-user flag: disabling sharing prevents new share creation and denies
resolution of that user's shares like a dead share (401, indistinguishable
from removed) while existing share rows remain.

**AUTH-10 — Renewal preserves authority.** `renew(t) = t'` requires
`payload(t') = payload(t)`, `bound(t') = bound(t)`, and a presenter capability
`c ⊒ cap(t)` whose identity equals the token's caller (a user presenter renews
only snapshots whose `caller` is their user id; a share presenter renews only
its own share's snapshot; admins are not exempt); the embedded share is live.
Renewal can neither widen scope nor outlive the share's validity for new
tokens.

**AUTH-11 — Admin isolation.** If `manage ∈ needs(r)`, then `G(r)` establishes
`⊤` and admits no share capability: the caller must be a user with the admin
role (`GuardAdmin`), not merely a share holder.

**AUTH-12 — Read-only blocks mutation.** If `r` has an effect (any `write_*`,
`upload`, `manage`), then `GuardMutate ∈ G(r)`, except
`POST /post/admin/config/disable-read-only`, which lifts the kill-switch and
is gated by `GuardAdmin` ∩ `GuardReauth` (the admin's password proof).

**AUTH-13 — Credential isolation.**
`(manage, config-secrets) ∉ holds(Share(a,F))` for every share; bearer tokens
are extracted from the `Authorization` header only. Share bearers never appear
in album listings or export; the only paths that return a bearer are the
create response and the creator-only, logged `GET /get/share/token`.

**AUTH-14 — Statelessness.** The authority of a request is a function of its
token and the DB alone; no component's decision depends on a server-side
session.

**AUTH-15 — Privileged re-authentication.** For any route with
`GuardReauth ∈ G(r)`, `accepts(r, req)` requires the password proof in
`X-Picasu-Password` verified against the caller's stored hash; a valid session
token alone is insufficient. Applies to
`POST /post/admin/config/disable-read-only` (lift) and
`PUT /put/users/password` (self-change and admin reset). Pinned by the re-auth
cases in `backend/src/router/put/users_password.rs` and
`backend/src/router/post/admin_config.rs`.

**AUTH-16 — Zero-admin invariant.** Deletion and demotion cannot leave zero
admins: `user_store::delete` and `set_admin_role` share the `Conflict` path,
and the check and the write are one atomic transaction (single redb writer),
so concurrent operations cannot strand zero admins. Pinned by the delete
matrix in `backend/src/router/delete.rs` and the demotion cases in
`backend/src/router/put/users_admin.rs`.

**AUTH-17 — Personal read isolation.** For any read on a path, album, or
asset, if `classify_path(path) = Personal { owner }` then the caller must
equal `owner`; a path classified `UsersRoot` is never returned, read, or
counted. A non-owner observes absence (omitted row / empty result), never a
403, so existence is not leaked. Pinned by the `get-albums` filtering in
`backend/src/router/get/get_list.rs` and `row_visible` in
`backend/src/router/get/get_prefetch.rs`, witnessed by
`get_albums_omits_other_users_personal_album`,
`b3_bob_snapshot_cannot_read_alice_personal_metadata`, and
`b3_alice_reads_own_personal_metadata_ok` in
`backend/src/tests/personal_reads.rs` and the B4/B5 renewal/serving cases in
`backend/src/tests/authz.rs`.

**User shares (read gate union).** The caller may equal `owner` **or** hold a
live user share `⟨sharer = owner, recipient = caller, subject, read⟩`;
`visible_to` unions the two, and the owner branch short-circuits before any
user share lookup, so a user share-store failure can never lock an owner out
of their own tree. A `Root` subject covers every path under `sharer`'s
personal root; an `Album(id)` subject covers the resolved directory of that
dir-album and its descendants, and only while the id still resolves to a
`sharer`-personal directory. Resolution goes through the album record's stored
`(root, rel)`, so a user share row needs no rewrite when the location
representation or the configured homes change. Overlapping user shares union
(root + sub-album), and a revoke closes only its own subject. `UsersRoot`
stays invisible even to a recipient. Storage or resolution errors fail closed
(the path is unreadable). Pinned by `visible_to`/`visible_to_with_user_shares`
in `backend/src/storage/files.rs`, witnessed by
`visible_to_root_user_share_covers_personal_tree_only`,
`visible_to_album_user_share_covers_dir_and_descendants_only`, and
`visible_to_overlap_is_union_and_revoke_is_subject_scoped` (all three in the
`storage/files.rs` test module),
`root_user_share_round_trip_duplicate_and_revoke`,
`batch_user_share_check_uses_the_supplied_user_shares_snapshot`, and
`revision_is_per_recipient_and_defaults_to_zero` in
`backend/src/tests/user_shares.rs`, plus
`get_albums_keeps_user_shared_foreign_with_marker_and_omits_unshared`,
`bare_root_personal_never_yields_the_sharer_tree`, and
`parent_album_filter_shows_only_the_user_shared_subtree_to_recipient` in
`backend/src/tests/personal_reads.rs`.

**No oracle preserved.** A foreign personal album without a user share is
absent from `get-albums` and yields 404 (never 403) on direct addressing;
user-share management answers the same 404 for a subject outside the caller's
tree (`create_on_someone_elses_tree_is_404`) and for a revoke attempted by a
non-sharer (`revoke_by_non_sharer_is_404_no_oracle`) in
`backend/src/tests/user_share_routes.rs`.

**Grantor entries and drill-in admission.** `get-albums` lists a grant-covered
foreign album with its real `albumId`, `dirPath`, `owner` and `grantedBy`, and
adds one virtual grantor root per sharer with at least one emitted granted row
(`albumId` prefixed `virtual:grantor:`, a pure function of the sharer id with
no storage, resolving in no dir helper) unless the sharer's real root is
already listed. `/my-albums` renders those rows as entries; it does not admit
granted sub-albums into the roots grid. Opening an entry runs prefetch in
sharer-scoped drill-in mode (`sharer=<sharer>`, `include_personal`, no
`root_album` selector). That mode admits a row only when it is an album, not
trashed, classified personal with `owner == sharer`, covered by a live user
share (`can_read_personal_path_with_user_shares`), and still matches the query
with `RootAlbum` conditions ignored (type, trash and search stay enforced). A
whole-root grant marks only its real root and suppresses the virtual row, so
its albums are reached by navigating that tile instead of being flattened into
the roots grid. Pinned by
`album_scoped_user_share_emits_exactly_one_virtual_grantor_root`,
`root_grant_lists_the_real_root_and_no_virtual_row`,
`roots_mode_no_longer_admits_granted_non_root_albums` and
`drill_in_mode_admits_only_the_sharers_granted_albums` in
`backend/src/tests/personal_reads.rs`.

**Timeline exclusion.** User-shared rows appear only in album-scoped queries
(`Expression::has_album_scope`), the MyAlbums root union
(`personal_only_roots`) and the sharer-scoped drill-in (`sharer`); the
unscoped timeline never merges them, even with `include_personal = true`, and
it never reaches either mode because `allow_user_shared` stays false. Pinned
by `prefetch_my_albums_includes_user_shared_root_but_timeline_excludes_it` and
`drill_in_and_timeline_stay_separate` in
`backend/src/tests/personal_reads.rs`, plus the timeline assertion in
`user_share_revoke_rejects_outstanding_snapshot_get_data_and_renewal`.

**Snapshot binding to user shares.** Every `ClaimsSnapshot` carries the
caller's `grantsRev` (per-recipient revision; `0` for share snapshots and for
tokens minted before the claim existed). `GuardSnapshot` and both renewal
endpoints reject a mismatched revision with a distinct 401 (`grant revoked`),
so a user share write or revoke kills the next prefetch, outstanding
snapshots, `get-data`/`get-rows`, and renewals at once instead of waiting out
the 300 s token life; the client refetches rather than logging out. The
revision is also part of the prefetch cache key, so no cached snapshot
survives a user share change. Pinned by
`user_share_revoke_rejects_outstanding_snapshot_get_data_and_renewal` and
`renew_hash_token_presenter_scope_follows_live_user_shares` in
`backend/src/tests/authz.rs`.

**Bare root stays the caller's.** `root:personal` resolves to the caller's own
tree regardless of any user share; a sharer's tree is addressable only as
`root:personal:<sharer>` or through a user-shared album id. Pinned by
`bare_root_personal_never_yields_the_sharer_tree` in
`backend/src/tests/personal_reads.rs`.

**No widening elsewhere.** The gate is keyed on the caller id only: an admin
acting as a user gets no user-share exception (neither `visible_to` nor
`write_gate` has an admin branch; share minting on a foreign personal album is
refused for admins too — `s4_admin_refused_on_others_personal_album` in
`backend/src/tests/share_ownership.rs`; no dedicated admin read-bypass test
exists — code-level property). `shareList` entries on a user-shared album stay
filtered by `share_visible_to(caller, is_admin, created_by)`: a non-admin
recipient sees only shares they created, never the sharer's (same caller-keyed
filter as `listings_scope_shares_to_their_creator` in
`backend/src/tests/share_ownership.rs`; no user-share-specific witness).
Neither Scan Now nor the watcher reads the user-share table, so a user share
cannot widen scan roots or watcher subscriptions — witnessed for Scan Now by
`scan_now_does_not_widen_user_shared_visibility` in
`backend/src/tests/user_share_lifecycle.rs`; the watcher has no dedicated
witness (code-level property).

**AUTH-18 — Personal write isolation.** For any mutation with source `s`
and/or destination `d`, `write_gate(caller, s, d)` must accept; otherwise the
request is refused before any filesystem or DB effect, and the affected target
is left unchanged. Refused cases: either path is `UsersRoot`; either personal
path's owner differs from `caller`; or both are personal with differing
owners. Admins receive no exception. Pinned by `write_gate` in
`backend/src/storage/files.rs` and the per-op tests, including
`cross_user_personal_writes_refused_and_target_unchanged` in
`backend/src/tests/user_writes.rs`.

**User shares are read-only and self-pruning.** A user share confers no write:
v1 stores `permission = read` only (a stored `write` cannot be decoded, so it
can never be created or revived), `write_gate` is unchanged, and a recipient
is refused exactly like any other non-owner —
`recipient_write_is_still_denied_by_write_gate` in the `storage/files.rs`
tests. User-share rows are pruned by the same mutations that end their
subject's scope, in a write that bumps each affected recipient once and
deletes rows only, never files:

- permanent delete prunes the deleted albums' subject user shares and, when a
  whole personal tree goes, that owner's root user shares (no silent revival
  on recreate) —
  `permanent_delete_of_user_shared_album_prunes_subject_user_shares_and_bumps`
  and `permanent_delete_of_personal_root_prunes_root_user_shares`;
- an out-of-scope move (public, another user's tree, or a directory that no
  longer resolves) prunes per sharer, while an intra-personal move keeps the
  user share —
  `out_of_scope_move_prunes_user_shares_but_intra_personal_move_keeps_them`;
  trash/restore keeps — `trash_then_restore_keeps_the_user_share`;
- user delete prunes rows on both sides (issued and held) and bumps each
  surviving recipient once —
  `user_delete_prunes_user_shares_on_both_sides_and_bumps_survivors`;
- disabling an account is a no-action for user shares (rows, listings and
  revisions byte-identical before and after) —
  `disabling_a_user_leaves_user_shares_and_revisions_untouched`;
- a crash between the subject change and the prune leaves a stale row that
  fails closed on resolve —
  `stale_user_share_row_for_a_deleted_album_fails_closed` and
  `stale_user_share_row_for_an_album_moved_out_of_scope_fails_closed`.

All lifecycle witnesses are in `backend/src/tests/user_share_lifecycle.rs`
(including the root-scope prune above); storage-level bumps are in
`prune_subject_bumps_every_affected_recipient_once` and
`prune_involving_user_removes_both_sides_and_bumps_survivors` in
`backend/src/tests/user_shares.rs`. Scan Now and the watcher change no
user-share rows (`scan_now_does_not_widen_user_shared_visibility`).

**AUTH-19 — Share creator-ownership.** A share may be created, edited, or
deleted on an album only when `share_mintable_to(caller, album path)` holds;
for a personal album this means `caller` is its owner — a live read user share
passes `visible_to` but never `share_mintable_to`, so a recipient is refused
exactly like an invisible caller. Share listings expose entries by non-secret
`keyFingerprint` only: creators see their own entries, admins see every entry,
and no listing or export carries a bearer. Edit stays creator-only; delete is
creator-or-admin (admin revoke). The bearer is revealable only by the creator
through `GET /get/share/token`, which answers 404 to everyone else, including
admins. Management addresses the entry by its fingerprint; an invisible album
returns 404, not 403. Pinned by `create_share`, `edit_share`, `delete_share`,
`get_share_token`, `share_mintable_to`, and `share_visible_to`, witnessed by
the creator-scoping and refusal cases in
`backend/src/tests/share_ownership.rs`
(`listings_scope_shares_to_their_creator`, the `s2_`/`s3_`/`s4_` cases, the
four `recipient_*_on_foreign_personal_*` mint refusals, and the foreign-share
move refusals `move_album_with_foreign_share_refused_and_tree_unchanged` and
`admin_moving_album_with_another_users_share_refused`).

**AUTH-20 — Timeline personal opt-in.** Personal rows (media and albums)
appear in prefetch/timeline results only when `include_personal = true` and
the caller owns them. The flag defaults to `false` and is enforced server-side
independent of any client filter; the cache key includes the caller and the
flag. Pinned by `row_visible` in `backend/src/router/get/get_prefetch.rs`,
witnessed by `prefetch_include_personal_toggle_is_server_enforced` and
`prefetch_my_albums_personal_only_excludes_global_root` in
`backend/src/tests/personal_reads.rs` and the toggle on/off steps in
`frontend/tests/playwright/scenarios/personal-user-albums-isolation-flow.yaml`.

## 8. From the model to executable checks

The model is not executable as written; each invariant is discharged by one of
three means. The static rules are decision procedures for a syntactic
fragment; the tests are witnesses.

| Invariant | Means       | Derived artifact                                                                                                                                                                                                                                                                                                                                                              |
| --------- | ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AUTH-1    | static      | decode-agreement: each guard's decode target equals `expected(g)`                                                                                                                                                                                                                                                                                                             |
| AUTH-2    | static      | rejection-propagation: every `GuardResult` binding consumed (`?`)                                                                                                                                                                                                                                                                                                             |
| AUTH-3    | static      | no `Outcome::Forward` in a guard impl (route-variant exceptions recorded)                                                                                                                                                                                                                                                                                                     |
| AUTH-4    | static+test | witness-consumption rule; principal × scope tests asserting absence of effect                                                                                                                                                                                                                                                                                                 |
| AUTH-5    | test        | flag-preservation tests                                                                                                                                                                                                                                                                                                                                                       |
| AUTH-6    | static+test | C1 scope clause; principal × scope tests                                                                                                                                                                                                                                                                                                                                      |
| AUTH-7/8  | test        | snapshot- and asset-mismatch tests                                                                                                                                                                                                                                                                                                                                            |
| AUTH-9    | test        | disabled/expired-share tests, disabled-user login/session denial, share-disable create/resolve/renew tests, including renewal                                                                                                                                                                                                                                                 |
| AUTH-10   | static+test | renewal binding rule; transition tests                                                                                                                                                                                                                                                                                                                                        |
| AUTH-11   | static      | route–policy parity: `manage` routes carry `GuardAdmin` and no share guard                                                                                                                                                                                                                                                                                                    |
| AUTH-12   | static      | guard-completeness: every mutating route carries `GuardMutate`, except the read-only lift (`disable-read-only`), which carries `GuardAdmin` ∩ `GuardReauth`                                                                                                                                                                                                                   |
| AUTH-13   | static      | secret-handling rules                                                                                                                                                                                                                                                                                                                                                         |
| AUTH-14   | review      | recorded constraint; no executable check                                                                                                                                                                                                                                                                                                                                      |
| AUTH-15   | static+test | privileged-route guard sets include `GuardReauth`; re-auth pins in `users_password.rs` and `admin_config.rs`                                                                                                                                                                                                                                                                  |
| AUTH-16   | test        | zero-admin refusal on delete and demote (Conflict), including concurrency                                                                                                                                                                                                                                                                                                     |
| AUTH-17   | test        | personal read isolation: `get-albums`/prefetch omit foreign personal rows and `UsersRoot`; `visible_to` gate unioned with live user shares; no-oracle 404; timeline exclusion; `grantsRev` snapshot/renewal reject (`personal_reads.rs`, B4/B5 and user-share-revoke cases in `authz.rs`, `user_shares.rs`, `user_share_routes.rs`, `visible_to` tests in `storage/files.rs`) |
| AUTH-18   | test        | personal write isolation: `write_gate` refuses `UsersRoot`/foreign/cross-owner (recipients included); target unchanged on refusal; user-share prune on delete/out-of-scope move, both-sides user-delete prune, disable no-op, stale rows fail closed (`user_writes.rs`, `user_share_lifecycle.rs`, `user_shares.rs`)                                                          |
| AUTH-19   | test        | share creator-ownership: `share_mintable_to` on create/edit/delete/reveal (user shares confer no minting); `share_visible_to` on listing; 404 on invisible (`share_ownership.rs`)                                                                                                                                                                                             |
| AUTH-20   | test        | timeline personal opt-in: `row_visible` gated on `include_personal`; cache key includes caller + flag (`personal_reads.rs` + isolation-flow e2e toggle steps)                                                                                                                                                                                                                 |

A new route, guard, or token type is classified against every invariant before
it can merge. A property is not "done" until its derived artifact exists and
runs.

## Appendix A — Personal-area route/invariant disposition

`docs/authz-coverage.md` is not present in this tree; the full route ×
invariant matrix is owned by `.plan/authz-check.md` (§4) and
`.plan/authz-props.md` (S0e), which are read-only here. This appendix records
only the personal-area additions so those plans can absorb them without
contradiction, and does not duplicate their matrices.

New query flags on `POST /get/prefetch`
(`backend/src/router/get/get_prefetch.rs`): `include_personal` (default
`false`) and `sharer` (selects the My Albums drill-in; ignored for share-role
callers). The cache key includes caller + flags (AUTH-20).

Root selector: `root` on `POST /post/index/album` (`"global"`, `"personal"`,
`"auto"`; unknown value → 400) (AUTH-11, AUTH-18).

`AlbumInfo` markers: `root` (`"global"`/`"personal"`/`null`), `owner` (user id
or `null`), and `grantedBy` (sharer id or `null`) on `GET /get/get-albums`
(`backend/src/router/get/get_list.rs`) (AUTH-17).

Guard on shares: relaxed from `GuardAdmin` to `GuardUser` + ownership via
`share_mintable_to` — owner-only on personal paths; a live read user share
never permits minting (AUTH-11, AUTH-19).

User shares (identity-bound, v1 read-only; storage
`backend/src/storage/user_shares.rs`):

- Routes: `POST /post/user-shares`, `GET /get/user-shares/outgoing`,
  `GET /get/user-shares/incoming`, `GET /get/admin/user-shares`,
  `DELETE /delete/user-shares`, `DELETE /delete/admin/user-shares` (AUTH-11,
  AUTH-12, AUTH-17).
- Read gate: `visible_to`/`row_visible` union owner and live user share;
  `UsersRoot` never visible (AUTH-17).
- Token claim: `grantsRev` on `ClaimsSnapshot`, checked by `GuardSnapshot` and
  both renewal endpoints; also part of the prefetch cache key (AUTH-17).
- Lifecycle: user-share rows pruned by permanent delete, out-of-scope move and
  user delete; trash/restore, disable and Scan Now leave them alone; stale
  rows fail closed (AUTH-17, AUTH-18).

Hardening dispositions (assessed, not implemented in S6):

- CLI user provisioning: accepted gap. `picasu-cmd user add` writes the user
  store directly and does not call `ensure_personal_home`; users created this
  way are covered by the next admin Scan Now (which indexes empty
  directories), and `users_home` is typically unset in CLI-only/offline flows.
  No change.
- `users_dir_for` disabled/invalid distinction: verified present (distinct
  `UsersDirError::Disabled` vs `InvalidUser`); not reworked.

## 9. Encoding

The domains, `Cap`, `holds`, the guard denotations, and the invariant ids are
the machine-readable surface. The intended encoding is one data file under
`backend/` (a `tags.json`-style manifest) that the static gate and the tests
both read, so the model has a single authority and the code is checked against
it in both directions. Encoding it is not yet implemented.
