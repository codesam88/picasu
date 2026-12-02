# Configuration Guide

Picasu uses `config.toml` for application configuration. The config file
location is determined at startup by the `PICASU_CONFIG_HOME` environment
variable or the platform default (see [Storage
locations](#storage-locations)).

If `config.toml` does not exist, it is automatically created with defaults
when the application starts for the first time.

## Configuration File

```toml
[server]
address = "0.0.0.0"
port = 5673
max_upload_size = "100MiB"

[gallery]
data_home = "/home/user/.local/share/picasu"
image_home = "/home/user/.local/share/picasu/images"
upload_folder = "uploads"
read_only_mode = false

[secrets]
# password, auth_key only present if configured
```

### `[server]` section

Server-level settings including web server and upload limits.

| Key                             | Type    | Default   | Description                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------------------- | ------- | --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `address`                       | string  | `0.0.0.0` | IP address the server binds to.                                                                                                                                                                                                                                                                                                                                                  |
| `port`                          | number  | `5673`    | Port the server listens on.                                                                                                                                                                                                                                                                                                                                                      |
| `max_upload_size`               | string  | `100MiB`  | Maximum size for a single file upload. Accepts `1GiB`, `500MiB`, etc. Sets both Rocket `file` and `data-form` limits.                                                                                                                                                                                                                                                            |
| `trust_proxy_forwarded_for`     | boolean | `false`   | Trust the leftmost `X-Forwarded-For` entry as the client IP (for login throttling + failure logs). Leave off on direct LAN deploys — the header is spoofable. Turn on behind a TLS-terminating reverse proxy that sets it. When off/unparseable, the socket address is used (`unknown` when absent). IPv6 addresses key by /64 prefix (privacy extensions rotate interface IDs). |
| `login_ip_window_secs`          | number  | `600`     | Sliding window (seconds, 10 min) for the IP-short burst bucket.                                                                                                                                                                                                                                                                                                                  |
| `login_ip_max_failures`         | number  | `3`       | Failed logins per `login_ip_window_secs` from one IP before the IP-short ban starts (i.e. the 4th failure bans).                                                                                                                                                                                                                                                                 |
| `login_ip_base_ban_secs`        | number  | `10`      | First IP-short ban (seconds); doubles per two further failures up to `login_ip_max_ban_secs`.                                                                                                                                                                                                                                                                                    |
| `login_ip_max_ban_secs`         | number  | `28800`   | IP-short ban cap (seconds, 8h).                                                                                                                                                                                                                                                                                                                                                  |
| `login_ip_long_window_secs`     | number  | `86400`   | Sliding window (seconds, 24h) for the IP-long daily bucket.                                                                                                                                                                                                                                                                                                                      |
| `login_ip_long_max_failures`    | number  | `16`      | Failed logins per `login_ip_long_window_secs` from one IP before the IP-long ban starts (i.e. the 17th failure bans).                                                                                                                                                                                                                                                            |
| `login_ip_long_base_ban_secs`   | number  | `1800`    | First IP-long ban (seconds, 30 min); doubles per two further failures up to `login_ip_long_max_ban_secs`.                                                                                                                                                                                                                                                                        |
| `login_ip_long_max_ban_secs`    | number  | `28800`   | IP-long ban cap (seconds, 8h).                                                                                                                                                                                                                                                                                                                                                   |
| `login_user_long_window_secs`   | number  | `86400`   | Sliding window (seconds, 24h) for the user-long daily bucket.                                                                                                                                                                                                                                                                                                                    |
| `login_user_long_max_failures`  | number  | `18`      | Failed logins per `login_user_long_window_secs` for one claimed username before the user-long ban starts (i.e. the 19th failure bans), whether or not the account exists.                                                                                                                                                                                                        |
| `login_user_long_base_ban_secs` | number  | `1800`    | First user-long ban (seconds, 30 min); doubles per two further failures up to `login_user_long_max_ban_secs`.                                                                                                                                                                                                                                                                    |
| `login_user_long_max_ban_secs`  | number  | `7200`    | User-long ban cap (seconds, 2h).                                                                                                                                                                                                                                                                                                                                                 |

#### Login throttling

`POST /post/users/authenticate` checks three buckets before verifying the
password (throttled requests skip the KDF and answer `429` with a
`Retry-After` header: the max remaining ban across all three). Two evaluated
over-threshold failures share each ban generation (both ban), with
`ban(n) = min(base · 2^n, cap)`; a successful login drops the username entry
and clears the IP burst bucket, while the IP-long history is kept so one login
cannot wipe a shared address's daily budget. The per-user throttling is
implemented on claimed usernames, regardless whether or not the account
exists. This prevents information leakage and further helps to slow down
blind/spraying attacks.

Default throttling configuration:

- IP-short: 3 attempts in 10min, iterative 2^n * 10s ban, capped at 8h
- IP-long: 16 attempts in 24h, iterative 2^n * 30min ban, capped at 8h
- User: 18 attempts in 24h, iterative 2^n * 30min ban, capped at 2h

Effect and purpose:

- IP-short causes initial small delays: seconds-long bans that graduate before
  the 30-minute hammer, softening the blow for legitimate owners (a 4th
  mistype costs 10s, not 30min)
- IP-long puts a strong throttle on longer-term campaigns based out of few IP
  addresses. 8h maximum ban time, maximum 16 attempts/day for paced attack
- User-long is last resort against longer-term botnet attacks. A distributed
  attack using many IPs will bypass the IP thresholds and run into this limit
  for individual probed accounts. The policy has slightly higher initial
  trigger so that any IP-based filter will trigger first. Additionally, the
  maximum ban time has a lower cap so that legitimate users will be able to
  login again soon after a sustained attack (2h max ban time).
- Entries are evicted once past both the ban snapshot and last-seen + longest
  window (24h); reaped opportunistically during login (at most once per 60s),
  with per-map caps as backstop.
- Behind a reverse proxy, enable `trust_proxy_forwarded_for`: otherwise every
  client shares the proxy's socket address in a single IP bucket, and a few
  failures can throttle all users at once.

### `[gallery]` section

Gallery application settings.

| Key                            | Type           | Default                    | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ------------------------------ | -------------- | -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `data_home`                    | string \| null | _resolved at first launch_ | Absolute path holding `db/`, `object/`, etc. Set automatically from `PICASU_DATA_HOME` or platform default. Stored so the runtime path is consistent regardless of env var changes.                                                                                                                                                                                                                                                                                            |
| `image_home`                   | string \| null | _resolved at first launch_ | Single root directory the backend watches for new or changed media files. Set from `PICASU_IMAGE_HOME` or defaults to `<data_home>/images`. Read-only from the frontend — configure via env var or edit `config.toml` directly.                                                                                                                                                                                                                                                |
| `users_home`                   | string \| null | _resolved at first launch_ | Root directory holding per-user personal album trees. Defaults to `<data_home>/users` on first launch and is backfilled for existing configs. Set from `PICASU_USERS_HOME`. Read-only from the frontend — configure via env var or edit `config.toml` directly. Host-only. The two roots (`image_home` and `users_home`) must not equal or nest in either direction; boot rejects a bad combination.                                                                           |
| `upload_folder`                | string         | `uploads`                  | Upload destination for uploads with no target album. Untagged values are relative to `image_home` (legacy, treated as the shared root). Tagged values select the root and relative path: `global/<relpath>` (shared root) or `personal/<segment>/<relpath>` (that user's personal root); a trailing slash (`global/`, `personal/<segment>/`) selects the root itself. Never a resolved absolute path, so `image_home`/`users_home` can move with only `config.toml` + restart. |
| `read_only_mode`               | boolean        | `false`                    | If `true`, the gallery runs in read-only mode — uploads, edits, and deletions are disabled.                                                                                                                                                                                                                                                                                                                                                                                    |
| `index_backstop_interval_secs` | integer        | `0`                        | Periodic full-scan backstop interval in seconds. `0` (default) disables the backstop; the loop is started at boot and reads this value once (host-only, restart required).                                                                                                                                                                                                                                                                                                     |

### `[secrets]` section

Holds no live keys: the signing key moved to the owner-only secrets file
below. A legacy `auth_key` left in an old file is ignored, never read back; a
legacy `password` is ignored (the boot path warns).

> `[secrets] password` was removed: there is no password field anymore,
> nothing reads it, and it is never written back. Old files containing it
> still parse — the key is ignored (the boot path warns). Passwords now live
> per-user in the password store; use `PUT /put/users/password`
> (`{userId, oldPassword, newPassword}` for a self-change, `{userId,
newPassword}` for an admin reset of another user).

> **`data_home`** and **`image_home`** are resolved on first launch from
> environment variables or defaults and written to `config.toml`. On
> subsequent launches, `PICASU_DATA_HOME` and `PICASU_IMAGE_HOME` env vars
> still override the stored value (they are checked every startup).

### Backfilling pre-existing files

The filesystem watcher only reacts to _future_ create/modify events — it does
not scan files already sitting under `image_home` when the app starts. After
setting `image_home`, use **Scan Now** in the web UI to index what's already
there. Scan Now re-walks the tree and indexes every media file it finds —
identity is by path, and a content hash is computed per file only for
duplicate grouping. Safe to re-run routinely.

### Personal areas (`users_home`)

Fresh installs resolve `users_home` to `<data_home>/users` on first launch;
existing configs without it are backfilled once at startup and persisted.
Personal areas are therefore on unless the key was explicitly emptied
(rejected at boot) or the install predates the default. To use a custom
directory:

- Nothing under the existing `image_home` moves; public albums, assets, and
  shares stay exactly as they are.
- Set the env var (or `gallery.users_home` in `config.toml`) and restart. The
  two roots must not equal or nest in either direction; boot rejects a bad
  combination with an error.
- Pre-existing users created while `users_home` was unset (and users created
  via the offline CLI) have no personal home yet. The next admin **Scan Now**
  walks the global root plus all personal subtrees and creates dir-album
  records for empty directories, so personal trees appear automatically.
  `ensure_personal_home` also runs on future user creation.
- Empty personal directories gain album records via the directory-first pass
  of Scan Now; files already present under the new root are indexed in the
  same pass.
- Permission/backup: place `users_home` on a separate volume if possible; back
  it up independently of `image_home`. Personal trees are **not** inside the
  image share, so Samba/NFS exposure of `image_home` does not expose personal
  data — review share exports to confirm no path overlaps.
- The `users_home` root itself is never listed, addressable, movable,
  shareable, or scannable; only its per-user subtrees are.

## Storage locations

Picasu resolves three independent root directories, each with the same
precedence: **environment variable > legacy single-folder layout > OS-standard
directory > working directory (last resort)**.

| Root   | Env var              | Holds                             | Default when unset                                        |
| ------ | -------------------- | --------------------------------- | --------------------------------------------------------- |
| Config | `PICASU_CONFIG_HOME` | `config.toml`                     | platform config dir (e.g. `~/.config/picasu` on Linux)    |
| Data   | `PICASU_DATA_HOME`   | `db/`, `object/`, `index_v5.redb` | platform data dir (e.g. `~/.local/share/picasu` on Linux) |
| Image  | `PICASU_IMAGE_HOME`  | base for `image_home` if unset    | `<data dir>/images`                                       |
| Users  | `PICASU_USERS_HOME`  | base for `users_home` if unset    | `<data dir>/users`                                        |

The platform config/data dirs come from the `directories` crate, which already
honors `$XDG_CONFIG_HOME`/`$XDG_DATA_HOME` on Linux and the platform
equivalents on Windows/macOS.

```sh
PICASU_CONFIG_HOME=/etc/picasu PICASU_DATA_HOME=/var/lib/picasu PICASU_IMAGE_HOME=/mnt/photos ./picasu
```

**Legacy single-folder layout:** if `./config.toml` already exists in the
working directory, both the config and data roots fall back to the working
directory, so existing installs keep working unchanged.

**The offline admin CLI** resolves the user store the same way, with one
addition: `--userdb <PATH>` names the store file directly. It has no fallback
— with neither `--userdb` nor `PICASU_DATA_HOME` set and no `config.toml` to
read, it refuses to run instead of guessing a location. See [Admin
CLI](admin-cli.md).

## Tiers

Every `AppConfig` field belongs to a tier that determines how it can be
changed. The tier table is the single source of truth in
`backend/src/model/config.rs` (`CONFIG_FIELDS`).

| Tier     | Fields                                                                                                                                                                                                                          | How to set                                                | Restart? |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- | -------- |
| runtime  | `upload_folder`, `max_upload_size`, `read_only_mode`, `fs_notify_watcher`, `normalize_upload_filenames`, `validate_upload_content`, `use_client_timestamp_info`, `allow_registration`                                           | `PUT /put/admin/config` (runtime subset) or `config.toml` | no       |
| host     | `address`, `port`, `data_home`, `image_home`, `users_home`, `index_backstop_interval_secs`, `trust_proxy_forwarded_for`, `trivial_passwords`, `bootstrap_admin`, all `login_*` throttle knobs, `auth_key` (managed), `web_root` | env var, CLI flag, or `config.toml`                       | yes      |
| env-only | `PICASU_CONFIG_HOME`, `PICASU_WEAK_PWHASH`, `PICASU_RATE_LIMITS`, `PICASU_OBSERVER_STATS`, `PICASU_CASCADE_CAPACITY`                                                                                                            | env var only                                              | yes      |

Precedence is `env > file` at boot (`apply_env_overrides_with`). API writes
persist to `config.toml` and take effect in-session, but revert on the next
restart while the env var is pinned (intended host override).
`GET /get/admin/config` reports `source: file | env` per field.

### Overlap (runtime knobs with env pins)

| Runtime field        | Env var                     |
| -------------------- | --------------------------- |
| `upload_folder`      | `PICASU_UPLOAD_FOLDER`      |
| `max_upload_size`    | `PICASU_MAX_UPLOAD_SIZE`    |
| `read_only_mode`     | `PICASU_READ_ONLY_MODE`     |
| `fs_notify_watcher`  | `PICASU_FS_NOTIFY_WATCHER`  |
| `allow_registration` | `PICASU_ALLOW_REGISTRATION` |

## Environment variable overrides

The following env vars override the config file on every launch:

| Variable                               | Overrides                                                                                         |
| -------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `PICASU_ADDRESS`                       | `server.address`                                                                                  |
| `PICASU_ALLOW_REGISTRATION`            | `gallery.allow_registration`                                                                      |
| `PICASU_MAX_UPLOAD_SIZE`               | `server.max_upload_size`                                                                          |
| `PICASU_PORT`                          | `server.port`                                                                                     |
| `PICASU_BOOTSTRAP_ADMIN`               | `gallery.bootstrap_admin`                                                                         |
| `PICASU_DATA_HOME`                     | `gallery.data_home`                                                                               |
| `PICASU_FS_NOTIFY_WATCHER`             | `gallery.fs_notify_watcher`                                                                       |
| `PICASU_INDEX_BACKSTOP_INTERVAL_SECS`  | `gallery.index_backstop_interval_secs`                                                            |
| `PICASU_IMAGE_HOME`                    | `gallery.image_home`                                                                              |
| `PICASU_USERS_HOME`                    | `gallery.users_home`                                                                              |
| `PICASU_READ_ONLY_MODE`                | `gallery.read_only_mode`                                                                          |
| `PICASU_TRIVIAL_PASSWORDS`             | `gallery.trivial_passwords`                                                                       |
| `PICASU_UPLOAD_FOLDER`                 | `gallery.upload_folder`                                                                           |
| `PICASU_WEB_ROOT`                      | `gallery.web_root`                                                                                |
| `PICASU_AUTH_KEY`                      | signing key (in-memory override of the secrets file, never persisted)                             |
| `PICASU_TRUST_PROXY_FORWARDED_FOR`     | `server.trust_proxy_forwarded_for`                                                                |
| `PICASU_LOGIN_IP_WINDOW_SECS`          | `server.login_ip_window_secs`                                                                     |
| `PICASU_LOGIN_IP_MAX_FAILURES`         | `server.login_ip_max_failures`                                                                    |
| `PICASU_LOGIN_IP_BASE_BAN_SECS`        | `server.login_ip_base_ban_secs`                                                                   |
| `PICASU_LOGIN_IP_MAX_BAN_SECS`         | `server.login_ip_max_ban_secs`                                                                    |
| `PICASU_LOGIN_IP_LONG_WINDOW_SECS`     | `server.login_ip_long_window_secs`                                                                |
| `PICASU_LOGIN_IP_LONG_MAX_FAILURES`    | `server.login_ip_long_max_failures`                                                               |
| `PICASU_LOGIN_IP_LONG_BASE_BAN_SECS`   | `server.login_ip_long_base_ban_secs`                                                              |
| `PICASU_LOGIN_IP_LONG_MAX_BAN_SECS`    | `server.login_ip_long_max_ban_secs`                                                               |
| `PICASU_LOGIN_USER_LONG_WINDOW_SECS`   | `server.login_user_long_window_secs`                                                              |
| `PICASU_LOGIN_USER_LONG_MAX_FAILURES`  | `server.login_user_long_max_failures`                                                             |
| `PICASU_LOGIN_USER_LONG_BASE_BAN_SECS` | `server.login_user_long_base_ban_secs`                                                            |
| `PICASU_LOGIN_USER_LONG_MAX_BAN_SECS`  | `server.login_user_long_max_ban_secs`                                                             |
| `PICASU_RATE_LIMITS`                   | env-only kill switch (exact `false` disables all login throttling)                                |
| `PICASU_OBSERVER_STATS`                | env-only opt-in (exact `1` enables per-scan drain table + wrap lines; breach warnings unaffected) |
| `PICASU_CASCADE_CAPACITY`              | env-only repro aid (positive integer overrides cascade channel bound; unset keeps 1024)           |

## Runtime changes via the API

`PUT /put/admin/config` accepts only runtime-safe knobs. Host-only knobs are
rejected with 400 when present in the body — set them via the flag, env var,
or `config.toml` key listed, then restart:

| Knob                                | Set via                                                                              |
| ----------------------------------- | ------------------------------------------------------------------------------------ |
| `server.address`                    | `PICASU_ADDRESS` or `server.address` in `config.toml`                                |
| `server.port`                       | `PICASU_PORT` or `server.port` in `config.toml`                                      |
| `gallery.trivial_passwords`         | `--trivial-passwords`, `PICASU_TRIVIAL_PASSWORDS`, or `gallery.trivial_passwords`    |
| `gallery.bootstrap_admin`           | `--bootstrap-admin`, `PICASU_BOOTSTRAP_ADMIN`, or `gallery.bootstrap_admin`          |
| `gallery.data_home`                 | `PICASU_DATA_HOME` (not accepted by the API at all)                                  |
| `gallery.image_home`                | `PICASU_IMAGE_HOME` (not accepted by the API at all)                                 |
| `gallery.users_home`                | `PICASU_USERS_HOME` (not accepted by the API at all)                                 |
| `server.trust_proxy_forwarded_for`  | `PICASU_TRUST_PROXY_FORWARDED_FOR` or `server.trust_proxy_forwarded_for`             |
| all `server.login_*` throttle knobs | the matching `PICASU_LOGIN_*` env var or `config.toml` key                           |
| `auth_key` (managed)                | `PICASU_AUTH_KEY` or the secrets file; rotate via `POST /post/config/auth-key/reset` |

The JWT signing key is managed, never set: it lives in
`<DATA_HOME>/auth/secrets.json` (owner-only file permissions),
`PICASU_AUTH_KEY` overrides it in memory without persisting, and the API
offers only `POST /post/config/auth-key/reset`, which generates a new strong
random key (invalidating every outstanding token). `GET /get/config/export`
redacts it.

API-writable knobs: `upload_folder`, `max_upload_size`, `read_only_mode`,
`fs_notify_watcher`, `normalize_upload_filenames`, `validate_upload_content`,
`use_client_timestamp_info`, and `allow_registration`.

Read-only mode can be lifted while it is on via
`POST /post/admin/config/disable-read-only` (admin-only; not gated by the
read-only guard). The runtime configuration can be exported as a versioned
envelope via `GET /get/admin/config/export` (`version: 1`,
`scope: "server-runtime"`).

Four settings are environment-only by construction: `PICASU_CONFIG_HOME`
(selects where `config.toml` itself lives, so it cannot come from the file or
the API), `PICASU_WEAK_PWHASH` (test-only: `=1` runs argon2id at trivial cost
— never set in production, accepted from neither the file nor the API),
`PICASU_RATE_LIMITS` (exact `false` bypasses all login throttling for
schemathesis fuzzing; failure logging stays on), and `PICASU_OBSERVER_STATS`
(exact `1` opts into the per-scan drain table and wrap volume lines; breach
warnings stay on regardless; build opt-out via `--no-default-features` /
disabling `task-observer`).

## Advanced: Rocket configuration

Rocket has additional options not exposed in this config — TLS, worker count,
keep-alive, reverse-proxy headers. Set these via `Rocket.toml` or `ROCKET_*`
env vars. See the [Rocket configuration
guide](https://rocket.rs/guide/configuration/).

```toml
# Rocket.toml (searched from cwd upward; or use ROCKET_CONFIG env var)
[default]
workers = 8
keep_alive = 30
```

> HTTPS is best handled at a reverse proxy (nginx, Caddy) rather than through
> Rocket's built-in TLS.
>
> Deploy HTTPS for anything beyond a trusted LAN: the backend itself serves
> plain HTTP and the login stores the 14-day session JWT in a cookie whose
> `Secure` flag engages only when the proxy forwards
> `X-Forwarded-Proto: https` — over plain HTTP, every bearer of the token can
> replay the session until it expires. A TLS-terminating proxy must forward
> that header (and set `X-Forwarded-For`, with `trust_proxy_forwarded_for`
> enabled, for login throttling to key by client IP).
