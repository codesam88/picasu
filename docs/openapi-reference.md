# picasu

API version: `0.1.0` · OpenAPI: `3.1.0`

Self-hosted photo gallery API. This document is generated from the
`#[utoipa::path]` annotations in `backend/src/router`; see
`docs/openapi-generator.md`.

License: MIT

## Authentication

- **album_id** — API key in header `x-album-id`
- **bearer_token** — HTTP bearer token (JWT)
- **cookie_jwt** — API key in cookie `jwt`
- **share_id** — API key in header `x-share-id`

## Endpoints

| Method | Path                                                                              | Summary                                                                     |
| ------ | --------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| GET    | [`/`](#get-)                                                                      | Serve the SPA shell; the client router opens the timeline.                  |
| GET    | [`/albums`](#get-albums)                                                          | Serve the SPA shell for the albums page.                                    |
| GET    | [`/albums/view/{path}`](#get-albumsviewpath)                                      | Serve the SPA shell for an albums view path resolved by the client.         |
| GET    | [`/config`](#get-config)                                                          | Serve the SPA shell for the configuration page.                             |
| DELETE | [`/delete/admin/user-shares`](#delete-deleteadminuser-shares)                     | Delete any user share (admin cleanup).                                      |
| DELETE | [`/delete/delete-data`](#delete-deletedelete-data)                                | Delete the listed assets: files, sidecars and metadata rows are removed.    |
| DELETE | [`/delete/invites/{invite_id}`](#delete-deleteinvitesinvite_id)                   | Revoke an invite token.                                                     |
| DELETE | [`/delete/user-shares`](#delete-deleteuser-shares)                                | Revoke one of the caller's own user shares.                                 |
| DELETE | [`/delete/users/{user_id}`](#delete-deleteusersuser_id)                           | Delete a user account (admin remediation).                                  |
| GET    | [`/favicon.ico`](#get-faviconico)                                                 | Serve the favicon.                                                          |
| GET    | [`/get/admin/config`](#get-getadminconfig)                                        | Full annotated view of every configuration field.                           |
| GET    | [`/get/admin/config/export`](#get-getadminconfigexport)                           | Export the runtime-tier configuration as a versioned envelope.              |
| GET    | [`/get/admin/user-shares`](#get-getadminuser-shares)                              | List every user share (admin cleanup view, e.g. for disabled sharers).      |
| GET    | [`/get/config`](#get-getconfig)                                                   | Serve the client-visible server configuration.                              |
| GET    | [`/get/config/export`](#get-getconfigexport)                                      | Export the full server configuration as JSON.                               |
| GET    | [`/get/get-albums`](#get-getget-albums)                                           | List every album the metadata tree knows.                                   |
| GET    | [`/get/get-data`](#get-getget-data)                                               | Serve one page of timeline/list rows for a snapshot timestamp.              |
| GET    | [`/get/get-export`](#get-getget-export)                                           | Export the whole tree as JSON.                                              |
| GET    | [`/get/get-rows`](#get-getget-rows)                                               | Serve the display layout of one batched row of a snapshot.                  |
| GET    | [`/get/get-scroll-bar`](#get-getget-scroll-bar)                                   | Serve the scroll bar positions of a snapshot.                               |
| GET    | [`/get/get-tags`](#get-getget-tags)                                               | List every tag in the tree with the number of assets carrying it.           |
| GET    | [`/get/index/status`](#get-getindexstatus)                                        | Report the state of the most recently started album-indexing job.           |
| GET    | [`/get/invites`](#get-getinvites)                                                 | List invite tokens' metadata.                                               |
| GET    | [`/get/invites/limits`](#get-getinviteslimits)                                    | Report the invite creation limits the admin console enforces.               |
| GET    | [`/get/metadata/{asset_id}`](#get-getmetadataasset_id)                            | Serve the full metadata of a single asset.                                  |
| GET    | [`/get/path-completion`](#get-getpath-completion)                                 | Complete a filesystem directory path for the path-completion field.         |
| POST   | [`/get/prefetch`](#post-getprefetch)                                              | Evaluate a list query, snapshot its result, and return the snapshot id.     |
| GET    | [`/get/self/profile`](#get-getselfprofile)                                        | Read the caller's own identity from the user store.                         |
| GET    | [`/get/server-info`](#get-getserver-info)                                         | Report anonymous enrollment state for boot routing.                         |
| GET    | [`/get/share/token`](#get-getsharetoken)                                          | Reveal the bearer token for one of an album's shares.                       |
| GET    | [`/get/user-shares/incoming`](#get-getuser-sharesincoming)                        | List the user shares the caller holds (incoming).                           |
| GET    | [`/get/user-shares/outgoing`](#get-getuser-sharesoutgoing)                        | List the user shares the caller issued (outgoing).                          |
| GET    | [`/get/users`](#get-getusers)                                                     | List all users ordered by id, role-filtered by the caller.                  |
| GET    | [`/login`](#get-login)                                                            | Serve the SPA shell where the sign-in page is rendered.                     |
| GET    | [`/my-albums`](#get-my-albums)                                                    | Serve the SPA shell for the my-albums page.                                 |
| GET    | [`/my-albums/view/{path}`](#get-my-albumsviewpath)                                | Serve the SPA shell for a my-albums view path resolved by the client.       |
| GET    | [`/object/compressed/{file_path}`](#get-objectcompressedfile_path)                | Serve the compressed thumbnail or preview of a hashed asset.                |
| GET    | [`/object/imported/{file_path}`](#get-objectimportedfile_path)                    | Serve the original file from its current location under `imagePath`.        |
| GET    | [`/object/preview/{file_path}`](#get-objectpreviewfile_path)                      | Serve the viewer preview of a hashed asset.                                 |
| GET    | [`/object/thumb/{file_path}`](#get-objectthumbfile_path)                          | Serve the grid thumbnail of a hashed asset.                                 |
| POST   | [`/post/admin/config/disable-read-only`](#post-postadminconfigdisable-read-only)  | Lift the read-only kill-switch.                                             |
| POST   | [`/post/config/auth-key/reset`](#post-postconfigauth-keyreset)                    | Rotate the JWT signing key.                                                 |
| POST   | [`/post/create_dir_album`](#post-postcreate_dir_album)                            | Create a subdirectory under a dir-album and register it as an album.        |
| POST   | [`/post/create_share`](#post-postcreate_share)                                    | Create a share for an album and return its generated id.                    |
| POST   | [`/post/index/album`](#post-postindexalbum)                                       | Index every media file under a directory tree in the background.            |
| POST   | [`/post/index/cancel`](#post-postindexcancel)                                     | Request cancellation of the running album index job.                        |
| POST   | [`/post/invites`](#post-postinvites)                                              | Create a single-use invite token.                                           |
| POST   | [`/post/logout`](#post-postlogout)                                                | Clear the session cookie.                                                   |
| POST   | [`/post/renew-hash-token`](#post-postrenew-hash-token)                            | Exchange an expired image-serving token for a freshly issued one.           |
| POST   | [`/post/renew-timestamp-token`](#post-postrenew-timestamp-token)                  | Exchange an expired prefetch timestamp token for a freshly issued one.      |
| POST   | [`/post/upload`](#post-postupload)                                                | Upload a single media file into an album or the upload folder and store it. |
| POST   | [`/post/user-shares`](#post-postuser-shares)                                      | Share the caller-owned personal subject with `recipient` (read-only, v1).   |
| POST   | [`/post/users/authenticate`](#post-postusersauthenticate)                         | Sign in and issue the session cookie (`HttpOnly`).                          |
| POST   | [`/post/users/bootstrap`](#post-postusersbootstrap)                               | Enroll the first administrator.                                             |
| POST   | [`/post/users/register`](#post-postusersregister)                                 | Register a new user account.                                                |
| PUT    | [`/put/admin/config`](#put-putadminconfig)                                        | Patch the runtime-tier configuration.                                       |
| PUT    | [`/put/assign_album`](#put-putassign_album)                                       | Move one asset, or one album directory, into another album.                 |
| PUT    | [`/put/delete_share`](#put-putdelete_share)                                       | Remove one share from an album.                                             |
| PUT    | [`/put/edit_flags`](#put-putedit_flags)                                           | Set or clear the trash flag on the listed assets.                           |
| PUT    | [`/put/edit_rating`](#put-putedit_rating)                                         | Rate the listed assets 0–5, or clear the rating.                            |
| PUT    | [`/put/edit_share`](#put-putedit_share)                                           | Create or replace one of an album's share entries.                          |
| PUT    | [`/put/edit_tag`](#put-putedit_tag)                                               | Add and remove tags on the listed assets and return the resulting tag list. |
| PUT    | [`/put/regenerate-thumbnail-with-frame`](#put-putregenerate-thumbnail-with-frame) | Replace an asset's derivative tiers with an uploaded frame.                 |
| PUT    | [`/put/rotate-image`](#put-putrotate-image)                                       | Rotate an image 90° counter-clockwise and rebuild its derivatives.          |
| PUT    | [`/put/set_album_cover`](#put-putset_album_cover)                                 | Set the cover image of an album.                                            |
| PUT    | [`/put/set_album_title`](#put-putset_album_title)                                 | Set the display title of an album.                                          |
| PUT    | [`/put/set_user_defined_description`](#put-putset_user_defined_description)       | Set or clear the user-defined description of an asset.                      |
| PUT    | [`/put/users/admin`](#put-putusersadmin)                                          | Grant or revoke a user's admin role.                                        |
| PUT    | [`/put/users/disabled`](#put-putusersdisabled)                                    | Lock or unlock a user account (admin-only).                                 |
| PUT    | [`/put/users/password`](#put-putuserspassword)                                    | Change a user's password.                                                   |
| PUT    | [`/put/users/sharing`](#put-putuserssharing)                                      | Set a user's sharing flag.                                                  |
| GET    | [`/redirect-to-login`](#get-redirect-to-login)                                    | Redirect to the sign-in page.                                               |
| GET    | [`/register`](#get-register)                                                      | Serve the SPA shell for the first-admin registration page.                  |
| GET    | [`/registerSW.js`](#get-registerswjs)                                             | Serve the service worker registration script.                               |
| GET    | [`/serviceWorker.js`](#get-serviceworkerjs)                                       | Serve the service worker script.                                            |
| GET    | [`/setting`](#get-setting)                                                        | Serve the SPA shell for the settings path.                                  |
| GET    | [`/share/{path}`](#get-sharepath)                                                 | Serve the SPA shell for a share path.                                       |
| GET    | [`/tags`](#get-tags)                                                              | Serve the SPA shell for the tags page.                                      |
| GET    | [`/timeline`](#get-timeline)                                                      | Serve the SPA shell for the timeline page.                                  |
| GET    | [`/timeline/view/{path}`](#get-timelineviewpath)                                  | Serve the SPA shell for a timeline view path resolved by the client.        |
| GET    | [`/trashed`](#get-trashed)                                                        | Serve the SPA shell for the trash page.                                     |
| GET    | [`/trashed/view/{path}`](#get-trashedviewpath)                                    | Serve the SPA shell for a trash view path resolved by the client.           |
| GET    | [`/unauthorized`](#get-unauthorized)                                              | Bodiless 401 probe for diagnostics.                                         |
| GET    | [`/videos`](#get-videos)                                                          | Serve the SPA shell for the videos page.                                    |
| GET    | [`/videos/view/{path}`](#get-videosviewpath)                                      | Serve the SPA shell for a videos view path resolved by the client.          |
| GET    | [`/{dynamic_album_id}`](#get-dynamic_album_id)                                    | Serve the SPA shell for a one-segment album path, 404 for anything else.    |
| GET    | [`/{path}`](#get-path)                                                            | Serve the SPA shell for unmatched paths, verifying album paths first.       |

## auth

Authentication and token renewal

### DELETE /delete/admin/user-shares

**Delete any user share (admin cleanup).**

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401.

Errors: 400 invalid ids — 401 missing or invalid credentials, non-admin
caller, or share credentials — 404 no such user share — 405 read-only mode —
500 storage failure.

Operation ID: `delete_admin_user_share`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [AdminDeleteUserShareRequest](#admindeleteusersharerequest)

| Property    | Type                                  | Required | Description |
| ----------- | ------------------------------------- | -------- | ----------- |
| `recipient` | string                                | yes      |             |
| `sharer`    | string                                | yes      |             |
| `subject`   | [UserShareSubject](#usersharesubject) | yes      |             |

Example request:

```json
{
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User share deleted                                                                         | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | No such user share                                                                         | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### DELETE /delete/invites/{invite_id}

**Revoke an invite token.**

Admin-only. The invite's row is removed, so its token stops redeeming
immediately; a registration attempt afterwards answers 404. Ids come from
`GET /get/invites`.

Corner cases: Revoking an already-removed id is a 404, not a success — the
second caller cannot distinguish "revoked twice" from "never existed", which
leaks nothing.

Errors: 401 missing or invalid admin credentials — 404 unknown invite id — 405
read-only mode — 500 storage failure.

Operation ID: `delete_invite`

Security: **cookie_jwt**

#### Parameters

| Name        | In   | Type   | Required | Description                             |
| ----------- | ---- | ------ | -------- | --------------------------------------- |
| `invite_id` | path | string | yes      | Invite id as listed by GET /get/invites |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Invite revoked                                                                             | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown invite id                                                                          | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### DELETE /delete/user-shares

**Revoke one of the caller's own user shares.**

Caller-keyed: only a row issued by the session caller can match, so a
non-sharer (or a nonexistent row) answers the same 404 — no oracle about other
users' user shares. A successful revoke bumps the recipient's user-shares
revision, killing their next prefetch and outstanding snapshots.

Errors: 400 invalid `recipient` — 401 missing or invalid credentials — 404 no
such user share of the caller — 405 read-only mode — 500 storage failure.

Operation ID: `delete_user_share`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [RevokeUserShareRequest](#revokeusersharerequest)

| Property    | Type                                  | Required | Description |
| ----------- | ------------------------------------- | -------- | ----------- |
| `recipient` | string                                | yes      |             |
| `subject`   | [UserShareSubject](#usersharesubject) | yes      |             |

Example request:

```json
{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User share revoked                                                                         | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | No such user share of the caller                                                           | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### DELETE /delete/users/{user_id}

**Delete a user account (admin remediation).**

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401. The deletion refuses to leave zero admins; deleting the sole admin
is therefore impossible, while self-delete with another admin present
succeeds. The identity record (including its password hash) is removed in one
store write.

Requires re-authentication via the `X-Picasu-Password` header (403 when it is
missing or wrong). Refuses with 409 while the user still has personal photos.

Corner cases: Unknown `user_id` names no user. An invalid id (empty or over 64
chars) is a 400. Read-only mode refuses with 405.

Errors: 400 invalid `user_id` — 401 missing or invalid credentials, non-admin
caller, or share credentials — 403 missing or wrong re-authentication password
— 404 unknown `user_id` — 405 read-only mode — 409 deletion would leave zero
admins, or the user still has personal photos — 500 storage failure.

Operation ID: `delete_user_handler`

Security: **cookie_jwt**

#### Parameters

| Name      | In   | Type   | Required | Description       |
| --------- | ---- | ------ | -------- | ----------------- |
| `user_id` | path | string | yes      | User id to delete |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User deleted                                                                               | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown user id                                                                            | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | Deletion would leave zero admins or user still has personal photos                         | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### GET /get/admin/user-shares

**List every user share (admin cleanup view, e.g. for disabled sharers).**

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401.

Errors: 401 missing or invalid credentials, non-admin caller, or share
credentials — 500 storage failure.

Operation ID: `list_all_user_shares_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | All user shares                                                                            | array of [UserShare](#usershare)      |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "permission": "read",
    "recipient": "string",
    "sharer": "string",
    "subject": {
      "type": "root"
    }
  }
]
```

### GET /get/invites

**List invite tokens' metadata.**

Admin-only. Returns every invite with its display `prefix`, creator, expiry
and — once redeemed — the `usedBy` user id. Tokens themselves are never
returned: `id` is the blake3 hash of the token (preimage-resistant and useless
as a bearer) and identifies the invite for
`DELETE /delete/invites/{invite_id}`.

Corner cases: A store that has never seen an invite returns an empty list
rather than an error.

Errors: 401 missing or invalid admin credentials — 500 storage failure.

Operation ID: `list_invites_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Invite metadata, never tokens                                                              | array of [InviteView](#inviteview)    |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "createdBy": "string",
    "expiresAt": 0,
    "id": "string",
    "prefix": "string",
    "usedBy": "string",
    "username": "string"
  }
]
```

### GET /get/invites/limits

**Report the invite creation limits the admin console enforces.**

Admin-only. The console fetches this when building the invite panel so the
client-side expiry parser validates against the same bound the server
enforces, instead of hard-coding policy.

Errors: 401 missing or invalid admin credentials.

Operation ID: `invite_limits_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                              | Description                                                                                | Content                               |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Invite creation limits                                                                     | [InviteLimits](#invitelimits)         |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |

Example response (200):

```json
{
  "maxExpiryHours": 0
}
```

### GET /get/self/profile

**Read the caller's own identity from the user store.**

Any logged-in user may call this; share tokens are rejected by `GuardUser`.
Reading is allowed while read-only mode is on.

Errors: 401 missing/invalid session or share token; 403 no enrolled users; 404
unknown user; 500 storage failure.

Operation ID: `get_self_profile_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                                     |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Self profile                                                                               | [SelfProfileResponse](#selfprofileresponse) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)       |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                           |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | —                                           |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                           |

Example response (200):

```json
{
  "settings": {},
  "user": {
    "admin": true,
    "home": "string",
    "userId": "string"
  }
}
```

### GET /get/server-info

**Report anonymous enrollment state for boot routing.**

Answers without credentials in every install state so the login and register
pages can route before any session exists: `enrolled` is true once any user
row exists, `enrollmentOpen` is true only on an empty store with the bootstrap
flag set, and `captcha` is always null for now.

Corner cases: the shape is fixed to exactly `enrolled`, `enrollmentOpen` and
`captcha` — no user rows or secrets are ever included. The response carries
`Cache-Control: no-store` because enrollment state flips on first registration
and must never be served stale.

Errors: 500 storage failure.

Operation ID: `server_info_handler`

#### Responses

| Status                                                                         | Description      | Content                   |
| ------------------------------------------------------------------------------ | ---------------- | ------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Enrollment state | [ServerInfo](#serverinfo) |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error   | —                         |

Example response (200):

```json
{
  "captcha": {},
  "enrolled": true,
  "enrollmentOpen": true
}
```

### GET /get/user-shares/incoming

**List the user shares the caller holds (incoming).**

Errors: 401 missing or invalid credentials — 500 storage failure.

Operation ID: `list_incoming_user_shares`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User shares held by the caller                                                             | array of [UserShare](#usershare)      |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "permission": "read",
    "recipient": "string",
    "sharer": "string",
    "subject": {
      "type": "root"
    }
  }
]
```

### GET /get/user-shares/outgoing

**List the user shares the caller issued (outgoing).**

Errors: 401 missing or invalid credentials — 500 storage failure.

Operation ID: `list_outgoing_user_shares`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User shares issued by the caller                                                           | array of [UserShare](#usershare)      |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "permission": "read",
    "recipient": "string",
    "sharer": "string",
    "subject": {
      "type": "root"
    }
  }
]
```

### GET /get/users

**List all users ordered by id, role-filtered by the caller.**

An admin receives the full `{userId, admin, disabled, sharesEnabled}` record
per user; any other session receives `{userId}` only.

Password hashes are never exported. Share tokens are rejected with 401. An
empty store refuses with the window-aware enrollment hint (401 in all states);
enrollment state is served by GET /get/server-info.

Errors: 401 missing or invalid session, share token, or empty store — 500
storage failure.

Operation ID: `list_users_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                                  |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ---------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User list (admin: full entries; non-admin: userId only)                                    | array of [UserListEntry](#userlistentry) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)    |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                        |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                        |

Example response (200):

```json
[
  {
    "admin": true,
    "disabled": true,
    "sharesEnabled": true,
    "userId": "string"
  }
]
```

### POST /post/invites

**Create a single-use invite token.**

Admin-only. The `token` field is shown exactly once: only its blake3 hash is
stored, so the value cannot be retrieved again — the admin distributes it out
of band (for example as `${origin}/register?invite=${token}`). Expiry is
required, in hours (`0` never expires — pass 168 for the conventional 7-day
lifetime); the invite redeems once, for a single registration.

Corner cases: Creating an invite requires a live admin session, so on an empty
store invites are created only after the first bootstrap. Listing, expiry, use
and revoke are handled by `GET /get/invites` and
`DELETE /delete/invites/{invite_id}`. An optional `username` binds the invite
to that user id (403 on mismatch at redeem).

Errors: 400 negative or over-limit `expiresInHours` (max one year) or invalid
`username` — 401 missing or invalid admin credentials — 405 read-only mode —
500 storage failure.

Operation ID: `create_invite_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [CreateInviteRequest](#createinviterequest)

| Property         | Type             | Required | Description                                                     |
| ---------------- | ---------------- | -------- | --------------------------------------------------------------- |
| `expiresInHours` | integer(int64)   | yes      | Lifetime of the invite in hours, required: `0` means the invite |
| `username`       | string, nullable | no       | Optional user id the invite is bound to. Trimmed; empty or      |

Example request:

```json
{
  "expiresInHours": 0,
  "username": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                                       |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | --------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Invite created; token returned once                                                        | [CreateInviteResponse](#createinviteresponse) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                             |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)         |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                             |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                             |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                             |

Example response (200):

```json
{
  "invite": {
    "createdBy": "string",
    "expiresAt": 0,
    "id": "string",
    "prefix": "string",
    "usedBy": "string",
    "username": "string"
  },
  "token": "string"
}
```

### POST /post/logout

**Clear the session cookie.**

`HttpOnly` cookies cannot be removed by page JS, so logout is a server round
trip. Idempotent: succeeds with or without a live session. The presented token
is revoked (filed in the revocation list until its expiry), so it stops
working even though it stays cryptographically valid; the cookie is always
cleared and the answer is always 204.

Operation ID: `logout`

#### Responses

| Status                                                              | Description            | Content |
| ------------------------------------------------------------------- | ---------------------- | ------- |
| [204 No Content](https://tools.ietf.org/html/rfc7231#section-6.3.5) | Session cookie cleared | —       |

### POST /post/renew-hash-token

**Exchange an expired image-serving token for a freshly issued one.**

The submitted token is decoded with expiration checking disabled, so an
expired but correctly signed token is accepted. The returned token keeps the
original `hash`, `assetId` and `allowOriginal` claims and expires 300 seconds
after it is issued.

Corner cases: The request must also carry a valid, unexpired prefetch
timestamp bearer token, and the `timestamp` claim of the submitted token must
match it — renewing only extends the lifetime of the same snapshot.

Errors: 400 unusable request body — 401 unverifiable signature, mismatched
`timestamp`, or a missing or invalid timestamp bearer token — 500 internal
failure.

Operation ID: `renew_hash_token`

Security: **bearer_token**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [RenewHashToken](#renewhashtoken)

| Property           | Type   | Required | Description |
| ------------------ | ------ | -------- | ----------- |
| `expiredHashToken` | string | yes      |             |

Example request:

```json
{
  "expiredHashToken": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                                       |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | --------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Hash token renewed                                                                         | [RenewHashTokenReturn](#renewhashtokenreturn) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                             |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)         |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                             |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                             |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                             |

Example response (200):

```json
{
  "token": "string"
}
```

### POST /post/renew-timestamp-token

**Exchange an expired prefetch timestamp token for a freshly issued one.**

Accepts share credentials (`x-album-id` + `x-share-id` headers or `albumId` +
`shareId` query parameters) or an admin JWT cookie. The submitted token is
decoded with expiration checking disabled and reissued with its original
snapshot `timestamp` and resolved share intact, expiring 300 seconds later.

A presenter may only renew a snapshot minted for themselves: a share presenter
renews only its own share's snapshot (share-pair equality), and a user
presenter renews only snapshots whose `caller` equals their user id. Admins
are not exempt. The embedded share is also re-resolved from the DB before
re-issue, so a share that has since been disabled or expired stops yielding
refreshed tokens.

Corner cases: Re-renewing keeps addressing the same snapshot, so only the
expiry changes and the underlying data is not re-read.

Errors: 400 only one of the share credential header or query pair given — 401
missing or invalid credentials, a token whose share differs from the
presenter's, an expired or removed embedded share, or an unverifiable token
signature — 500 internal failure.

Operation ID: `renew_timestamp_token`

Security: **album_id**, **share_id**, **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [RenewTimestampToken](#renewtimestamptoken)

| Property | Type   | Required | Description |
| -------- | ------ | -------- | ----------- |
| `token`  | string | yes      |             |

Example request:

```json
{
  "token": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                                                 |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Timestamp token renewed                                                                    | [RenewTimestampTokenReturn](#renewtimestamptokenreturn) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                                       |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)                   |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                                       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                                       |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                                       |

Example response (200):

```json
{
  "token": "string"
}
```

### POST /post/user-shares

**Share the caller-owned personal subject with `recipient` (read-only, v1).**

The sharer is the session caller; the subject must resolve inside the caller's
own personal space (a root subject covers the caller's tree, an album subject
must name the caller's personal album). A duplicate user share is an
idempotent 200 with no revision bump.

Errors: 400 self-share or invalid `recipient` — 401 missing or invalid
credentials — 404 unknown `recipient`, missing album, or an album outside the
caller's personal tree (no oracle) — 405 read-only mode — 500 storage failure.

Operation ID: `create_user_share_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [CreateUserShareRequest](#createusersharerequest)

| Property    | Type                                  | Required | Description |
| ----------- | ------------------------------------- | -------- | ----------- |
| `recipient` | string                                | yes      |             |
| `subject`   | [UserShareSubject](#usersharesubject) | yes      |             |

Example request:

```json
{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User share created (or already present)                                                    | [UserShare](#usershare)               |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown recipient or album outside the caller's tree                                       | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "permission": "read",
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}
```

### POST /post/users/authenticate

**Sign in and issue the session cookie (`HttpOnly`).**

A `{ userId, password }` object verifies against the user and password
stores. On success the JWT travels in a `Set-Cookie: jwt=...; HttpOnly;
SameSite=Strict; Path=/` response header — page JS never sees the token
— and the body carries only the session profile
`{ userId, admin }` for the client to display. Tokens are signed with
`authKey`, or with a secret generated once per process when `authKey`
is unset, so changing `authKey` invalidates every token issued under
the previous one.

Errors: 400 the login `userId` is empty or longer than 64 characters, or the
body does not parse as a login object — 401 unknown user or wrong password (on
an empty store every login is unknown: enrollment happens only via
`POST /post/users/bootstrap`) — 429 the attempt is throttled (`Retry-After`
carries the remaining ban seconds) — 500 internal error.

Brute-force throttle: before the KDF runs, every attempt reserves a slot and
then checks the IP-short, IP-long, and user-long buckets (see
[`crate::auth::rate_limit`]); while any bucket bans, a 429 is returned without
hashing. Evaluated failures record into all applicable buckets, a success
drops the username entry and clears the IP burst bucket (keeping IP-long
history), and throttled attempts are never recorded. The environment-only kill
switch `PICASU_RATE_LIMITS=false` (exact match) also bypasses the throttle —
for fuzzing runs — while the failure logging stays.

Operation ID: `authenticate`

#### Request Body

Content type: `application/json` · Required: yes

Schema: [LoginRequest](#loginrequest)

| Property   | Type   | Required | Description |
| ---------- | ------ | -------- | ----------- |
| `password` | string | yes      |             |
| `userId`   | string | yes      |             |

Example request:

```json
{
  "password": "string",
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Session profile; JWT in HttpOnly Set-Cookie                                                | [UserSummary](#usersummary)           |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [429 Too Many Requests](https://tools.ietf.org/html/rfc6585#section-4)         | Too many login attempts; see Retry-After                                                   | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}
```

### POST /post/users/bootstrap

**Enroll the first administrator.**

The only online admin-granting path. Open only while the user store is empty
**and `--bootstrap-admin` is set**; the created user is forced to
`admin: true`. Closed by default: with the flag off an empty store rejects
with the same 401 as every other guarded surface, and once any user exists the
window stays shut (further users come from `POST /post/users/register`; role
changes from `PUT /put/users/admin`).

Corner cases: The password is trimmed before hashing.

Errors: 400 invalid `userId` or password violating the policy — 401 the
bootstrap window is closed (flag off, or the store is non-empty) — 405
read-only mode — 409 `userId` already exists — 500 storage failure.

Operation ID: `bootstrap_admin_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [BootstrapRequest](#bootstraprequest)

| Property   | Type   | Required | Description |
| ---------- | ------ | -------- | ----------- |
| `password` | string | yes      |             |
| `userId`   | string | yes      |             |

Example request:

```json
{
  "password": "string",
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | First administrator enrolled                                                               | [UserSummary](#usersummary)           |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | User already exists                                                                        | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}
```

### POST /post/users/register

**Register a new user account.**

Public route (no auth guard) behind the read-only guard. Three gates, in
order: a valid admin session registers without an invite; with
`allowRegistration` on, anyone registers without an invite; otherwise a valid,
unexpired, unused invite is required. Non-admin sessions count as anonymous
for gating. The account is always created with `admin: false` —
`POST /post/users/bootstrap` (flag ∧ empty store) is the only online
admin-granting path. While an invite is not needed (admin session or open
knob), an `invite` in the body is ignored: it neither fails nor gets burned.

Corner cases: The password is trimmed once and must satisfy the default policy
(see `auth::password::check_strength`); an empty `invite` string counts as
absent. Invite redemption marks the token used and inserts the user record in
one transaction, so a failed request never half-consumes an invite. An invite
may be bound to a `username` at creation; redemption then requires that same
id.

Errors: 400 invalid `userId` or password violating the policy — 403
registration disabled (no invite), invite expired, or invite username mismatch
— 404 unknown or revoked invite token — 405 read-only mode — 409 `userId`
already exists or invite already used — 500 storage failure.

Operation ID: `register_user_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [RegisterRequest](#registerrequest)

| Property   | Type             | Required | Description                                                        |
| ---------- | ---------------- | -------- | ------------------------------------------------------------------ |
| `invite`   | string, nullable | no       | Single-use invite token. Required while `allowRegistration` is off |
| `password` | string           | yes      |                                                                    |
| `userId`   | string           | yes      |                                                                    |

Example request:

```json
{
  "invite": "string",
  "password": "string",
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Account registered (non-admin)                                                             | [UserSummary](#usersummary)           |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Registration disabled or invite expired                                                    | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown or revoked invite token                                                            | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | User already exists or invite already used                                                 | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}
```

### PUT /put/users/admin

**Grant or revoke a user's admin role.**

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401. A change that would leave zero admins is refused, whether the target
is the caller or the sole other admin; self-demotion with another admin
present succeeds (transfer). No-op same-flag writes succeed without an audit
line.

Requires re-authentication via the `X-Picasu-Password` header (403 when it is
missing or wrong).

Corner cases: Unknown `userId` names no user. The caller id is read from the
dispatch-validated claims, never from the body.

Errors: 400 invalid `userId` — 401 missing or invalid credentials, non-admin
caller, or share credentials — 403 missing or wrong re-authentication password
— 404 unknown `userId` — 405 read-only mode — 409 demotion would leave zero
admins — 500 storage failure.

Operation ID: `set_user_admin_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetUserAdminRequest](#setuseradminrequest)

| Property | Type    | Required | Description |
| -------- | ------- | -------- | ----------- |
| `admin`  | boolean | yes      |             |
| `userId` | string  | yes      |             |

Example request:

```json
{
  "admin": true,
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Admin role updated                                                                         | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | Demotion would leave zero admins                                                           | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/users/disabled

**Lock or unlock a user account (admin-only).**

Locked accounts cannot log in and their outstanding sessions die; personal
data and shares are untouched, and re-enabling restores access with a fresh
login.

Operation ID: `set_user_disabled_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetUserDisabledRequest](#setuserdisabledrequest)

| Property   | Type    | Required | Description |
| ---------- | ------- | -------- | ----------- |
| `disabled` | boolean | yes      |             |
| `userId`   | string  | yes      |             |

Example request:

```json
{
  "disabled": true,
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Account disabled state updated                                                             | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | Disabling would leave zero enabled admins                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/users/password

**Change a user's password.**

A self-change (target == caller) always requires the correct `oldPassword`,
admins included; an admin may set another user's password without the old one
(recovery path). A non-admin may only change their own. The new password is
trimmed and must satisfy the default password policy after trimming (length
floor/ceiling, blocklist, user-id and pattern rules — see
`auth::password::check_strength`).

Corner cases: Any authenticated user reaches this route (share tokens are
rejected); unauthenticated callers are denied at dispatch.

Requires re-authentication via the `X-Picasu-Password` header (403 when it is
missing or wrong).

Errors: 400 invalid `userId`, `newPassword` violating the password policy, or
a wrong/missing `oldPassword` on self-change — 403 non-admin targeting another
user — 404 unknown `userId` — 405 read-only mode — 500 storage failure. 401 is
the `GuardUser` cookie guard rejecting an unauthenticated or sessionless
caller, or this route revoking the session after the (ip, jti) guess budget is
spent.

Operation ID: `set_user_password_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetUserPasswordRequest](#setuserpasswordrequest)

| Property      | Type             | Required | Description |
| ------------- | ---------------- | -------- | ----------- |
| `newPassword` | string           | yes      |             |
| `oldPassword` | string, nullable | no       |             |
| `userId`      | string           | yes      |             |

Example request:

```json
{
  "newPassword": "string",
  "oldPassword": "string",
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Password updated                                                                           | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input or wrong current password                                                    | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/users/sharing

**Set a user's sharing flag.**

Admin-only. Sharing is not a liveness property, so no zero-enabled-admin check
applies. A same-flag write is a no-op reporting success without an audit line.

Errors: 400 invalid `userId` — 401 missing or invalid credentials, non-admin
caller, or share credentials — 404 unknown `userId` — 405 read-only mode — 500
storage failure.

Operation ID: `set_user_sharing_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetUserSharingRequest](#setusersharingrequest)

| Property  | Type    | Required | Description |
| --------- | ------- | -------- | ----------- |
| `enabled` | boolean | yes      |             |
| `userId`  | string  | yes      |             |

Example request:

```json
{
  "enabled": true,
  "userId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Account sharing state updated                                                              | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

## albums

Albums and shares: creation, assignment, covers, titles, descriptions, share
links

### GET /get/get-albums

**List every album the metadata tree knows.**

Returns one entry per album with `albumId`, `albumName`, the album's
`shareList` share definitions, `dirPath` and `parentAlbumId`.

Corner cases: `dirPath` is reported relative to the configured `imagePath` (or
`users_home` for personal albums); albums outside both roots have a null
`dirPath` so no host absolute path crosses the API. `parentAlbumId` names the
direct parent directory album and is `null` for top-level dir albums and all
manually created albums. Share entries carry `hasPassword` presence only — the
stored password is never returned by an album read. Each album's `shareList`
is scoped to the caller: only shares they created are listed (see
[`crate::storage::db::share_visible_to`]). A foreign personal album appears
only while a read user share is live, marked by `grantedBy`; unshared foreign
albums are omitted. Each sharer with at least one such granted row also gets
one virtual grantor root (`albumId` prefixed with [`VIRTUAL_GRANTOR_PREFIX`])
unless the sharer's real root is already listed; the virtual id resolves in no
album lookup and grants no access.

Errors: 401 missing, invalid or share-role session — 403 no enrolled users —
500 storage failure.

Operation ID: `get_albums`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | List of albums                                                                             | array of [AlbumInfo](#albuminfo)      |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "albumId": "string",
    "albumName": "string",
    "dirPath": "string",
    "grantedBy": "string",
    "owner": "string",
    "parentAlbumId": "string",
    "root": "string",
    "shareList": {
      "key": {
        "description": "string",
        "exp": 0,
        "hasPassword": true,
        "keyFingerprint": "string",
        "showDownload": true,
        "showMetadata": true,
        "showUpload": true
      }
    }
  }
]
```

### GET /get/share/token

**Reveal the bearer token for one of an album's shares.**

The album must be manageable by the caller — owned when personal, visible when
public (invisible or foreign-personal albums answer 404, same no-oracle canon
as the other share endpoints). The entry is then located by its non-secret
fingerprint; the bearer is returned only when the entry's `created_by` equals
the caller. Any other case — unknown fingerprint, foreign creator, including
an admin who did not create the share — answers 404 with the same message, so
existence is never disclosed to non-creators. Retrieval is logged at info
level without the token value.

Operation ID: `get_share_token`

Security: **cookie_jwt**

#### Parameters

| Name          | In    | Type   | Required | Description                                    |
| ------------- | ----- | ------ | -------- | ---------------------------------------------- |
| `album_id`    | query | string | yes      | Album holding the share                        |
| `fingerprint` | query | string | yes      | 16-char blake3 fingerprint of the share bearer |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share bearer token                                                                         | [ShareTokenReturn](#sharetokenreturn) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "token": "string"
}
```

### POST /post/create_dir_album

**Create a subdirectory under a dir-album and register it as an album.**

`name` is trimmed and must be a single path segment — no separator, no `.` or
`..`. The directory is created directly under the existing parent album's own
directory, registered as an album, and the parent album is refreshed before
the response returns.

Corner cases: The new album's ID is returned as a string. A failure after the
directory was created but before the album was registered leaves the empty
directory behind.

Errors: 400 unusable `name`, or a `parentAlbumId` that names no dir-album —
401 missing or invalid credentials — 405 read-only mode — 409 a directory with
that name already exists under the parent — 500 the album was not registered
or the parent not refreshed.

Operation ID: `create_dir_album`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [CreateDirAlbumData](#creatediralbumdata)

| Property        | Type   | Required | Description                                                   |
| --------------- | ------ | -------- | ------------------------------------------------------------- |
| `name`          | string | yes      | A single path segment: no separator and no control character. |
| `parentAlbumId` | string | yes      |                                                               |

Example request:

```json
{
  "name": "string",
  "parentAlbumId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | New album ID                                                                               | string                                |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | A directory with that name already exists                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### POST /post/create_share

**Create a share for an album and return its generated id.**

`albumId` must name an existing album row. The returned id is a freshly
generated 64-character lowercase alphanumeric string that becomes the album's
`shareList` key. `exp` is stored verbatim as unix seconds, where `0` marks a
share that never expires; `password`, `showMetadata`, `showDownload` and
`showUpload` are stored as posted and decide what later requests carrying the
share may do.

Corner cases: The id is generated, never supplied by the caller, so a second
share for the same album is a separate entry. Nothing is written unless the
album exists. The caller's user id is recorded as the share's owner in the
same transaction, which is what per-caller album listings filter on.

Errors: 400 unusable request body — 401 missing or invalid credentials — 404
`albumId` names no album — 405 read-only mode — 500 storage failure.

Operation ID: `create_share`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [CreateShare](#createshare)

| Property       | Type             | Required | Description |
| -------------- | ---------------- | -------- | ----------- |
| `albumId`      | string           | yes      |             |
| `description`  | string           | yes      |             |
| `exp`          | integer(int64)   | yes      |             |
| `password`     | string, nullable | no       |             |
| `showDownload` | boolean          | yes      |             |
| `showMetadata` | boolean          | yes      |             |
| `showUpload`   | boolean          | yes      |             |

Example request:

```json
{
  "albumId": "string",
  "description": "string",
  "exp": 0,
  "password": "string",
  "showDownload": true,
  "showMetadata": true,
  "showUpload": true
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                                     |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share link created                                                                         | [CreateShareResponse](#createshareresponse) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                           |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)       |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                           |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Album not found                                                                            | —                                           |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                           |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                           |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                           |

Example response (200):

```json
{
  "fingerprint": "string",
  "link": "string"
}
```

### PUT /put/assign_album

**Move one asset, or one album directory, into another album.**

`assetId` addresses the asset record and `albumId` the destination album,
whose directory is resolved from the album directory cache. Only the file at
the asset's own path moves, never hash-matched duplicates: the stored path and
album membership are rewritten to match, an album moves as its whole directory
tree with every descendant record's path rewritten, and a `.xmp` sidecar rides
along with the file. Album aggregates are maintained by deltas; the
query-cache version is bumped before the response returns, so the next
prefetch already reflects the move.

Corner cases: `onConflict` is required and has no default — `skip` leaves an
existing destination untouched and reports `skipped`, `rename` lands under a
suffixed name and reports `renamedFrom`, a plain move reports `moved`. An
asset already sitting in the destination directory reports `moved` without
anything being rewritten, and an album moved into itself or into one of its
own sub-albums is rejected. Compressed thumbnails and videos are keyed by
content hash, not by path, so no derivative moves or is invalidated.

Errors: 400 unknown asset or album id, a source path or album directory that
no longer exists, or a destination album that has no directory — 401 missing
or invalid credentials; share tokens are not accepted — 405 read-only mode —
500 storage failure.

Operation ID: `assign_album`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [AssignAlbumData](#assignalbumdata)

| Property     | Type                      | Required | Description                                                       |
| ------------ | ------------------------- | -------- | ----------------------------------------------------------------- |
| `albumId`    | string                    | yes      | Destination album ID; must be a filesystem-backed directory album |
| `assetId`    | string                    | yes      | Path-primary asset ID. The handler resolves the record and its    |
| `onConflict` | [OnConflict](#onconflict) | yes      |                                                                   |

Example request:

```json
{
  "albumId": "string",
  "assetId": "string",
  "onConflict": "skip"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Item assigned to album                                                                     | [AssignResult](#assignresult)         |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input or item not found                                                            | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "outcome": "moved"
}
```

### PUT /put/delete_share

**Remove one share from an album.**

`albumId` names the album and `shareId` the entry to drop from its share list.
The removal is committed to the album's stored share list, no `.albuminfo.xmp`
sidecar is written, and the in-memory tree is rebuilt before the call returns.

Corner cases: removing a share that is not present, or addressing an `albumId`
that holds no album row, is a silent no-op that still answers 200 rather than
a 404.

Errors: 400 malformed body — 401 missing or invalid admin credentials; share
tokens are not accepted — 405 read-only mode — 500 storage failure.

Operation ID: `delete_share`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [DeleteShare](#deleteshare)

| Property  | Type   | Required | Description |
| --------- | ------ | -------- | ----------- |
| `albumId` | string | yes      |             |
| `shareId` | string | yes      |             |

Example request:

```json
{
  "albumId": "string",
  "shareId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share deleted                                                                              | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/edit_share

**Create or replace one of an album's share entries.**

The submitted `share` object is stored under the key `share.url`, replacing
any entry already held under that key, so a share is edited by posting a
complete object. The password is the exception to the full replace: an absent
or `null` `password` keeps the stored secret, the empty string clears it, and
any other string sets it. The payload is never checked against the album, no
`.albuminfo.xmp` sidecar is written, and the in-memory tree is rebuilt before
the call returns.

Corner cases: an `albumId` that holds no album row is a silent no-op that
still answers 200.

Errors: 400 malformed body — 401 missing or invalid admin credentials; share
tokens are not accepted — 405 read-only mode — 500 storage failure.

Operation ID: `edit_share`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [EditShare](#editshare)

| Property  | Type            | Required | Description |
| --------- | --------------- | -------- | ----------- |
| `albumId` | string          | yes      |             |
| `share`   | [Share](#share) | yes      |             |

Example request:

```json
{
  "albumId": "string",
  "share": {
    "createdBy": "string",
    "description": "string",
    "exp": 0,
    "password": "string",
    "showDownload": true,
    "showMetadata": true,
    "showUpload": true,
    "url": "string"
  }
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share updated                                                                              | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/set_album_cover

**Set the cover image of an album.**

`albumId` must resolve to an album record and `coverAssetId` to an existing
record. The album's `cover` becomes `coverAssetId` and its `thumbhash` is
overwritten with the cover's, and the in-memory tree is rebuilt before the
call returns.

The new cover is persisted to the album's `.albuminfo.xmp` sidecar (as
`picasu:CoverAssetId`) via the shared sidecar-then-store contract, so it
survives a database rebuild. The cover's kind is never checked, so any asset
can serve as the cover.

Errors: 400 `albumId` names a media record — 401 missing or invalid
credentials; share tokens are not accepted — 404 `albumId` or `coverAssetId`
names no record — 405 read-only mode — 500 storage failure.

Operation ID: `set_album_cover`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetAlbumCover](#setalbumcover)

| Property       | Type   | Required | Description                                  |
| -------------- | ------ | -------- | -------------------------------------------- |
| `albumId`      | string | yes      |                                              |
| `coverAssetId` | string | yes      | The `asset_id` of the image to set as cover. |

Example request:

```json
{
  "albumId": "string",
  "coverAssetId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Album cover updated                                                                        | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/set_album_title

**Set the display title of an album.**

`albumId` names the album to edit and `title` its new display title. Both the
raw display `title` and `custom_title`, the value written to the album's
`.albuminfo.xmp` sidecar, take the submitted value, and the in-memory tree is
rebuilt before the call returns.

Corner cases: `title: null` clears `custom_title` and falls `title` back to
the directory-derived default, so a cleared title leaves no empty string
behind.

Errors: 400 malformed body — 401 missing or invalid session — 403 no enrolled
user — 405 read-only mode — 500 storage failure.

Operation ID: `set_album_title`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetAlbumTitle](#setalbumtitle)

| Property  | Type             | Required | Description |
| --------- | ---------------- | -------- | ----------- |
| `albumId` | string           | yes      |             |
| `title`   | string, nullable | no       |             |

Example request:

```json
{
  "albumId": "string",
  "title": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Album title updated                                                                        | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/set_user_defined_description

**Set or clear the user-defined description of an asset.**

`index` addresses the asset in the snapshot named by `timestamp`, and
`description` replaces the field: `null` clears it, other text is
NFC-normalized and filtered to valid XML characters. The value is written to
the asset's `.albuminfo.xmp` sidecar on a best-effort basis, persisted, and
the in-memory tree is rebuilt before the call returns. Share credentials
(`x-album-id` plus `x-share-id`, or `albumId` plus `shareId`) are accepted
alongside the admin JWT cookie.

Corner cases: an index whose asset record no longer exists is skipped and
still answers 200, and a failed sidecar write is logged rather than failing
the request.

Errors: 400 malformed body or unknown snapshot id — 401 missing or invalid
session — 403 no enrolled user — 405 read-only mode — 500 out-of-range index
or storage failure.

Operation ID: `set_user_defined_description`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [SetUserDefinedDescription](#setuserdefineddescription)

| Property      | Type             | Required | Description |
| ------------- | ---------------- | -------- | ----------- |
| `description` | string, nullable | no       |             |
| `index`       | integer          | yes      |             |
| `timestamp`   | integer(int64)   | yes      |             |

Example request:

```json
{
  "description": "string",
  "index": 0,
  "timestamp": 0
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Description updated                                                                        | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

## assets

Per-asset metadata and editing: flags, rating, tags, rotation, thumbnails,
deletion

### DELETE /delete/delete-data

**Delete the listed assets: files, sidecars and metadata rows are removed.**

`assetIds` are resolved by asset ID; each entry's file and `.xmp` sidecar are
removed from disk and its metadata row is dropped. Album aggregates are
maintained by deltas.

Corner cases: An empty `assetIds` is a 400. IDs are processed in order, so a
malformed or unresolvable ID aborts the request part-way and files already
removed by earlier entries stay deleted. Deleting an album also removes every
descendant asset, sidecar and directory below it, and a compressed thumbnail
is kept while another asset still references the same content hash.

Errors: 400 empty `assetIds`, or an ID that exceeds 64 bytes — 401 missing or
invalid credentials — 404 an ID names no asset — 405 read-only mode — 500
storage failure.

Operation ID: `delete_data`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [DeleteList](#deletelist)

| Property    | Type            | Required | Description                                                          |
| ----------- | --------------- | -------- | -------------------------------------------------------------------- |
| `assetIds`  | array of string | yes      | Asset IDs to delete. Each asset is resolved via `ASSET_BY_ID` by its |
| `timestamp` | integer(int64)  | yes      |                                                                      |

Example request:

```json
{
  "assetIds": [
    "string"
  ],
  "timestamp": 0
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Data deleted                                                                               | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Asset not found                                                                            | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### GET /get/metadata/{asset_id}

**Serve the full metadata of a single asset.**

List rows carry only lean identity fields, so the detail view, sidebar and
edit prefill fetch the complete asset here. The wire shape is unchanged:
identity fields come from the asset's identity record, metadata fields from
its stored payload.

Corner cases: `timestamp` is required and must equal the prefetch token's
`timestamp` claim. When the token resolves to a share with
`show_metadata: false`, the metadata fields — including the stored path — are
cleared before responding, so a share that hides metadata cannot leak it here.
A share token may only read assets that belong to its own album; any other
`asset_id` answers 404, so the route does not reveal that the id exists.

Errors: 400 invalid `asset_id` — 401 missing, invalid, or mismatched prefetch
token — 404 unknown `asset_id` — 500 the asset record could not be composed.

Operation ID: `get_metadata`

Security: **bearer_token**

#### Parameters

| Name        | In    | Type           | Required | Description                                     |
| ----------- | ----- | -------------- | -------- | ----------------------------------------------- |
| `asset_id`  | path  | string         | yes      | Asset to read the full metadata for             |
| `timestamp` | query | integer(int64) | yes      | Must equal the prefetch token's timestamp claim |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Full metadata record for the asset                                                         | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown asset_id                                                                           | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/edit_flags

**Set or clear the trash flag on the listed assets.**

`indexArray` addresses the assets in the snapshot named by `timestamp`, and a
sent `isTrashed` value lands on each asset's own record *and* on its XMP
sidecar as the `picasu:Trashed` marker: the record is a cache, so without the
marker a rebuild from the filesystem would bring trashed files back as normal
assets. A restore removes the marker. The sidecar is written before the
record, and a write that cannot land fails the request without storing
anything. Album aggregates are maintained by deltas in the same transaction.

Corner cases: the removed `isFavorite` and `isArchived` keys are still
accepted and ignored rather than rejected, and an absent `isTrashed` leaves
every flag as it was. An index whose asset record no longer exists is skipped
and still answers 200.

Errors: 400 malformed body or unknown snapshot id — 401 missing or invalid
credentials; share tokens are not accepted — 405 read-only mode — 500
out-of-range index or storage failure.

Operation ID: `edit_flags`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [EditFlagsData](#editflagsdata)

| Property     | Type              | Required | Description |
| ------------ | ----------------- | -------- | ----------- |
| `indexArray` | array of integer  | yes      |             |
| `isTrashed`  | boolean, nullable | no       |             |
| `timestamp`  | integer(int64)    | yes      |             |

Example request:

```json
{
  "indexArray": [
    0
  ],
  "isTrashed": true,
  "timestamp": 0
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Flags updated                                                                              | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/edit_rating

**Rate the listed assets 0–5, or clear the rating.**

`indexArray` addresses the assets in the snapshot named by `timestamp`, and
`rating` carries 0–5 or `null` to clear. Each rating is written to the asset's
`.albuminfo.xmp` sidecar on a best-effort basis, persisted, and the in-memory
tree is rebuilt before the call returns.

Corner cases: a rating above 5 is rejected before any asset is touched, so one
bad value fails the whole batch. An index whose asset record no longer exists
is skipped and still answers 200, and a failed sidecar write is logged rather
than failing the request.

Errors: 400 `rating` above 5, malformed body, or unknown snapshot id — 401
missing or invalid credentials; share tokens are not accepted — 405 read-only
mode — 500 out-of-range index or storage failure.

Operation ID: `edit_rating`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [EditRatingData](#editratingdata)

| Property     | Type                     | Required | Description                        |
| ------------ | ------------------------ | -------- | ---------------------------------- |
| `indexArray` | array of integer         | yes      |                                    |
| `rating`     | integer, nullable(int32) | no       | Rating value 0–5, or null to clear |
| `timestamp`  | integer(int64)           | yes      |                                    |

Example request:

```json
{
  "indexArray": [
    0
  ],
  "rating": 0,
  "timestamp": 0
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Rating updated                                                                             | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/edit_tag

**Add and remove tags on the listed assets and return the resulting tag
list.**

`indexArray` addresses the assets in the snapshot named by `timestamp`, and
additions and removals are applied per asset in list order after
NFC-normalization and filtering to valid XML characters. Each asset's
`.albuminfo.xmp` sidecar is rewritten on a best-effort basis, and the returned
list counts every tag over the whole metadata table, not only the edited
assets.

Corner cases: a tag that sanitizes to empty is skipped on add but still serves
as the removal key, and an index whose asset record no longer exists is
skipped and still answers 200.

Errors: 400 malformed body or unknown snapshot id — 401 missing or invalid
credentials; share tokens are not accepted — 405 read-only mode — 500
out-of-range index or storage failure.

Operation ID: `edit_tag`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [EditTagsData](#edittagsdata)

| Property          | Type             | Required | Description |
| ----------------- | ---------------- | -------- | ----------- |
| `addTagsArray`    | array of string  | yes      |             |
| `indexArray`      | array of integer | yes      |             |
| `removeTagsArray` | array of string  | yes      |             |
| `timestamp`       | integer(int64)   | yes      |             |

Example request:

```json
{
  "addTagsArray": [
    "string"
  ],
  "indexArray": [
    0
  ],
  "removeTagsArray": [
    "string"
  ],
  "timestamp": 0
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Tags updated                                                                               | array of [TagInfo](#taginfo)          |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "number": 0,
    "tag": "string"
  }
]
```

### PUT /put/regenerate-thumbnail-with-frame

**Replace an asset's derivative tiers with an uploaded frame.**

The multipart body carries the `asset_id` and the `frame` file. The frame is
decoded once and rendered into both content-addressed tiers,
`object/thumb/<hash[0..2]>/<hash>.jpg` and
`object/preview/<hash[0..2]>/<hash>.jpg`, overwriting whatever was there.
`thumbhash`, `phash` and `updatedAt` are recomputed from the frame and
flushed.

Corner cases: the record is looked up and write-gated before the frame is
rendered, so an unknown or unwritable id leaves the derivative files
untouched. The stored dimensions, EXIF and `.albuminfo.xmp` sidecar are left
untouched.

Errors: 400 malformed multipart body or an `asset_id` longer than 64 bytes —
401 missing or invalid credentials; share tokens are not accepted — 404
`asset_id` names no asset record — 405 read-only mode — 500 frame decode,
derivative write, or storage failure.

Operation ID: `regenerate_thumbnail_with_frame`

Security: **cookie_jwt**

#### Request Body

Content type: `multipart/form-data` · Required: yes

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Thumbnail regenerated                                                                      | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### PUT /put/rotate-image

**Rotate an image 90° counter-clockwise and rebuild its derivatives.**

The viewer preview is loaded, rotated and re-rendered into both the thumb and
preview tiers, `width` and `height` are swapped, and `thumbhash` and `phash`
are recomputed from the rotated image. The accumulated rotation (90°, 180°,
270°, then back to 0°) is persisted to the asset's XMP sidecar as
`picasu:Rotation`, which is the source of truth a later reindex reads to
reproduce this display state. Each parent album's `updatedAt` is bumped before
the records are flushed.

Corner cases: only the derived JPEGs are re-rendered — the original file and
its EXIF data are left as they were — so the rotation is a display-level
transform that accumulates across repeated calls. The original content hash is
not recomputed.

Errors: 400 an `asset_id` longer than 64 bytes, or an album or video — 401
missing or invalid credentials; share tokens are not accepted — 404 `asset_id`
names no asset record — 405 read-only mode — 500 decode, derivative write, XMP
sidecar write, or storage failure.

Operation ID: `rotate_image`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [RotateImageRequest](#rotateimagerequest)

| Property  | Type   | Required | Description                     |
| --------- | ------ | -------- | ------------------------------- |
| `assetId` | string | yes      | Asset ID of the image to rotate |

Example request:

```json
{
  "assetId": "string"
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Image rotated                                                                              | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

## config

Server configuration: read, write, password, export/import, path completion

### GET /get/admin/config

**Full annotated view of every configuration field.**

Returns one entry per known field with its current value, tier (`host` vs
`runtime`), source (`env` vs `file`) and whether it is writable via the admin
API. Admin-only; reading is always allowed (no read-only guard).

Errors: 401 missing or invalid admin credentials.

Operation ID: `get_admin_config_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                              | Description                                                                                | Content                                        |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ---------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Annotated configuration                                                                    | array of [ConfigFieldEntry](#configfieldentry) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)          |

Example response (200):

```json
[
  {
    "name": "string",
    "requiresRestart": true,
    "source": "string",
    "tier": "string",
    "value": null,
    "writable": true
  }
]
```

### GET /get/admin/config/export

**Export the runtime-tier configuration as a versioned envelope.**

Returns the writable runtime subset with a version and scope marker so backups
stay safe to store alongside the data. The signing key is never exported.
Admin-only.

Errors: 401 missing or invalid admin credentials.

Operation ID: `get_admin_config_export_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                              | Description                                                                                | Content                                                 |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Exported runtime configuration                                                             | [AdminConfigExportResponse](#adminconfigexportresponse) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)                   |

Example response (200):

```json
{
  "config": {
    "allowRegistration": true,
    "autoRenameUploads": true,
    "fsNotifyWatcher": true,
    "maxUploadSize": 0,
    "normalizeUploadFilenames": true,
    "readOnlyMode": true,
    "uploadFolder": "string",
    "useClientTimestampInfo": true,
    "validateUploadContent": true
  },
  "scope": "string",
  "version": 0
}
```

### GET /get/config

**Serve the client-visible server configuration.**

Returns the values a client needs to drive the other operations:
`uploadFolder` (relative to the image library root), `maxUploadSize`,
`readOnlyMode`, `fsNotifyWatcher`, `normalizeUploadFilenames`,
`autoRenameUploads`, `validateUploadContent`, `useClientTimestampInfo` and
`personalAlbumsEnabled` (boolean only — whether per-user personal areas are
enabled; the host path of the personal-users root is never served).

Corner cases: the host image path is never served here — it is a host-only
setting (env/file) surfaced to admins through `GET /get/admin/config`. The
signing key is never exposed in any form. `uploadFolder` is relative and
visible to every admitted caller, so the response carries no per-tier fields
at all and is identical for every credential that passes the gate.

Errors: 400 half-supplied share credentials or an id that is not an album —
401 no valid admin or share credentials.

Operation ID: `get_config_handler`

Security: **album_id**, **share_id**, **cookie_jwt**

#### Responses

| Status                                                               | Description                                                                                | Content                               |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Public configuration                                                                       | [ConfigResponse](#configresponse)     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)   | Not found                                                                                  | —                                     |

Example response (200):

```json
{
  "autoRenameUploads": true,
  "fsNotifyWatcher": true,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "personalAlbumsEnabled": true,
  "readOnlyMode": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}
```

### GET /get/config/export

**Export the full server configuration as JSON.**

Returns the complete serialized configuration with the signing key redacted
(`authKey` is removed, never exported), so the document stays safe to store
alongside backups. `webRoot` is the only other field never serialized.

Errors: 400 invalid input — 401 no valid admin credentials.

Operation ID: `export_config_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                               | Description                                                                                | Content                               |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Exported configuration                                                                     | [AppConfig](#appconfig)               |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |

Example response (200):

```json
{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "dataHome": "string",
  "fsNotifyWatcher": true,
  "imagePath": "string",
  "indexBackstopIntervalSecs": 0,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "usersHome": "string",
  "validateUploadContent": true
}
```

### GET /get/path-completion

**Complete a filesystem directory path for the path-completion field.**

An absent or blank `path` returns the platform roots plus the subdirectories
of the server's working directory with `is_default: true`. A trailing
separator lists that directory, a bare name is matched against the roots and
the working directory, and a path with a parent lists the parent filtered by
its last segment.

Corner cases: only directories are returned, as absolute paths, sorted
case-insensitively and truncated to 50 entries. A non-empty prefix that
matches nothing is a 404, while a prefix-less listing that finds nothing
answers 200 with no children.

Errors: 400 invalid input — 401 no valid admin credentials — 404 the prefix
matched no directory — 500 the directory could not be read.

Operation ID: `get_fs_completion`

Security: **cookie_jwt**

#### Parameters

| Name   | In    | Type   | Required | Description                                                                              |
| ------ | ----- | ------ | -------- | ---------------------------------------------------------------------------------------- |
| `path` | query | string | no       | Directory path prefix to complete; absent or blank lists the roots and working directory |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Filesystem path completion                                                                 | [FsCompletion](#fscompletion)         |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "children": [
    "string"
  ],
  "is_default": true,
  "roots": [
    "string"
  ]
}
```

### POST /post/admin/config/disable-read-only

**Lift the read-only kill-switch.**

Clears `readOnlyMode` and persists the change. Admin-only and deliberately NOT
gated by `GuardMutate`: lifting the kill-switch must be callable while it is
on. Requires re-authentication via the `X-Picasu-Password` header (403 when it
is missing or wrong).

Errors: 401 missing or invalid admin credentials — 403 missing or wrong
re-authentication password — 500 config write failure.

Operation ID: `disable_read_only_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Read-only mode disabled                                                                    | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### POST /post/config/auth-key/reset

**Rotate the JWT signing key.**

Generates a new strong random key, persists it to the owner-only secrets file,
and installs it in memory. All previously issued tokens stop verifying, so
every session is invalidated by construction. Overrides from `PICASU_AUTH_KEY`
still win at the next boot (they are never persisted).

Errors: 401 missing or invalid admin credentials — 405 read-only mode — 500
the new key could not be stored.

Operation ID: `reset_auth_key_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                                       |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | --------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Signing key rotated                                                                        | [AuthKeyResetResponse](#authkeyresetresponse) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)         |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                             |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                             |

Example response (200):

```json
{
  "hasAuthKey": true
}
```

### PUT /put/admin/config

**Patch the runtime-tier configuration.**

Applies the posted runtime fields, rewrites `config.toml` and returns the
applied subset. Host-only and managed knobs in the body are rejected.
Admin-only and read-only-gated.

Errors: 400 host-only or managed knob present, or `uploadFolder` is absolute
or contains `..` — 401 missing or invalid admin credentials — 405 read-only
mode — 500 config write failure.

Operation ID: `update_admin_config_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [PartialUpdateConfigRequest](#partialupdateconfigrequest)

| Property                   | Type                     | Required | Description                                                          |
| -------------------------- | ------------------------ | -------- | -------------------------------------------------------------------- |
| `address`                  | string, nullable         | no       | Host-only (`PICASU_ADDRESS` / config `server.address`). Any presence |
| `allowRegistration`        | boolean, nullable        | no       | Runtime: `None` = don't touch.                                       |
| `authKey`                  | string, nullable         | no       | Managed, never set: the signing key lives in the owner-only secrets  |
| `autoRenameUploads`        | boolean, nullable        | no       |                                                                      |
| `bootstrapAdmin`           | boolean, nullable        | no       | Host-only (`--bootstrap-admin` / `PICASU_BOOTSTRAP_ADMIN` / config   |
| `fsNotifyWatcher`          | boolean, nullable        | no       |                                                                      |
| `loginIpBaseBanSecs`       | integer, nullable(int64) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_BASE_BAN_SECS` /     |
| `loginIpLongBaseBanSecs`   | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginIpLongMaxBanSecs`    | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginIpLongMaxFailures`   | integer, nullable(int32) | no       | Host-only login-throttle knob                                        |
| `loginIpLongWindowSecs`    | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginIpMaxBanSecs`        | integer, nullable(int64) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_MAX_BAN_SECS` /      |
| `loginIpMaxFailures`       | integer, nullable(int32) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_MAX_FAILURES` /      |
| `loginIpWindowSecs`        | integer, nullable(int64) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_WINDOW_SECS` /       |
| `loginUserLongBaseBanSecs` | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginUserLongMaxBanSecs`  | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginUserLongMaxFailures` | integer, nullable(int32) | no       | Host-only login-throttle knob                                        |
| `loginUserLongWindowSecs`  | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `maxUploadSize`            | integer, nullable(int64) | no       | `None` = don't touch. Integer bytes, at least 1MiB.                  |
| `normalizeUploadFilenames` | boolean, nullable        | no       |                                                                      |
| `port`                     | integer, nullable(int32) | no       | Host-only (`PICASU_PORT` / config `server.port`). Any presence       |
| `readOnlyMode`             | boolean, nullable        | no       |                                                                      |
| `trivialPasswords`         | boolean, nullable        | no       | Host-only (`--trivial-passwords` / `PICASU_TRIVIAL_PASSWORDS` /      |
| `trustProxyForwardedFor`   | boolean, nullable        | no       | Host-only (`PICASU_TRUST_PROXY_FORWARDED_FOR` / config               |
| `uploadFolder`             | string, nullable         | no       | `None` = don't touch; `Some("")` resets to the default ("uploads").  |
| `useClientTimestampInfo`   | boolean, nullable        | no       |                                                                      |
| `validateUploadContent`    | boolean, nullable        | no       |                                                                      |

Example request:

```json
{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "fsNotifyWatcher": true,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}
```

#### Responses

| Status                                                                         | Description                                                                                | Content                                                 |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Config updated                                                                             | [AdminConfigUpdateResponse](#adminconfigupdateresponse) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                                       |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)                   |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                                       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                                       |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                                       |

Example response (200):

```json
{
  "config": {
    "allowRegistration": true,
    "autoRenameUploads": true,
    "fsNotifyWatcher": true,
    "maxUploadSize": 0,
    "normalizeUploadFilenames": true,
    "readOnlyMode": true,
    "uploadFolder": "string",
    "useClientTimestampInfo": true,
    "validateUploadContent": true
  },
  "restartRequired": [
    "string"
  ]
}
```

## index

Filesystem indexing jobs and full rebuild

### GET /get/index/status

**Report the state of the most recently started album-indexing job.**

The body carries the job's state (`idle`, `running`, `completed`, `canceled`
or `failed`), the root it walks, the `scanned` / `matched` / `processed` /
`failed` counters, `startedAt` / `finishedAt` epoch milliseconds and
`cancelRequested`, so an album-index run can be polled until it settles.

Corner cases: before the first run the state is `idle` with zeroed counters
and no timestamps. Only the album-index job writes this status: a new run
overwrites it, and single-image indexing never appears here.

Errors: 401 no valid admin credentials.

Operation ID: `get_album_index_status`

Security: **cookie_jwt**

#### Responses

| Status                                                              | Description                                                                                | Content                               |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Album index status                                                                         | [AlbumIndexStatus](#albumindexstatus) |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |

Example response (200):

```json
{
  "cancelRequested": true,
  "failed": 0,
  "failedPaths": [
    "string"
  ],
  "finishedAt": 0,
  "matched": 0,
  "processed": 0,
  "root": "string",
  "scanned": 0,
  "startedAt": 0,
  "state": "idle"
}
```

### POST /post/index/album

**Index every media file under a directory tree in the background.**

`album` is a directory path relative to `IMAGE_HOME`, where `"/"` selects the
root. The walk is asynchronous: the response returns once the job is accepted,
and progress — the scanned, matched, processed and failed counters plus the
final state — is reported by `GET /get/index/status`.

Corner cases: One album-index job runs at a time, so a request made while
another job is running is a 409. The walk does not stop at a file it cannot
read or decode; it counts the failure and carries on.

Errors: 400 no `imagePath` configured, a path that is missing or not a
directory, or a Picasu internal data directory — 401 missing or invalid
credentials — 405 read-only mode — 409 an index job is already running.

Operation ID: `index_album_handler`

Security: **cookie_jwt**

#### Request Body

Content type: `application/json` · Required: yes

Schema: [IndexAlbumRequest](#indexalbumrequest)

| Property | Type             | Required | Description                                                            |
| -------- | ---------------- | -------- | ---------------------------------------------------------------------- |
| `album`  | string           | yes      |                                                                        |
| `clear`  | boolean          | no       | When true, drop all asset tables (and clear the in-memory tree and the |
| `root`   | string, nullable | no       | Optional scan root selector: `"global"`, `"personal"`, or              |

Example request:

```json
{
  "album": "string",
  "clear": true,
  "root": "string"
}
```

#### Responses

| Status                                                                       | Description                                                                                | Content                               |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [202 Accepted](https://tools.ietf.org/html/rfc7231#section-6.3.3)            | Album indexing started                                                                     | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)         | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)          | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)  | Read-only mode                                                                             | —                                     |
| [409 Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)            | An index job is already running                                                            | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity                                                                       | —                                     |

### POST /post/index/cancel

**Request cancellation of the running album index job.**

Stores a cancel flag that the running walk checks as it goes; the response
returns as soon as the flag is set, while the job itself keeps walking until
it reaches its next directory entry.

Corner cases: Cancellation is cooperative, not immediate. While the walk winds
down the job reports `cancelRequested` with its state still `running`; the
state settles as `canceled` only once the walk has actually stopped.

Errors: 400 malformed request — 401 missing or invalid credentials — 404 no
index job is active.

Operation ID: `cancel_album_index_handler`

Security: **cookie_jwt**

#### Responses

| Status                                                               | Description                                                                                | Content                               |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Album index cancelled                                                                      | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)   | No active index job                                                                        | —                                     |

## serving

Media byte delivery (compressed and original files)

### GET /object/compressed/{file_path}

**Serve the compressed thumbnail or preview of a hashed asset.**

Resolves the requested path under `DATA_HOME/object/compressed` and serves
`.jpg` in a single response or `.mp4` as a range-capable stream pinned to
`video/mp4`.

Corner cases: one image-serving token authorizes exactly one file — its `hash`
claim must equal the id in the last path segment. Any extension other than
`.jpg` or `.mp4`, and a path without an extension, are rejected as invalid
input.

Errors: 400 unsupported or missing file extension — 401 no valid admin or
share credentials, or no image-serving token for this file — 500 the
compressed file could not be opened.

Operation ID: `compressed_file`

Security: **album_id**, **share_id**, **cookie_jwt**, **bearer_token**

#### Parameters

| Name        | In   | Type   | Required | Description                                                                            |
| ----------- | ---- | ------ | -------- | -------------------------------------------------------------------------------------- |
| `file_path` | path | string | yes      | Path of the file below DATA_HOME/object/compressed; the extension must be .jpg or .mp4 |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Compressed file                                                                            | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### GET /object/imported/{file_path}

**Serve the original file from its current location under `imagePath`.**

There is no copy under `DATA_HOME`: `imagePath` holds the single authoritative
copy. The last path segment is `<id>.<ext>`, where `id` is the asset ID, and
the record for that ID names the location the file is streamed from.

Corner cases: resolving is by asset ID alone — there is no hash fallback — and
the image-serving token must both grant original access and name this asset in
its `asset_id` claim.

Errors: 400 the path carries no usable asset id — 401 no valid admin or share
credentials, or no image-serving token granting original access — 404 unknown
asset id — 500 the asset record or the file could not be read.

Operation ID: `imported_file`

Security: **album_id**, **share_id**, **cookie_jwt**, **bearer_token**

#### Parameters

| Name        | In   | Type   | Required | Description                                                            |
| ----------- | ---- | ------ | -------- | ---------------------------------------------------------------------- |
| `file_path` | path | string | yes      | Path of the original below imagePath; the last segment is `<id>.<ext>` |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Imported original file                                                                     | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### GET /object/preview/{file_path}

**Serve the viewer preview of a hashed asset.**

Resolves the requested path under `DATA_HOME/object/preview` and serves the
`.jpg` file in a single response.

Corner cases: one image-serving token authorizes exactly one file — its `hash`
claim must equal the id in the last path segment. Any extension other than
`.jpg`, and a path without an extension, are rejected as invalid input.

Errors: 400 unsupported or missing file extension — 401 no valid admin or
share credentials, or no image-serving token for this file — 500 the preview
could not be opened.

Operation ID: `preview_file`

Security: **album_id**, **share_id**, **cookie_jwt**, **bearer_token**

#### Parameters

| Name        | In   | Type   | Required | Description                                                                 |
| ----------- | ---- | ------ | -------- | --------------------------------------------------------------------------- |
| `file_path` | path | string | yes      | Path of the file below DATA_HOME/object/preview; the extension must be .jpg |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Viewer preview                                                                             | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### GET /object/thumb/{file_path}

**Serve the grid thumbnail of a hashed asset.**

Resolves the requested path under `DATA_HOME/object/thumb` and serves the
`.jpg` file in a single response.

Corner cases: one image-serving token authorizes exactly one file — its `hash`
claim must equal the id in the last path segment. Any extension other than
`.jpg`, and a path without an extension, are rejected as invalid input.

Errors: 400 unsupported or missing file extension — 401 no valid admin or
share credentials, or no image-serving token for this file — 500 the thumbnail
could not be opened.

Operation ID: `thumb_file`

Security: **album_id**, **share_id**, **cookie_jwt**, **bearer_token**

#### Parameters

| Name        | In   | Type   | Required | Description                                                               |
| ----------- | ---- | ------ | -------- | ------------------------------------------------------------------------- |
| `file_path` | path | string | yes      | Path of the file below DATA_HOME/object/thumb; the extension must be .jpg |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Grid thumbnail                                                                             | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

## timeline

Grid/list data: prefetch, rows, scrollbar, tag list, export

### GET /get/get-data

**Serve one page of timeline/list rows for a snapshot timestamp.**

Returns the rows in the half-open index range `[start, end)` of the snapshot
named by `timestamp`. Media rows carry identity and timing fields only, so
tags, EXIF, description and rating come from the single-asset metadata
operation; album rows additionally carry their stored title, cover and counts,
which their tiles render.

Corner cases: `end` is clamped to the snapshot length, and a range that starts
past it answers with an empty array rather than an error. Each row's timestamp
is the snapshot's own sort date, so a media row keeps its EXIF-derived date.

Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
mismatched prefetch token — 500 the snapshot or an asset record could not be
read.

Operation ID: `get_data`

Security: **bearer_token**

#### Parameters

| Name        | In    | Type           | Required | Description                                                        |
| ----------- | ----- | -------------- | -------- | ------------------------------------------------------------------ |
| `timestamp` | query | integer(int64) | yes      | Snapshot to read, identified by the timestamp returned by prefetch |
| `start`     | query | integer        | yes      | First row index of the requested range (inclusive)                 |
| `end`       | query | integer        | yes      | Row index to stop at (exclusive), clamped to the snapshot length   |

#### Responses

| Status                                                                         | Description                                                                                | Content                                                      |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------------------------ |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Data by timestamp range                                                                    | array of [DataBaseTimestampReturn](#databasetimestampreturn) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                                            |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)                        |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                                            |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                                            |

Example response (200):

```json
[
  {
    "abstractData": {},
    "assetId": "string",
    "coverHash": "string",
    "timestamp": 0,
    "token": "string"
  }
]
```

### GET /get/get-export

**Export the whole tree as JSON.**

Applies no album, share or trash filtering. Streams a JSON array of
`{key, value}` entries — one per stored metadata row composed with its
identity record — served as `application/octet-stream`.

Corner cases: the response starts before iteration, so rows whose identity
record is missing or unparsable are skipped silently and the array may be
incomplete; a failure to start iterating answers with an `{"error":…}` body
instead of the array.

Errors: 400 invalid input — 401 no valid admin credentials — 500 the tables
could not be opened.

Operation ID: `get_export`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Export data as JSON                                                                        | —                                     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

### GET /get/get-rows

**Serve the display layout of one batched row of a snapshot.**

`index` addresses a batch of 20 consecutive snapshot entries. The response
reports the batch's `start` / `end` offsets plus each entry's display width
and height and nothing else — no asset data — so a virtualized grid can
reserve space before it fetches the rows themselves.

Corner cases: an `index` beyond the snapshot's last batch is a server-side
fault rather than an empty row, and the last batch of a snapshot shorter than
20 entries is reported with `end` past the snapshot length.

Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
mismatched prefetch token — 500 the snapshot could not be read or the row
index is out of bounds.

Operation ID: `get_rows`

Security: **bearer_token**

#### Parameters

| Name        | In    | Type           | Required | Description                                                        |
| ----------- | ----- | -------------- | -------- | ------------------------------------------------------------------ |
| `index`     | query | integer        | yes      | Batch to lay out, addressing 20 consecutive snapshot entries       |
| `timestamp` | query | integer(int64) | yes      | Snapshot to read, identified by the timestamp returned by prefetch |

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Row data                                                                                   | [Row](#row)                           |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "displayElements": [
    {
      "displayHeight": 0,
      "displayWidth": 0
    }
  ],
  "end": 0,
  "rowIndex": 0,
  "start": 0
}
```

### GET /get/get-scroll-bar

**Serve the scroll bar positions of a snapshot.**

Returns one entry per year/month boundary in snapshot order, each naming the
`index` of the first entry in that bucket, so scroll bar positions map onto
dates without loading any rows.

Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
mismatched prefetch token.

Operation ID: `get_scroll_bar`

Security: **bearer_token**

#### Parameters

| Name        | In    | Type           | Required | Description                                                        |
| ----------- | ----- | -------------- | -------- | ------------------------------------------------------------------ |
| `timestamp` | query | integer(int64) | yes      | Snapshot to read, identified by the timestamp returned by prefetch |

#### Responses

| Status                                                               | Description                                                                                | Content                                  |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ---------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Scroll bar data                                                                            | array of [ScrollBarData](#scrollbardata) |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | —                                        |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody)    |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)   | Not found                                                                                  | —                                        |

Example response (200):

```json
[
  {
    "index": 0,
    "month": 0,
    "year": 0
  }
]
```

### GET /get/get-tags

**List every tag in the tree with the number of assets carrying it.**

Counts every stored tag in the tree together with how many assets carry it, so
the result covers assets outside the snapshot or share a client happens to be
viewing.

Corner cases: the counts are accumulated in parallel, so the order of the
returned list is unspecified and not stable between calls.

Errors: 400 invalid input — 401 missing, invalid or share-role session — 403
no enrolled users — 500 storage failure.

Operation ID: `get_tags`

Security: **cookie_jwt**

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | List of tags                                                                               | array of [TagInfo](#taginfo)          |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
[
  {
    "number": 0,
    "tag": "string"
  }
]
```

### POST /get/prefetch

**Evaluate a list query, snapshot its result, and return the snapshot id.**

The optional JSON filter body selects the assets to include; results are
cached by expression, `locate` and tree version, so an identical query reuses
the snapshot that already exists. The response carries the snapshot
`timestamp`, the row count, the `locateTo` index, a new prefetch bearer token
valid for 300 seconds, and the resolved share when the query ran for one. That
token and timestamp are what the row, data and scroll bar operations require.

Filter body: the optional JSON body is one `Expression` — either a combinator
`{"And": [...]}`, `{"Or": [...]}` or `{"Not": expr}` whose children are
expressions, or a leaf object: `{"Tag": "nature"}` or `{"Tag": true}`,
`{"ExtType": "image"}`, `{"Ext": "jpg"}`, `{"Model": "Apple"}` or
`{"Model": true}`, `{"Make": "Apple"}` or `{"Make": true}`,
`{"Path": "vacation"}`, `{"Album": "<id>"}` or `{"Album": true}`,
`{"RootAlbum": true}`, `{"ParentAlbum": "<id>"}`, `{"Any": "text"}` or
`{"Trashed": true}`. `Tag`, `Model`, `Make` and `Album` take a string to match
or a boolean to test presence; the other leaves take only the shown type.

Corner cases: the filter body is optional, and a body the server cannot parse
is treated as absent and selects the whole tree. For a share the album filter
is combined with the supplied expression, and a share that hides metadata
additionally rewrites the filter so metadata-derived conditions (tag, path,
camera make or model) can never match. `locate` names the asset whose row
index comes back as `locateTo`, which is `null` when that asset is not in the
result. `sharer` scopes the result to albums granted by that sharer (the My
Albums drill-in); a share-role caller cannot use it.

Errors: 400 half-supplied share credentials or an id that is not an album —
401 no valid admin or share credentials — 500 the tree could not be read or
the snapshot could not be stored.

Operation ID: `prefetch`

Security: **album_id**, **share_id**, **cookie_jwt**

#### Parameters

| Name               | In    | Type    | Required | Description                                                           |
| ------------------ | ----- | ------- | -------- | --------------------------------------------------------------------- |
| `locate`           | query | string  | no       | Asset whose row index comes back as locateTo                          |
| `include_personal` | query | boolean | no       | Opt-in flag including the caller's own personal items in the timeline |
| `sharer`           | query | string  | no       | Sharer whose granted albums this query drills into                    |

#### Request Body

Content type: `application/json` · Required: yes

Example request:

```json
null
```

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Prefetch result                                                                            | [PrefetchReturn](#prefetchreturn)     |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | —                                     |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
{
  "prefetch": {
    "dataLength": 0,
    "locateTo": 0,
    "timestamp": 0
  },
  "resolvedShareOpt": {
    "albumId": "string",
    "albumTitle": "string",
    "share": {
      "createdBy": "string",
      "description": "string",
      "exp": 0,
      "password": "string",
      "showDownload": true,
      "showMetadata": true,
      "showUpload": true,
      "url": "string"
    }
  },
  "token": "string"
}
```

## upload

File upload

### POST /post/upload

**Upload a single media file into an album or the upload folder and store
it.**

With a target album the file lands in that album's own directory; without one
it lands in the configured `uploadFolder` below `imagePath`, which becomes its
own top-level album. The file is written to its final location and a 200
response returns the stored name plus the target directory
(`{"files": [...], "dir": ...}`) so the client can poll for exactly what
landed; indexing happens asynchronously in the background, so a row may not be
visible immediately.

Corner cases: Credentials may be admin or share — a share is accepted when it
sets `showUpload`, is unexpired, matches `x-share-password` and names the same
album as `presigned_album_id_opt`. `on_conflict` defaults to `rename`, which
suffixes a collision `-001`, `-002`, …; `skip` discards the file without
writing or indexing it, and any other value is a 400. The single uploaded file
is validated before it is written, so a rejected name, an extension outside
the image or video whitelist, or unidentifiable bytes abort the request with a
400 and leave nothing behind. The stored extension always comes from the
part's `Content-Type` rather than the client filename. Content that passes the
cheap pre-flight checks but is later rejected by the full decode pipeline is
not removed and does not fail the request: it is reported as a failed scan
later. Each request stands alone: any file that is stored is a success, and a
failure applies only to that request.

Errors: 400 unknown `on_conflict`, unsupported or mismatched file type,
rejected filename, missing `imagePath` — 401 missing or invalid session — 405
read-only mode — 500 storage failure.

Operation ID: `upload`

Security: **cookie_jwt**

#### Parameters

| Name                     | In    | Type    | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ------------------------ | ----- | ------- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `presigned_album_id_opt` | query | string  | no       | Target album id (at most 64 bytes); without it files land in the configured upload folder                                                                                                                                                                                                                                                                                                                                    |
| `on_conflict`            | query | string  | no       | Conflict policy for an existing target file: rename (default; suffixes -001, -002, …) or skip; any other value is a 400                                                                                                                                                                                                                                                                                                      |
| `auto_rename`            | query | boolean | no       | When true, uploaded filenames are sanitized automatically: forbidden characters are stripped, reserved Windows names are prefixed, and Unicode NFC normalization is applied; a name that degrades to empty falls back to 'upload', yielding an 'upload-{uuid}.{ext}' final name. When false, any file whose name cannot be kept as-is is rejected with a 400 error. Defaults to the server auto_rename_uploads setting (on). |

#### Request Body

Content type: `multipart/form-data` · Required: yes

#### Responses

| Status                                                                         | Description                                                                                | Content                               |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Upload successful                                                                          | any                                   |
| [400 Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | —                                     |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#unauthorizedbody) |
| [403 Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | —                                     |
| [405 Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | —                                     |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | —                                     |

Example response (200):

```json
null
```

## pages

SPA HTML page routes served from `router/get/get_page.rs`

### GET /

**Serve the SPA shell; the client router opens the timeline.**

Returns `index.html` — the embedded asset in a build with `embed-frontend`,
otherwise `<web_root>/index.html` from the app config — the same shell every
page route returns. The Vue Router root record redirects `/` to `/timeline` in
the browser, so no server-side redirect is issued here.

Operation ID: `redirect_to_photo`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /albums

**Serve the SPA shell for the albums page.**

Returns the shared `index.html` shell for the `albums` client route. The album
list itself comes from the albums API route, which reads the album index, so
this route performs no lookup of its own.

Corner cases: An album URL has a different shape — `/album/<album-id>` — and
is matched by the rank-11 catch-all, which verifies that the album exists
before returning the same shell.

Operation ID: `albums`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /albums/view/{path}

**Serve the SPA shell for an albums view path resolved by the client.**

Returns `index.html` for `/albums/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Corner cases: Every path below `/albums/view/` gets the shell, including one
the client router cannot resolve into an asset id.

Operation ID: `albums_view`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                           |
| ------ | ---- | ------ | -------- | ------------------------------------------------------------------------------------- |
| `path` | path | string | yes      | View path below /albums/view/; served the SPA shell and resolved by the client router |

#### Responses

| Status                                                                       | Description          | Content |
| ---------------------------------------------------------------------------- | -------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | —       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | —       |

### GET /config

**Serve the SPA shell for the configuration page.**

Returns the shared `index.html` shell for the `config` client route. The
configuration the page shows is fetched separately from `/get/config`; this
route returns the shell and no configuration data.

Operation ID: `config`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /favicon.ico

**Serve the favicon.**

Returns `favicon.ico` from the frontend build — the embedded asset in a build
with `embed-frontend`, otherwise `<web_root>/favicon.ico` — with the content
type guessed from the file extension.

Errors: 404 frontend build without the embedded asset — 500 open of
`<web_root>/favicon.ico` failed.

Operation ID: `favicon`

#### Responses

| Status                                                                         | Description    | Content |
| ------------------------------------------------------------------------------ | -------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Favicon file   | —       |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found      | —       |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error | —       |

### GET /login

**Serve the SPA shell where the sign-in page is rendered.**

Returns `index.html`, the shell every page route returns. The `login` client
route renders the password prompt, which posts the entered password to the
authentication API, so this route answers an authenticated session with the
same shell it gives an anonymous one.

Operation ID: `login`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /my-albums

**Serve the SPA shell for the my-albums page.**

Returns the shared `index.html` shell for the `my-albums` client route. The
album list itself comes from the albums API route, which reads the album
index, so this route performs no lookup of its own.

Operation ID: `my_albums`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /my-albums/view/{path}

**Serve the SPA shell for a my-albums view path resolved by the client.**

Returns `index.html` for `/my-albums/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Operation ID: `my_albums_view`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                              |
| ------ | ---- | ------ | -------- | ---------------------------------------------------------------------------------------- |
| `path` | path | string | yes      | View path below /my-albums/view/; served the SPA shell and resolved by the client router |

#### Responses

| Status                                                                       | Description          | Content |
| ---------------------------------------------------------------------------- | -------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | —       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | —       |

### GET /redirect-to-login

**Redirect to the sign-in page.**

Answers 303 See Other with a `Location: /login` header and an empty body. The
client that follows the redirect receives the SPA shell from the sign-in page
route, which renders the password prompt.

Operation ID: `redirect_to_login`

#### Responses

| Status                                                             | Description        | Content |
| ------------------------------------------------------------------ | ------------------ | ------- |
| [303 See Other](https://tools.ietf.org/html/rfc7231#section-6.4.4) | Redirect to /login | —       |

### GET /register

**Serve the SPA shell for the first-admin registration page.**

Returns `index.html` like every other page route. The client boot guard forces
this page on an empty store with `--bootstrap-admin`; without a backend route
here a browser reload on `/register` answers 404 instead of the shell.

Operation ID: `register`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /registerSW.js

**Serve the service worker registration script.**

Returns `registerSW.js` from the frontend build — the embedded asset in a
build with `embed-frontend`, otherwise `<web_root>/registerSW.js` — with the
content type guessed from the `.js` extension. The browser calls it to
register `/serviceWorker.js`.

Errors: 404 frontend build without the embedded asset — 500 open of
`<web_root>/registerSW.js` failed.

Operation ID: `sregister_sw`

#### Responses

| Status                                                                         | Description                        | Content |
| ------------------------------------------------------------------------------ | ---------------------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Service worker registration script | —       |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                          | —       |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                     | —       |

### GET /serviceWorker.js

**Serve the service worker script.**

Returns `serviceWorker.js` from the frontend build — the embedded asset in a
build with `embed-frontend`, otherwise `<web_root>/serviceWorker.js` — with
the content type guessed from the `.js` extension. The script the browser
executes for this origin installs a `fetch` listener.

Errors: 404 frontend build without the embedded asset — 500 open of
`<web_root>/serviceWorker.js` failed.

Operation ID: `service_worker`

#### Responses

| Status                                                                         | Description           | Content |
| ------------------------------------------------------------------------------ | --------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Service worker script | —       |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found             | —       |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error        | —       |

### GET /setting

**Serve the SPA shell for the settings path.**

Returns the same `index.html` as the other page routes, from the embedded
asset or from `<web_root>/index.html`.

Corner cases: The client route table has no `/setting` record, so the shell
loads and the client has no view to render for that path.

Operation ID: `setting`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /share/{path}

**Serve the SPA shell for a share path.**

Returns `index.html` for `/share/<path..>` at any depth. The captured path is
bound and discarded; the client route splits `<albumId>-<shareId>` out of the
URL and resolves the pair through the share API, so the server performs no
lookup.

Corner cases: Every path below `/share/` gets the shell, including one the
client router cannot split into an album and share id.

Operation ID: `share`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                       |
| ------ | ---- | ------ | -------- | --------------------------------------------------------------------------------- |
| `path` | path | string | yes      | Share path below /share/; the client router splits the album and share id from it |

#### Responses

| Status                                                                       | Description          | Content |
| ---------------------------------------------------------------------------- | -------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | —       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | —       |

### GET /tags

**Serve the SPA shell for the tags page.**

Returns the shared `index.html` shell for the `tags` client route. The tag
list the page shows comes from the tags API route, so this route performs no
lookup of its own.

Operation ID: `tags`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /timeline

**Serve the SPA shell for the timeline page.**

Returns `index.html` for the `timeline` client route, the shell every page
route returns. The timeline's rows, albums and scrollbar come from the
separate `/get/...` API routes that read the metadata database, so this route
performs no lookup of its own.

Operation ID: `timeline`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /timeline/view/{path}

**Serve the SPA shell for a timeline view path resolved by the client.**

Returns `index.html` for `/timeline/view/<path..>` at any depth. The captured
path is bound and discarded: the client router resolves the view
(`view/:assetId`) from the URL and then reads the asset through the API
routes, so the server performs no lookup.

Corner cases: Every path below `/timeline/view/` gets the shell, including one
the client router cannot resolve into an asset id.

Operation ID: `timeline_view`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                             |
| ------ | ---- | ------ | -------- | --------------------------------------------------------------------------------------- |
| `path` | path | string | yes      | View path below /timeline/view/; served the SPA shell and resolved by the client router |

#### Responses

| Status                                                                       | Description          | Content |
| ---------------------------------------------------------------------------- | -------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | —       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | —       |

### GET /trashed

**Serve the SPA shell for the trash page.**

Returns the shared `index.html` shell for the `trashed` client route. The
trashed content the page shows is read through the separate API routes, so
this route performs no lookup of its own.

Operation ID: `trashed`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /trashed/view/{path}

**Serve the SPA shell for a trash view path resolved by the client.**

Returns `index.html` for `/trashed/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Corner cases: Every path below `/trashed/view/` gets the shell, including one
the client router cannot resolve into an asset id.

Operation ID: `trashed_view`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                            |
| ------ | ---- | ------ | -------- | -------------------------------------------------------------------------------------- |
| `path` | path | string | yes      | View path below /trashed/view/; served the SPA shell and resolved by the client router |

#### Responses

| Status                                                                       | Description          | Content |
| ---------------------------------------------------------------------------- | -------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | —       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | —       |

### GET /unauthorized

**Bodiless 401 probe for diagnostics.**

Returns the status alone — no body and no `Location` header — so the browser
renders its own error page for it. Nothing navigates here: no route redirects
to this path and it is not a login page; it exists so monitoring and tests can
observe a bare 401.

Corner cases: Every request to this path gets that status; the SPA shell is
never returned here.

Errors: 401 always returned, whatever the request carries.

Operation ID: `unauthorized`

#### Responses

| Status                                                              | Description         | Content |
| ------------------------------------------------------------------- | ------------------- | ------- |
| [401 Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Unauthorized status | —       |

### GET /videos

**Serve the SPA shell for the videos page.**

Returns the shared `index.html` shell for the `videos` client route — the
embedded asset in a build with `embed-frontend`, otherwise
`<web_root>/index.html`. The video list itself comes from the separate API
routes, so this route performs no lookup of its own.

Operation ID: `videos`

#### Responses

| Status                                                      | Description     | Content |
| ----------------------------------------------------------- | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | —       |

### GET /videos/view/{path}

**Serve the SPA shell for a videos view path resolved by the client.**

Returns `index.html` for `/videos/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Corner cases: Every path below `/videos/view/` gets the shell, including one
the client router cannot resolve into an asset id.

Operation ID: `videos_view`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                           |
| ------ | ---- | ------ | -------- | ------------------------------------------------------------------------------------- |
| `path` | path | string | yes      | View path below /videos/view/; served the SPA shell and resolved by the client router |

#### Responses

| Status                                                                       | Description          | Content |
| ---------------------------------------------------------------------------- | -------------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | —       |
| [422 Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | —       |

### GET /{dynamic_album_id}

**Serve the SPA shell for a one-segment album path, 404 for anything else.**

The one-segment matcher returns `index.html` when the captured segment starts
with `album-`; the prefix is the only server-side check and no album record is
read. Any other one-segment top-level path answers 404 with the JSON error
body the shared error type produces.

Corner cases: Multi-segment paths are left to the rank-11 catch-all. Among the
one-segment page and asset routes mounted at the same rank, this matcher comes
first in mount order, so a request for `/videos`, `/favicon.ico`,
`/registerSW.js` or `/serviceWorker.js` is answered here and 404s.

Errors: 404 captured segment does not start with `album-`.

Operation ID: `album_page`

#### Parameters

| Name               | In   | Type   | Required | Description                                             |
| ------------------ | ---- | ------ | -------- | ------------------------------------------------------- |
| `dynamic_album_id` | path | string | yes      | One-segment path served only when it starts with album- |

#### Responses

| Status                                                             | Description     | Content |
| ------------------------------------------------------------------ | --------------- | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)        | SPA page (HTML) | —       |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4) | Not found       | —       |

### GET /{path}

**Serve the SPA shell for unmatched paths, verifying album paths first.**

Returns `index.html` for every path no other route matches. A path starting
with `album/` is checked first: the remainder must be an existing album record
in the metadata database.

Corner cases: Rank 11 puts this route last, so the page routes and the API
routes take precedence over it. Paths under the API and asset prefixes
(`get/`, `post/`, `put/`, `delete/`, `object/`, `assets/`) are refused before
the shell: they are forwarded API misses (e.g. a missing required query
param), not page navigations. The album check covers the `album/` prefix only;
any other multi-segment path gets the shell without a database read.

Errors: 404 path under an API or asset prefix, or `/album/<album-id>` names no
album record — 500 metadata database read, blocking task, or shell file
failure.

Operation ID: `spa_fallback`

#### Parameters

| Name   | In   | Type   | Required | Description                                                                                             |
| ------ | ---- | ------ | -------- | ------------------------------------------------------------------------------------------------------- |
| `path` | path | string | yes      | Remaining unmatched path served with the SPA shell; album/ paths are checked against the database first |

#### Responses

| Status                                                                         | Description                                            | Content |
| ------------------------------------------------------------------------------ | ------------------------------------------------------ | ------- |
| [200 OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | SPA fallback — serves index.html for Vue Router routes | —       |
| [404 Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                              | —       |
| [500 Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                         | —       |

## Schemas

### AdminConfigExportResponse

| Property  | Type                                            | Required | Description |
| --------- | ----------------------------------------------- | -------- | ----------- |
| `config`  | [RuntimeConfigDocument](#runtimeconfigdocument) | yes      |             |
| `scope`   | string                                          | yes      |             |
| `version` | integer(int32)                                  | yes      |             |

### AdminConfigUpdateResponse

| Property          | Type                                            | Required | Description |
| ----------------- | ----------------------------------------------- | -------- | ----------- |
| `config`          | [RuntimeConfigDocument](#runtimeconfigdocument) | yes      |             |
| `restartRequired` | array of string                                 | yes      |             |

### AdminDeleteUserShareRequest

Body for `DELETE /delete/admin/user-shares`: the full user-share key.

| Property    | Type                                  | Required | Description |
| ----------- | ------------------------------------- | -------- | ----------- |
| `recipient` | string                                | yes      |             |
| `sharer`    | string                                | yes      |             |
| `subject`   | [UserShareSubject](#usersharesubject) | yes      |             |

### AlbumIndexState

Type: string — enum: `"idle"`, `"running"`, `"completed"`, `"canceled"`,
`"failed"`

### AlbumIndexStatus

| Property          | Type                                | Required | Description                                                    |
| ----------------- | ----------------------------------- | -------- | -------------------------------------------------------------- |
| `cancelRequested` | boolean                             | yes      |                                                                |
| `failed`          | integer(int64)                      | yes      |                                                                |
| `failedPaths`     | array of string                     | no       | Paths of files that failed to index, capped to a bounded size. |
| `finishedAt`      | integer, nullable(int64)            | no       |                                                                |
| `matched`         | integer(int64)                      | yes      |                                                                |
| `processed`       | integer(int64)                      | yes      |                                                                |
| `root`            | string, nullable                    | no       |                                                                |
| `scanned`         | integer(int64)                      | yes      |                                                                |
| `startedAt`       | integer, nullable(int64)            | no       |                                                                |
| `state`           | [AlbumIndexState](#albumindexstate) | yes      |                                                                |

### AlbumInfo

| Property        | Type             | Required | Description                                                            |
| --------------- | ---------------- | -------- | ---------------------------------------------------------------------- |
| `albumId`       | string           | yes      |                                                                        |
| `albumName`     | string, nullable | no       |                                                                        |
| `dirPath`       | string, nullable | no       |                                                                        |
| `grantedBy`     | string, nullable | no       | Sharer id when this is a foreign personal album kept solely because    |
| `owner`         | string, nullable | no       | Owner user id for personal albums; `None` for global albums.           |
| `parentAlbumId` | string, nullable | no       | Album ID of the direct parent directory album, or `None` for top-level |
| `root`          | string, nullable | no       | Root namespace of the album: `"global"` for the public tree or         |
| `shareList`     | object           | yes      |                                                                        |

### AppConfig

| Property                    | Type             | Required | Description                                                           |
| --------------------------- | ---------------- | -------- | --------------------------------------------------------------------- |
| `address`                   | string           | yes      |                                                                       |
| `allowRegistration`         | boolean          | no       | Allow self-registration via `POST /post/users/register` without an    |
| `authKey`                   | string, nullable | no       |                                                                       |
| `autoRenameUploads`         | boolean          | no       | Sanitize unsafe uploaded filenames automatically (strip forbidden     |
| `bootstrapAdmin`            | boolean          | no       | Enable the online first-admin bootstrap window. While set **and the   |
| `dataHome`                  | string, nullable | no       |                                                                       |
| `fsNotifyWatcher`           | boolean          | no       |                                                                       |
| `imagePath`                 | string, nullable | no       |                                                                       |
| `indexBackstopIntervalSecs` | integer(int64)   | no       | Periodic full-scan backstop interval in seconds. `0` (the default)    |
| `loginIpBaseBanSecs`        | integer(int64)   | no       | See [`Self::login_ip_window_secs`].                                   |
| `loginIpLongBaseBanSecs`    | integer(int64)   | no       | See [`Self::login_ip_long_window_secs`].                              |
| `loginIpLongMaxBanSecs`     | integer(int64)   | no       | See [`Self::login_ip_long_window_secs`].                              |
| `loginIpLongMaxFailures`    | integer(int32)   | no       | See [`Self::login_ip_long_window_secs`].                              |
| `loginIpLongWindowSecs`     | integer(int64)   | no       | Login throttle IP-long daily bucket: paced spraying ceiling across    |
| `loginIpMaxBanSecs`         | integer(int64)   | no       | See [`Self::login_ip_window_secs`].                                   |
| `loginIpMaxFailures`        | integer(int32)   | no       | See [`Self::login_ip_window_secs`].                                   |
| `loginIpWindowSecs`         | integer(int64)   | no       | Login throttle IP-short burst bucket: `login_ip_max_failures`         |
| `loginUserLongBaseBanSecs`  | integer(int64)   | no       | See [`Self::login_user_long_window_secs`].                            |
| `loginUserLongMaxBanSecs`   | integer(int64)   | no       | See [`Self::login_user_long_window_secs`].                            |
| `loginUserLongMaxFailures`  | integer(int32)   | no       | See [`Self::login_user_long_window_secs`].                            |
| `loginUserLongWindowSecs`   | integer(int64)   | no       | Login throttle user-long daily bucket: per-account ceiling catching   |
| `maxUploadSize`             | integer(int64)   | no       |                                                                       |
| `normalizeUploadFilenames`  | boolean          | no       | NFC-normalize uploaded filenames so macOS NFD names collapse onto     |
| `port`                      | integer(int32)   | yes      |                                                                       |
| `readOnlyMode`              | boolean          | yes      |                                                                       |
| `trivialPasswords`          | boolean          | no       | Disable the default password-strength checks (length floor/ceiling,   |
| `trustProxyForwardedFor`    | boolean          | no       | Trust the `X-Forwarded-For` header when keying the login throttle     |
| `uploadFolder`              | string           | no       |                                                                       |
| `useClientTimestampInfo`    | boolean          | no       | Trust the `lastModified` the upload client sends with each file. When |
| `usersHome`                 | string, nullable | no       |                                                                       |
| `validateUploadContent`     | boolean          | no       | Cross-check uploaded content against the type its declared            |

### AssignAlbumData

Request body for `PUT /put/assign_album`. Strict: unknown fields (including

| Property     | Type                      | Required | Description                                                       |
| ------------ | ------------------------- | -------- | ----------------------------------------------------------------- |
| `albumId`    | string                    | yes      | Destination album ID; must be a filesystem-backed directory album |
| `assetId`    | string                    | yes      | Path-primary asset ID. The handler resolves the record and its    |
| `onConflict` | [OnConflict](#onconflict) | yes      |                                                                   |

### AssignOutcome

The concrete result of a successful assign: `moved`, `renamedFrom` (an

Type: string — enum: `"moved"`, `"renamedFrom"`, `"skipped"`

### AssignResult

Outcome of an `assign_album` call, reported to the caller so the UI is never

| Property  | Type                            | Required | Description |
| --------- | ------------------------------- | -------- | ----------- |
| `outcome` | [AssignOutcome](#assignoutcome) | yes      |             |

### AuthKeyResetResponse

Result of rotating the JWT signing key. Always true after a successful

| Property     | Type    | Required | Description |
| ------------ | ------- | -------- | ----------- |
| `hasAuthKey` | boolean | yes      |             |

### BootstrapRequest

Body for `POST /post/users/bootstrap`. There is deliberately no `admin`

| Property   | Type   | Required | Description |
| ---------- | ------ | -------- | ----------- |
| `password` | string | yes      |             |
| `userId`   | string | yes      |             |

### CaptchaInfo

Captcha challenge descriptor, reserved for future brute-force throttling.

Type: object

### ConfigFieldEntry

One annotated configuration field as returned by `GET /get/admin/config`.

| Property          | Type    | Required | Description                                                              |
| ----------------- | ------- | -------- | ------------------------------------------------------------------------ |
| `name`            | string  | yes      |                                                                          |
| `requiresRestart` | boolean | yes      |                                                                          |
| `source`          | string  | yes      |                                                                          |
| `tier`            | string  | yes      |                                                                          |
| `value`           | any     | yes      | The live value: scalars for every tier — the schema must not pin a type. |
| `writable`        | boolean | yes      |                                                                          |

### ConfigResponse

| Property                   | Type           | Required | Description                                                 |
| -------------------------- | -------------- | -------- | ----------------------------------------------------------- |
| `autoRenameUploads`        | boolean        | yes      |                                                             |
| `fsNotifyWatcher`          | boolean        | yes      |                                                             |
| `maxUploadSize`            | integer(int64) | yes      |                                                             |
| `normalizeUploadFilenames` | boolean        | yes      |                                                             |
| `personalAlbumsEnabled`    | boolean        | yes      | Whether per-user personal areas are enabled on this server. |
| `readOnlyMode`             | boolean        | yes      |                                                             |
| `uploadFolder`             | string         | yes      |                                                             |
| `useClientTimestampInfo`   | boolean        | yes      |                                                             |
| `validateUploadContent`    | boolean        | yes      |                                                             |

### CreateDirAlbumData

| Property        | Type   | Required | Description                                                   |
| --------------- | ------ | -------- | ------------------------------------------------------------- |
| `name`          | string | yes      | A single path segment: no separator and no control character. |
| `parentAlbumId` | string | yes      |                                                               |

### CreateInviteRequest

Body for `POST /post/invites`.

| Property         | Type             | Required | Description                                                     |
| ---------------- | ---------------- | -------- | --------------------------------------------------------------- |
| `expiresInHours` | integer(int64)   | yes      | Lifetime of the invite in hours, required: `0` means the invite |
| `username`       | string, nullable | no       | Optional user id the invite is bound to. Trimmed; empty or      |

### CreateInviteResponse

Response for `POST /post/invites`.

| Property | Type                      | Required | Description                                                      |
| -------- | ------------------------- | -------- | ---------------------------------------------------------------- |
| `invite` | [InviteView](#inviteview) | yes      | The stored invite as it appears in listings (no token material). |
| `token`  | string                    | yes      | Plaintext invite token — returned exactly once and never stored; |

### CreateShare

| Property       | Type             | Required | Description |
| -------------- | ---------------- | -------- | ----------- |
| `albumId`      | string           | yes      |             |
| `description`  | string           | yes      |             |
| `exp`          | integer(int64)   | yes      |             |
| `password`     | string, nullable | no       |             |
| `showDownload` | boolean          | yes      |             |
| `showMetadata` | boolean          | yes      |             |
| `showUpload`   | boolean          | yes      |             |

### CreateShareResponse

Response payload for `POST /post/create_share`: the freshly minted bearer

| Property      | Type   | Required | Description |
| ------------- | ------ | -------- | ----------- |
| `fingerprint` | string | yes      |             |
| `link`        | string | yes      |             |

### CreateUserShareRequest

Body for `POST /post/user-shares`. There is deliberately no `sharer`

| Property    | Type                                  | Required | Description |
| ----------- | ------------------------------------- | -------- | ----------- |
| `recipient` | string                                | yes      |             |
| `subject`   | [UserShareSubject](#usersharesubject) | yes      |             |

### DataBaseTimestampReturn

| Property       | Type             | Required | Description                                                     |
| -------------- | ---------------- | -------- | --------------------------------------------------------------- |
| `abstractData` | object           | yes      |                                                                 |
| `assetId`      | string           | yes      | Path-primary asset ID.                                          |
| `coverHash`    | string, nullable | no       | For albums: the cover image's content hash (used for compressed |
| `timestamp`    | integer(int64)   | yes      |                                                                 |
| `token`        | string           | yes      |                                                                 |

### DeleteList

| Property    | Type            | Required | Description                                                          |
| ----------- | --------------- | -------- | -------------------------------------------------------------------- |
| `assetIds`  | array of string | yes      | Asset IDs to delete. Each asset is resolved via `ASSET_BY_ID` by its |
| `timestamp` | integer(int64)  | yes      |                                                                      |

### DeleteShare

| Property  | Type   | Required | Description |
| --------- | ------ | -------- | ----------- |
| `albumId` | string | yes      |             |
| `shareId` | string | yes      |             |

### DisplayElement

| Property        | Type           | Required | Description |
| --------------- | -------------- | -------- | ----------- |
| `displayHeight` | integer(int32) | yes      |             |
| `displayWidth`  | integer(int32) | yes      |             |

### EditFlagsData

| Property     | Type              | Required | Description |
| ------------ | ----------------- | -------- | ----------- |
| `indexArray` | array of integer  | yes      |             |
| `isTrashed`  | boolean, nullable | no       |             |
| `timestamp`  | integer(int64)    | yes      |             |

### EditRatingData

| Property     | Type                     | Required | Description                        |
| ------------ | ------------------------ | -------- | ---------------------------------- |
| `indexArray` | array of integer         | yes      |                                    |
| `rating`     | integer, nullable(int32) | no       | Rating value 0–5, or null to clear |
| `timestamp`  | integer(int64)           | yes      |                                    |

### EditShare

| Property  | Type            | Required | Description |
| --------- | --------------- | -------- | ----------- |
| `albumId` | string          | yes      |             |
| `share`   | [Share](#share) | yes      |             |

### EditTagsData

| Property          | Type             | Required | Description |
| ----------------- | ---------------- | -------- | ----------- |
| `addTagsArray`    | array of string  | yes      |             |
| `indexArray`      | array of integer | yes      |             |
| `removeTagsArray` | array of string  | yes      |             |
| `timestamp`       | integer(int64)   | yes      |             |

### FsCompletion

| Property     | Type            | Required | Description |
| ------------ | --------------- | -------- | ----------- |
| `children`   | array of string | yes      |             |
| `is_default` | boolean         | yes      |             |
| `roots`      | array of string | yes      |             |

### IndexAlbumRequest

| Property | Type             | Required | Description                                                            |
| -------- | ---------------- | -------- | ---------------------------------------------------------------------- |
| `album`  | string           | yes      |                                                                        |
| `clear`  | boolean          | no       | When true, drop all asset tables (and clear the in-memory tree and the |
| `root`   | string, nullable | no       | Optional scan root selector: `"global"`, `"personal"`, or              |

### InviteLimits

Invite creation limits for the admin console.

| Property         | Type           | Required | Description                                                       |
| ---------------- | -------------- | -------- | ----------------------------------------------------------------- |
| `maxExpiryHours` | integer(int64) | yes      | Longest `expiresInHours` `POST /post/invites` accepts (one year). |

### InviteView

Listing view of an invite: the stored metadata plus the row id (the

| Property    | Type                     | Required | Description                                                      |
| ----------- | ------------------------ | -------- | ---------------------------------------------------------------- |
| `createdBy` | string                   | yes      |                                                                  |
| `expiresAt` | integer, nullable(int64) | no       |                                                                  |
| `id`        | string                   | yes      | Row id — blake3 hash hex of the token; identifies the invite for |
| `prefix`    | string                   | yes      |                                                                  |
| `usedBy`    | string, nullable         | no       |                                                                  |
| `username`  | string, nullable         | no       |                                                                  |

### LoginRequest

Request body for `POST /post/users/authenticate`: a user login object. There
is

| Property   | Type   | Required | Description |
| ---------- | ------ | -------- | ----------- |
| `password` | string | yes      |             |
| `userId`   | string | yes      |             |

### OnConflict

Filename-collision strategy for moves and uploads: `skip` leaves an

Type: string — enum: `"skip"`, `"rename"`

### PartialUpdateConfigRequest

| Property                   | Type                     | Required | Description                                                          |
| -------------------------- | ------------------------ | -------- | -------------------------------------------------------------------- |
| `address`                  | string, nullable         | no       | Host-only (`PICASU_ADDRESS` / config `server.address`). Any presence |
| `allowRegistration`        | boolean, nullable        | no       | Runtime: `None` = don't touch.                                       |
| `authKey`                  | string, nullable         | no       | Managed, never set: the signing key lives in the owner-only secrets  |
| `autoRenameUploads`        | boolean, nullable        | no       |                                                                      |
| `bootstrapAdmin`           | boolean, nullable        | no       | Host-only (`--bootstrap-admin` / `PICASU_BOOTSTRAP_ADMIN` / config   |
| `fsNotifyWatcher`          | boolean, nullable        | no       |                                                                      |
| `loginIpBaseBanSecs`       | integer, nullable(int64) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_BASE_BAN_SECS` /     |
| `loginIpLongBaseBanSecs`   | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginIpLongMaxBanSecs`    | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginIpLongMaxFailures`   | integer, nullable(int32) | no       | Host-only login-throttle knob                                        |
| `loginIpLongWindowSecs`    | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginIpMaxBanSecs`        | integer, nullable(int64) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_MAX_BAN_SECS` /      |
| `loginIpMaxFailures`       | integer, nullable(int32) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_MAX_FAILURES` /      |
| `loginIpWindowSecs`        | integer, nullable(int64) | no       | Host-only login-throttle knob (`PICASU_LOGIN_IP_WINDOW_SECS` /       |
| `loginUserLongBaseBanSecs` | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginUserLongMaxBanSecs`  | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `loginUserLongMaxFailures` | integer, nullable(int32) | no       | Host-only login-throttle knob                                        |
| `loginUserLongWindowSecs`  | integer, nullable(int64) | no       | Host-only login-throttle knob                                        |
| `maxUploadSize`            | integer, nullable(int64) | no       | `None` = don't touch. Integer bytes, at least 1MiB.                  |
| `normalizeUploadFilenames` | boolean, nullable        | no       |                                                                      |
| `port`                     | integer, nullable(int32) | no       | Host-only (`PICASU_PORT` / config `server.port`). Any presence       |
| `readOnlyMode`             | boolean, nullable        | no       |                                                                      |
| `trivialPasswords`         | boolean, nullable        | no       | Host-only (`--trivial-passwords` / `PICASU_TRIVIAL_PASSWORDS` /      |
| `trustProxyForwardedFor`   | boolean, nullable        | no       | Host-only (`PICASU_TRUST_PROXY_FORWARDED_FOR` / config               |
| `uploadFolder`             | string, nullable         | no       | `None` = don't touch; `Some("")` resets to the default ("uploads").  |
| `useClientTimestampInfo`   | boolean, nullable        | no       |                                                                      |
| `validateUploadContent`    | boolean, nullable        | no       |                                                                      |

### Prefetch

| Property     | Type              | Required | Description |
| ------------ | ----------------- | -------- | ----------- |
| `dataLength` | integer           | yes      |             |
| `locateTo`   | integer, nullable | no       |             |
| `timestamp`  | integer(int64)    | yes      |             |

### PrefetchReturn

| Property           | Type                                            | Required | Description |
| ------------------ | ----------------------------------------------- | -------- | ----------- |
| `prefetch`         | [Prefetch](#prefetch)                           | yes      |             |
| `resolvedShareOpt` | one of: [ResolvedShare](#resolvedshare) \| null | no       |             |
| `token`            | string                                          | yes      |             |

### RegisterRequest

Body for `POST /post/users/register`. There is deliberately no `admin`

| Property   | Type             | Required | Description                                                        |
| ---------- | ---------------- | -------- | ------------------------------------------------------------------ |
| `invite`   | string, nullable | no       | Single-use invite token. Required while `allowRegistration` is off |
| `password` | string           | yes      |                                                                    |
| `userId`   | string           | yes      |                                                                    |

### RenewHashToken

| Property           | Type   | Required | Description |
| ------------------ | ------ | -------- | ----------- |
| `expiredHashToken` | string | yes      |             |

### RenewHashTokenReturn

| Property | Type   | Required | Description |
| -------- | ------ | -------- | ----------- |
| `token`  | string | yes      |             |

### RenewTimestampToken

| Property | Type   | Required | Description |
| -------- | ------ | -------- | ----------- |
| `token`  | string | yes      |             |

### RenewTimestampTokenReturn

| Property | Type   | Required | Description |
| -------- | ------ | -------- | ----------- |
| `token`  | string | yes      |             |

### ResolvedShare

| Property     | Type             | Required | Description |
| ------------ | ---------------- | -------- | ----------- |
| `albumId`    | string           | yes      |             |
| `albumTitle` | string, nullable | no       |             |
| `share`      | [Share](#share)  | yes      |             |

### RevokeUserShareRequest

Body for `DELETE /delete/user-shares`: the recipient and subject of the

| Property    | Type                                  | Required | Description |
| ----------- | ------------------------------------- | -------- | ----------- |
| `recipient` | string                                | yes      |             |
| `subject`   | [UserShareSubject](#usersharesubject) | yes      |             |

### RotateImageRequest

| Property  | Type   | Required | Description                     |
| --------- | ------ | -------- | ------------------------------- |
| `assetId` | string | yes      | Asset ID of the image to rotate |

### Row

| Property          | Type                                       | Required | Description |
| ----------------- | ------------------------------------------ | -------- | ----------- |
| `displayElements` | array of [DisplayElement](#displayelement) | yes      |             |
| `end`             | integer                                    | yes      |             |
| `rowIndex`        | integer                                    | yes      |             |
| `start`           | integer                                    | yes      |             |

### RuntimeConfigDocument

The runtime-tier subset of the configuration, shared by the admin PUT

| Property                   | Type           | Required | Description |
| -------------------------- | -------------- | -------- | ----------- |
| `allowRegistration`        | boolean        | yes      |             |
| `autoRenameUploads`        | boolean        | yes      |             |
| `fsNotifyWatcher`          | boolean        | yes      |             |
| `maxUploadSize`            | integer(int64) | yes      |             |
| `normalizeUploadFilenames` | boolean        | yes      |             |
| `readOnlyMode`             | boolean        | yes      |             |
| `uploadFolder`             | string         | yes      |             |
| `useClientTimestampInfo`   | boolean        | yes      |             |
| `validateUploadContent`    | boolean        | yes      |             |

### ScrollBarData

| Property | Type    | Required | Description |
| -------- | ------- | -------- | ----------- |
| `index`  | integer | yes      |             |
| `month`  | integer | yes      |             |
| `year`   | integer | yes      |             |

### SelfProfileResponse

Single self resource returned by `GET /get/self/profile`.

| Property   | Type                                        | Required | Description |
| ---------- | ------------------------------------------- | -------- | ----------- |
| `settings` | [SelfProfileSettings](#selfprofilesettings) | yes      |             |
| `user`     | [SelfProfileUser](#selfprofileuser)         | yes      |             |

### SelfProfileSettings

Reserved sub-object for future roaming preferences. Empty today: theme and

Type: object

### SelfProfileUser

The identity half of a self profile: read-only attributes owned by the

| Property | Type             | Required | Description |
| -------- | ---------------- | -------- | ----------- |
| `admin`  | boolean          | yes      |             |
| `home`   | string, nullable | no       |             |
| `userId` | string           | yes      |             |

### ServerInfo

Anonymous enrollment state for boot routing.

| Property         | Type                                        | Required | Description |
| ---------------- | ------------------------------------------- | -------- | ----------- |
| `captcha`        | one of: [CaptchaInfo](#captchainfo) \| null | no       |             |
| `enrolled`       | boolean                                     | yes      |             |
| `enrollmentOpen` | boolean                                     | yes      |             |

### SetAlbumCover

Payload for updating a specific album's cover image.

| Property       | Type   | Required | Description                                  |
| -------------- | ------ | -------- | -------------------------------------------- |
| `albumId`      | string | yes      |                                              |
| `coverAssetId` | string | yes      | The `asset_id` of the image to set as cover. |

### SetAlbumTitle

Payload for renaming an album.

| Property  | Type             | Required | Description |
| --------- | ---------------- | -------- | ----------- |
| `albumId` | string           | yes      |             |
| `title`   | string, nullable | no       |             |

### SetUserAdminRequest

Body for `PUT /put/users/admin`.

| Property | Type    | Required | Description |
| -------- | ------- | -------- | ----------- |
| `admin`  | boolean | yes      |             |
| `userId` | string  | yes      |             |

### SetUserDefinedDescription

| Property      | Type             | Required | Description |
| ------------- | ---------------- | -------- | ----------- |
| `description` | string, nullable | no       |             |
| `index`       | integer          | yes      |             |
| `timestamp`   | integer(int64)   | yes      |             |

### SetUserDisabledRequest

Body for `PUT /put/users/disabled`.

| Property   | Type    | Required | Description |
| ---------- | ------- | -------- | ----------- |
| `disabled` | boolean | yes      |             |
| `userId`   | string  | yes      |             |

### SetUserPasswordRequest

Body for `PUT /put/users/password`.

| Property      | Type             | Required | Description |
| ------------- | ---------------- | -------- | ----------- |
| `newPassword` | string           | yes      |             |
| `oldPassword` | string, nullable | no       |             |
| `userId`      | string           | yes      |             |

### SetUserSharingRequest

Body for `PUT /put/users/sharing`.

| Property  | Type    | Required | Description |
| --------- | ------- | -------- | ----------- |
| `enabled` | boolean | yes      |             |
| `userId`  | string  | yes      |             |

### Share

| Property       | Type             | Required | Description                                                          |
| -------------- | ---------------- | -------- | -------------------------------------------------------------------- |
| `createdBy`    | string           | no       | User id that created the share. Server-assigned on create and        |
| `description`  | string           | yes      |                                                                      |
| `exp`          | integer(int64)   | yes      |                                                                      |
| `password`     | string, nullable | no       | Share password: an argon2id PHC string for passwords set through the |
| `showDownload` | boolean          | yes      |                                                                      |
| `showMetadata` | boolean          | yes      |                                                                      |
| `showUpload`   | boolean          | yes      |                                                                      |
| `url`          | string           | yes      |                                                                      |

### ShareInfo

One album's share entry as served to clients: the policy plus presence of

| Property         | Type           | Required | Description                                                        |
| ---------------- | -------------- | -------- | ------------------------------------------------------------------ |
| `description`    | string         | yes      |                                                                    |
| `exp`            | integer(int64) | yes      |                                                                    |
| `hasPassword`    | boolean        | yes      | Whether a share password is configured; the stored secret never    |
| `keyFingerprint` | string         | yes      | Non-secret handle for the share (blake3 of the bearer token, first |
| `showDownload`   | boolean        | yes      |                                                                    |
| `showMetadata`   | boolean        | yes      |                                                                    |
| `showUpload`     | boolean        | yes      |                                                                    |

### ShareTokenReturn

| Property | Type   | Required | Description |
| -------- | ------ | -------- | ----------- |
| `token`  | string | yes      |             |

### TagInfo

| Property | Type    | Required | Description |
| -------- | ------- | -------- | ----------- |
| `number` | integer | yes      |             |
| `tag`    | string  | yes      |             |

### UnauthorizedBody

The JSON body of the shared `401 Unauthorized` response.

| Property  | Type            | Required | Description                                                     |
| --------- | --------------- | -------- | --------------------------------------------------------------- |
| `context` | array of string | yes      | Empty on framework rejections; handler context otherwise.       |
| `kind`    | string          | yes      | The error kind, always `"Auth"` on a 401.                       |
| `message` | string          | yes      | The fixed `"Unauthorized"` string for framework rejections; the |

### UserListEntry

One entry of `GET /get/users`. An admin caller receives the full record;

| Property        | Type    | Required | Description |
| --------------- | ------- | -------- | ----------- |
| `admin`         | boolean | no       |             |
| `disabled`      | boolean | no       |             |
| `sharesEnabled` | boolean | no       |             |
| `userId`        | string  | yes      |             |

### UserShare

A durable read permission from `sharer` to `recipient`.

| Property     | Type                                        | Required | Description |
| ------------ | ------------------------------------------- | -------- | ----------- |
| `permission` | [UserSharePermission](#usersharepermission) | yes      |             |
| `recipient`  | string                                      | yes      |             |
| `sharer`     | string                                      | yes      |             |
| `subject`    | [UserShareSubject](#usersharesubject)       | yes      |             |

### UserSharePermission

Access a user share conveys. V1 has exactly one value; a stored write

Type: string — enum: `"read"`

### UserShareSubject

What a user share covers. `Album` carries the stable dir-album id, never a

Type: one of: object | object

### UserSummary

Summary of a user record. Password hashes are never exported.

| Property        | Type    | Required | Description |
| --------------- | ------- | -------- | ----------- |
| `admin`         | boolean | yes      |             |
| `disabled`      | boolean | no       |             |
| `sharesEnabled` | boolean | no       |             |
| `userId`        | string  | yes      |             |

---

_Generated by
[oas-to-markdown](https://www.npmjs.com/package/oas-to-markdown)._
