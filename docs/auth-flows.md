# Authentication Flows

How authentication is used, from the user's perspective: the desired sequences
(frontend + API interaction), the precise API semantics derived from them, and
the server-side enforcement rules. `docs/auth.md` describes the mechanism;
`docs/authz-model.md` states the invariants; this document states the intended
behavior at the user/API boundary.

## User journeys

### J1 — First startup (empty store, `--bootstrap-admin` on)

No user exists yet. The browser holds no token, so the user panel is hidden
until sign-in.

1. User opens the app. The SPA's boot guard pings `GET /get/server-info`,
   which answers `{enrolled: false, enrollmentOpen: true, captcha: null}`:
   - `enrollmentOpen: true` (empty store + `--bootstrap-admin`) → the app
     shows the admin registration screen (username, password, confirm).
   - `enrollmentOpen: false` (flag off, or an enrolled store) → the app falls
     through to `/login` and every guarded route answers 401
     `no administrator enrolled` (J2, closed install).
2. Registering submits the new administrator (any id — never a forced
   invisible name) and auto-logins:
   - API: `POST /post/users/bootstrap {userId, password}` → 200. This is the
     only online path that can create an admin: the request body has no
     `admin` field, and the user is always forced `admin: true`.
   - The page then issues `POST /post/users/authenticate` with the entered
     credentials and receives the 14-day session cookie. A failed enroll (409
     — another administrator won the first-create race) falls back to `/login`
     with a notice.
3. All further access uses the enrolled identity: the session was minted by
   the login round-trip in step 2, and guarded routes re-check the user's live
   record on every request.

### J2 — Closed install (store empty and `--bootstrap-admin` off)

1. Every guarded route answers 401 with the same refusal message, and
   `POST /post/users/authenticate` accepts nothing (the login page shows the
   ordinary form; any attempt is refused). There is no enrollment surface
   online — an unauthenticated caller cannot reach the user panel, list users,
   or log in. The browser falls through to `/login`.
2. Recovery is operator-only: restart with `--bootstrap-admin` on the empty
   store (J1, step 2), or provision via the `picasu-cmd` CLI.
   `POST /post/users/register` can still create non-admin accounts while
   registration is open or a valid invite exists, but no online path ever
   grants admin — an admin-less store gains an administrator only through the
   CLI.

### J3 — Admin adds a user

1. Admin lists users: `GET /get/users` → full entries
   `[{userId, admin, disabled, sharesEnabled}]` (hashes never included; any
   other session sees `{userId}` only).
2. Admin registers the user: `POST /post/users/register {userId,
password}` → 200; the account is always `admin: false` (the body has
   no `admin` field; elevation is `PUT /put/users/admin`); duplicate id → 409.
   With the `allowRegistration` knob off, the admin session is the
   gate that skips the invite; a non-admin or anonymous caller needs a
   valid invite (403 registration disabled / 404 unknown, revoked or
   expired invite token). The same flow is available from the admin panel's
   create-user form (`frontend/src/components/Page/Config/UserManagement.vue`),
   which calls `POST /post/users/register` and refreshes the list.
3. The new user logs in (J4).

### J4 — Login and logout

- Login: `POST /post/users/authenticate {userId, password}` → 200 + session
  profile `{ userId, admin }` in the body; the 14-day JWT travels in an
  HttpOnly `Set-Cookie` the page never sees (R5). Unknown user and wrong
  password both answer 401 with no distinguishing detail, and the unknown-user
  path still costs one KDF round (no timing oracle).
- Logout is `POST /post/logout` → 204: it revokes the presented `jti` (the
  token stops working until its expiry) and clears the cookie server-side
  (idempotent); the client also drops its session profile and capability
  tokens. Only the presented device is logged out — other sessions survive.

### J5 — Password change

- Route: `PUT /put/users/password`, guarded by `GuardUser` +
  `GuardReadOnlyMode` + `GuardReauth`. The caller's own password travels in
  the `X-Picasu-Password` header and is verified (constant-time) against the
  stored argon2id hash. `oldPassword` stays in the DTO for parse compatibility
  but no longer authenticates.
- Self-service: the caller targets their own id and presents their own
  password in the header (missing or wrong → 403, with the attempts-left body;
  budget overstep → 401 with session revocation).
- Admin reset: an admin targets any user and presents the admin's own password
  in the header; no old password for the target is needed.
- Passwords are trimmed on write and on verify (one canonical form).
- Outstanding sessions die with the change: the new hash and the user's token
  version are written in one transaction, so every token the target holds is
  stale and all devices re-login with the new password.
- Empty new password → 400. There is no "clear to open": the bootstrap window
  is store-empty only.
- Throttling: keyed on `(client-ip, session-jti)`; the kill switch
  `PICASU_RATE_LIMITS=false` bypasses it.

### J6 — Role transfer

1. Admin A promotes B (Settings toggle with confirm, or
   `PUT /put/users/admin {userId: B, admin: true}`).
2. B logs in again — promotion requires re-login (the token-embedded flag
   gates before the DB re-read).
3. A demotes self (allowed while other admins exist, with an explicit
   self-demotion confirm in the UI).
4. Refusals: demoting the sole admin (self or other) → 409; the check and the
   write are one atomic transaction, so concurrent demotions cannot strand
   zero admins. Every change writes one audit log line (actor, target, new
   flag).

### J7 — Guest access (no login)

- Anonymous share link: `POST /get/prefetch` + `GET /get/get-data` + media
  serving with `x-album-id`/`x-share-id` headers (or `albumId`/`shareId`
  query), no cookie. Password-protected shares add the `x-share-password`
  header.
- A logged-in non-admin with share headers gets the share's scoped access;
  without them, share-guarded routes are 401. An admin-role user passes
  share-guarded routes without share headers.
- Demotion never affects share capabilities already minted (valid to `exp`);
  it only blocks new identity and renewal.

## API semantics

| Endpoint                         | Auth                                                                                                                                                                    | Success                                                                                                                                                                                                                                                                           | Refusals                                                                                                                                                                                                                                                                                                                                                                                             |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `POST /post/users/authenticate`  | none                                                                                                                                                                    | 200 + session profile `{userId, admin}`; 14-day JWT in an HttpOnly `Set-Cookie`. On an empty store every login takes the unknown-user path → 401 (enrollment is `POST /post/users/bootstrap` only). Else verify vs. the password store → 401 unknown/wrong (generic, +dummy KDF). | 400 bad id/body; 401; 429 throttled (+`Retry-After`)                                                                                                                                                                                                                                                                                                                                                 |
| `POST /post/users/bootstrap`     | none while the window is open (`--bootstrap-admin` ∧ empty store); a shut window answers 401 (an authenticated caller falls through to the same missing-enrollment 401) | 200 + `{userId, admin: true}` (forced)                                                                                                                                                                                                                                            | 400 bad id/weak pw; 401 window shut; 405 read-only; 409 duplicate; 500 storage                                                                                                                                                                                                                                                                                                                       |
| `POST /post/users/register`      | admin session, or none with `allowRegistration` on, or a valid unexpired unused invite; always non-admin, never the first user (empty store → 401)                      | 200 + `{userId, admin: false}`                                                                                                                                                                                                                                                    | 400 bad id/weak pw; 401 empty store; 403 registration disabled, invite expired, or invite username mismatch; 404 unknown/revoked invite; 405 read-only; 409 duplicate id or used invite; 500 storage                                                                                                                                                                                                 |
| `GET /get/users`                 | any session (role-filtered: admin gets full entries, other sessions `{userId}` only)                                                                                    | 200 list, no hashes                                                                                                                                                                                                                                                               | 401                                                                                                                                                                                                                                                                                                                                                                                                  |
| `PUT /put/users/password`        | any authenticated user + `X-Picasu-Password` (caller's own password)                                                                                                    | 200. Self-change and admin reset both require the caller's password proof in the header; the target's `oldPassword` field is retained for parse compatibility but no longer authenticates. Invalidates the target's outstanding tokens (the user's token version is bumped).      | 400 weak new; 401 no session or budget overstep (session revoked); 403 cross-user non-admin or missing/wrong re-auth password (with attempts left); 404 unknown target (empty store included); 405 read-only; 422 unknown field; 500 storage                                                                                                                                                         |
| `PUT /put/users/admin`           | admin + `X-Picasu-Password` (caller's own password)                                                                                                                     | 200 (no-op same-flag included)                                                                                                                                                                                                                                                    | 400 bad id; 401; 403 missing or wrong re-auth password; 404 unknown; 405 read-only; 409 zero-admin outcome                                                                                                                                                                                                                                                                                           |
| `PUT /put/users/disabled`        | admin                                                                                                                                                                   | 200. Toggles account disabled state; disabling the last enabled admin returns 409. Disabling bumps the user's token version so outstanding sessions die immediately. Re-enabling clears the flag without touching token version.                                                  | 400 bad id; 401; 404 unknown; 405 read-only; 409 would leave no enabled admins; 500 storage failure                                                                                                                                                                                                                                                                                                  |
| `PUT /put/users/sharing`         | admin                                                                                                                                                                   | 200. Toggles per-user sharing independently of account state. Existing share rows are kept; re-enabling restores access instantly. No last-admin rule.                                                                                                                            | 400 bad id; 401; 404 unknown; 405 read-only; 500 storage failure                                                                                                                                                                                                                                                                                                                                     |
| `DELETE /delete/users/{user_id}` | admin                                                                                                                                                                   | 200. Requires `X-Picasu-Password` re-auth (403 if missing/wrong). Owned shares cascade-deleted first, identity removed last. If no photos remain, empty personal album record pruned. Self-delete succeeds while another admin exists.                                            | 400 invalid `user_id`; 401 missing/invalid/non-admin/share credentials or bad session; 403 missing or wrong re-auth password; 404 unknown `user_id`; 405 read-only; 409 deletion would leave zero admins or user still has personal photos (message names remedy: lock account, remove/revoke shares; to delete manually remove files under `USERS_HOME/<username>` then retry); 500 storage failure |
| share-guarded reads              | share headers/query or admin cookie                                                                                                                                     | scoped data                                                                                                                                                                                                                                                                       | 401; 403/404 on scope violations (F2/F3 fixes)                                                                                                                                                                                                                                                                                                                                                       |
| `POST /post/upload`              | share with `showUpload` + matching album, or admin                                                                                                                      | accepted                                                                                                                                                                                                                                                                          | 401                                                                                                                                                                                                                                                                                                                                                                                                  |

## Enforcement rules (server-side, test-pinned)

- **R1 — zero-admin refusal** is one atomic transaction (check + write, single
  redb writer). Pinned: sole-admin self-demote 409, sole-other demote 409,
  transfer-then-demote 200.
- **R2 — enrollment windows are one-shot and non-first.** Only
  `POST /post/users/bootstrap` can create an admin: open while
  `--bootstrap-admin` ∧ empty store, closed afterwards (a second attempt
  401s). `POST /post/users/register` refuses an empty store whatever the gate
  that would otherwise pass (admin session, open knob, valid invite). Pinned:
  bootstrap on a seeded store 401 with the count unchanged, register on an
  empty store 401 with knob on and with a valid invite, second concurrent
  bootstrap → exactly one user (first-create race).
- **R3 — deny is live, grant needs re-login.** Demotion/removal is honored
  before token expiry (per-request re-read); promotion mints only via fresh
  login. Pinned both directions.
- **R4 — trim canonicalization** on write and verify. Pinned.
- **R5 — no oracles.** Unknown user ≡ wrong password (401 + one KDF round);
  permission checked before existence (403 before 404). Pinned.
- **R6 — hashes never leave the server.** Separate file, atomic writes,
  `0600`, excluded from export and list responses. Pinned (list body has no
  hash/salt fields).
- **R7 — every role change is audited** (actor, target, flag).
- **R8 — read-only blocks all mutations** (405), including user management;
  the only exception is the read-only lift itself
  (`POST /post/admin/config/disable-read-only`), gated by `GuardAuth` +
  `GuardReauth` (the admin's password in `X-Picasu-Password`).
- **R9 — tokens are typed and bound** (`typ`, witness consumption, scope; see
  `authz-model.md` AUTH-1/4/6–8).
- **R10 — privileged operations re-authenticate.** Lifting read-only mode,
  changing a password, and changing a role require the caller's password proof
  in `X-Picasu-Password`; a live token alone is insufficient. Pinned:
  `backend/src/router/put/users_password.rs` tests
  (`admin_self_change_without_old_is_403`,
  `self_service_with_wrong_old_password_is_403`,
  `self_change_budget_overstep_revokes_session`),
  `backend/src/router/post/admin_config.rs` tests
  (`disable_read_only_missing_password_403`,
  `disable_read_only_wrong_password_403`), and
  `backend/src/router/put/users_admin.rs` tests
  (`missing_reauth_password_is_403`, `wrong_reauth_password_is_403`).
- **R11 — deletion gates and cascade.** `DELETE /delete/users/{user_id}`
  refuses to leave zero admins (409), atomically with the write;
  `user_store::delete` and `set_admin_role` share the `Conflict` path.
  Requires re-auth via `X-Picasu-Password` (403 missing/wrong), refuses while
  personal photos remain (409 with remedy naming `USERS_HOME/<username>` and
  lock/remove/revoke shares), cascades owned shares first then deletes
  identity, and prunes an empty personal album record on success. Pinned by
  tests in `backend/src/router/delete.rs`.

- **R12 — bearer tokens are header-only.** `extract_bearer_token` rejects
  `?token=`; credentials travel only in the `Authorization` header. Pinned:
  `backend/src/tests/authz.rs`
  (`a_valid_bearer_token_in_the_query_is_refused`).
- **R13 — media responses are not shared-cacheable.** `/object` serves
  `Cache-Control: private`. Pinned: `backend/src/tests/authz.rs`
  (`media_responses_are_not_shared_cacheable`).

## Coverage map (use-case → tests)

| Use-case                                                        | Tests                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| --------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| J1 bootstrap window + forced admin + one-shot                   | `tests/enroll_gate.rs` (closed-by-default, open-window, concurrency, freshness/bootstrap-gate rows), `auth_users::bootstrap_window_refuses_login_and_first_user_forced_admin`                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| J2 closed install + refused `authenticate`                      | `enroll_gate.rs` (closed rows, no-legacy row), `router/post/users/authenticate.rs` (`open_window_login_refuses_401`, `open_window_login_is_throttled`, `bare_string_body_is_*`)                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| J3 register gates / list / duplicates                           | `tests/register.rs` (open knob, invite, admin-session, empty-store refusal, duplicate/used/expired/revoked/weak rows), `router/get/users.rs` tests                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| J4 login right/wrong/unknown                                    | `router/post/users/authenticate.rs` (login, 401 twins, throttle, kill-switch tests), `auth_users::two_users_admin_route_distinguishes_roles`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| J5 self/admin password change, never enrolls                    | `router/put/users_password.rs` tests, `enroll_gate.rs::password_put_on_empty_store_is_403_and_creates_nothing`, `enroll_gate.rs::bootstrap_boot_gate_refuses_existing_passwd_file`                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| J5 re-auth + throttle (header proof, attempts-left, revocation) | `router/put/users_password.rs` tests (`admin_self_change_without_old_is_403`, `self_service_with_wrong_old_password_is_403`, `self_change_budget_overstep_revokes_session`, `session_alive_until_overstepping_attempt`, `fresh_session_same_ip_refused_during_ip_ban`, `kill_switch_disables_password_throttle`, `wrong_old_password_reports_attempts_remaining`), `router/post/admin_config.rs` tests (`disable_read_only_missing_password_403`, `disable_read_only_wrong_password_403`)                                                                                                                                              |
| User deletion (gates, re-auth, cascade, photos refusal)         | `router/delete.rs` tests (`delete_ok_is_200`, `delete_unknown_is_404`, `delete_sole_admin_self_is_409`, `delete_sole_admin_while_others_are_users_is_409`, `delete_non_admin_caller_is_401`, `delete_unauthenticated_is_401`, `delete_read_only_is_405`, `delete_bad_id_is_400`, `delete_removes_store_entry_and_login_fails`, `delete_self_with_other_admin_present_succeeds`, `delete_with_personal_photos_is_409_and_unchanged`, `delete_without_photos_cascades_shares_and_prunes_album`, `delete_missing_confirmation_password_is_403`, `delete_wrong_confirmation_password_is_403`, `delete_after_manual_file_removal_succeeds`) |
| Header-only bearer + private media cache                        | `tests/authz.rs` (`a_valid_bearer_token_in_the_query_is_refused`, `media_responses_are_not_shared_cacheable`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| FEAT6 admin panel (create user, invite, toggle)                 | `frontend/src/script/utils/feat6AdminPanel.test.ts`, `frontend/src/api/users.test.ts` (`createUser`), `frontend/src/script/utils/inviteStatus.test.ts`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| J6 transfer/promotion/demotion/liveness                         | `router/put/users_admin.rs` tests, `auth_users::password_change_and_demotion_take_effect`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| J6/J4 logout + session revocation                               | `tests/r6_session_revocation.rs`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| J7 anonymous + role interplay + scope                           | `auth_users::guest_share_prefetch_get_data_and_serving`, `tests/authz.rs`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Liveness (demoted/removed/unknown/non-admin tokens)             | `router/auth.rs` decode/guard tests, `tests/authz.rs`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| KDF/file store unit properties                                  | `auth/password.rs`, `auth/users.rs` tests                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |

## Gaps (no API tests)

- **G2 — read-only 405 untested** for `users/bootstrap`, `users/register`, and
  `users/password`; login-while-read-only is also unpinned. Only `users/admin`
  pins 405 (`read_only_mode_is_405`).
- **G3 — password-protected share flow** end-to-end (share with password →
  correct/wrong/missing `x-share-password`).
- **G4 — identity-token expiry** → 401 (craft an expired token; timestamp
  tokens have the mint-expired helper, identity tokens do not).
- **G8 — share-credential callers on register/list/password routes** (only
  set-admin pins the share-headers 401).
- **G9 — demoted user's share access still works** (by design — share caps are
  independent; worth pinning so a future change cannot silently couple them).
