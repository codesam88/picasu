# Changelog

All notable changes to picasu are documented here, newest first. Picasu is
based on [urocissa](https://github.com/tedsamhain/urocissa); the 0.1.0 entry
is the delta from that base, not a history of the upstream project.

## [Unreleased]

## [0.1.2] - 2027-01-01

- Dependency updates: notify 9, jsonwebtoken 12, rust 1.101, vite and the
  rest of the frontend toolchain, and the GitHub Actions pins. The audit
  fix clears the high `ws` dev advisory and the `minimatch` family.
- The `sha256sums.txt` release asset is gone; GitHub shows a SHA256 digest
  for every asset.

## [0.1.1] - 2027-01-01

- Removed the Docker image and compose file: never launched, stale
  (pre-rebrand `.dockerignore`, no workspace root), and unverifiable.
- Debian builds for amd64/arm64 (Ubuntu 24.04, Debian 13), published with the
  tarballs; the packages never enable the service.
- A systemd service with a global `/etc/picasu/config.toml` and
  `/etc/default/picasu` overrides (`PICASU_ENABLED`, `PICASU_ARGS`,
  `PICASU_CONFIG`); `deploy/install.sh` does the same from a tarball.
  `--config <file>` overrides the config location.
- Revised docs: `docs/linux.md` replaced by a README quick start and
  `docs/development.md`; the config table maps env vars to `config.toml` keys.
- Quint: an inductive-proof baseline for the index-pipeline eventual-consistency
  model. Features: goals/assumptions/scope/requirements catalogs, a runbook,
  findings, pruned lane scripts, differential/audit tooling. Scope: an
  inductive invariant implying `CompletionInvariant` at PATHS=3/4, conditional
  on ASS-3/6/7 and SCOPE-2/6/13/17/18.
- Pre-commit runs the same checks on every branch; the dylint crates are
  fmt/clippy-gated; knip gates unused frontend code.
- Index/scan races: a scan skipped after deriving a thumbnail no longer leaves
  an orphan derivative behind, and reindexing a directory album no longer
  overwrites a concurrent album edit.

## [0.1.0] - 2026-12-11

First release. Picasu rebrands urocissa and re-orients it around a
filesystem-first model: the filesystem is the source of truth, and the index
is a rebuildable cache. The sections below are the major changes on top of the
fork.

### Features

- Per-user personal album areas alongside the shared tree: a configurable
  `users_home` root holds one private subtree per user, ownership comes from
  the path, and an opt-in toggle adds personal items to the timeline.
- Identity-bound user shares: grant another user read-only access to a
  personal library or specific albums, with immediate per-recipient revoke
  and grantor drill-in under My Albums.
- Multi-user accounts with an admin role, closed-by-default first-admin
  enrollment, invite-based self-registration, and self-service password
  change; the legacy single-password sign-in is gone.
- Album title, description, keywords, date, and cover persist to a
  `.albuminfo.xmp` sidecar, so customization survives directory renames.
- Two derivative tiers: grid thumbnails (short side 320) and viewer previews
  (short side 1080, no upscale).
- XMP sidecar lifecycle: tags, description, rating, and title are written back
  to `.xmp` sidecars, sidecar-first at index time, and the sidecar moves with
  the file.
- Soft trash with permanent delete: trash state is durable in the sidecar, and
  permanent delete removes the original, sidecar, and derived thumbnails.
- Root-aware album picker for move/assign/restore/upload/create, with
  skip/rename conflict handling.
- Ratings, a tag cloud page, a lightbox item view, and upload options
  (auto-rename, filename sanitization, declared-content-type validation).
- Removed the favorite and archived photo filters and metadata-only albums,
  leaving ratings, tags, and trash.

### Backend / architecture

- Path-primary asset index: one record per physical file keyed by `asset_id`;
  content hash is used only for duplicate grouping and content-addressed
  serving, so identical files stay independently visible and moves never
  overwrite (skip/rename).
- Root-relative storage: the database persists `(root, rel)` locations only,
  so `IMAGE_HOME`/`USERS_HOME` moves need no DB rewrite and backups are
  portable.
- Two-root filesystem model: shared `IMAGE_HOME` plus personal `USERS_HOME`,
  with prefix-derived ownership and no stored owner column.
- Filesystem-first reconciliation: the watcher handles create/modify/remove,
  external deletes remove the asset and its derived state, and a rebuild is
  the only upgrade path.
- Delta-maintained album aggregates: membership mutations apply count, size,
  time-range, and cover deltas in the same transaction, replacing brute-force
  recompute.
- Unified index pipeline: `index_album` replaces the old rebuild endpoint,
  drops and rebuilds tables, registers empty directories, and keeps failed
  files as pending placeholders.
- Background worker rework: one tokio runtime, one Rayon pool, bounded intake
  with path coalescing, a serial DB writer, priority lanes, and an isolated
  interactive pool.
- Metadata engine: kamadak-exif + xmpkit + ffprobe/ffmpeg, sidecar-first, with
  an explicit 4:2:0 JPEG encoder for derivatives.
- Album-delta concurrency: lock-order inversions fixed, ancestor snapshots
  taken before write transactions, and single-transaction bulk edits.

### Frontend

- Route/overlay refactor: the overlay stack collapsed, the item view is a
  lightbox, `/home` became `/timeline`, and `/all` was removed.
- Structural component conventions (`PageTemplate`, `BaseModal`,
  `ConfirmDialog`, `SectionCard`) with lint enforcement and structural tests.
- Root-aware two-root presentation and a shared tabbed album picker.
- Grantor entries and drill-in navigation with a breadcrumb trail.
- Shares UX: user-share vs public-share vocabulary, share management in the
  Settings modal, an admin grants table, and a Change Password action.
- Personal albums UI: My Albums page, personal-root filter, and a working
  timeline toggle.
- Admin panel rework: server/users/invites/shares tabs, user
  create/elevate/disable/delete, invite management, and a registration
  danger zone.
- Identity migration to `assetId` across stores, routes, worker payloads, and
  token maps.

### Authentication, users, and sharing

- Multi-user credential store: per-user Argon2id password hashing, with legacy
  PBKDF2 rows verified and re-hashed on login.
- Closed-by-default enrollment: the first admin is created only via
  `--bootstrap-admin`/`PICASU_BOOTSTRAP_ADMIN` or the bootstrap endpoint on an
  empty store; self-registration uses admin-issued invites (default 7 days,
  maximum one year).
- HttpOnly, SameSite=Strict session cookie (Secure behind a TLS proxy) and
  stateless capability tokens with a per-user token version, so logout,
  password change, role change, and disable take effect before expiry.
- Brute-force throttling on login and password change (429 + `Retry-After`),
  with a documented `PICASU_RATE_LIMITS=false` bypass.
- Re-authentication (`X-Picasu-Password`) required for privileged acts:
  lifting read-only mode, password change, role change, and user deletion.
- User administration endpoints and UI, including the zero-admin invariant and
  cascade share removal.
- Share token hygiene: listings carry a non-secret `keyFingerprint`; the
  creator retrieves the bearer once. Share management is creator-scoped.
- Signing key moved to an owner-only `auth/secrets.json`; legacy config
  secrets are ignored.

### API and OpenAPI

- OpenAPI contract gates: source-level sanity scan, generated-artifact match,
  mounted-route parity, and Spectral lint.
- Settings/config API v2 with per-field tier/source/requiresRestart metadata;
  the old config import endpoints are removed.
- New API surface: server info, self profile, share token, user shares,
  admin user shares, invite limits, and per-asset metadata.
- Asset-ID-based identity for mutation and read APIs; content hash is no
  longer accepted as identity.
- Error taxonomy reconciled (403 privilege, 400 wrong password, 401 session),
  with JSON catchers replacing Rocket HTML error pages.
- SPA fallback no longer swallows API misses: missing query parameters return
  4xx JSON instead of 200 HTML.
- oasdiff breaking-change gate against the released API baseline.

### Testing and quality

- Quint formal model of index-pipeline eventual consistency, with
  goals/assumptions/scope/requirements catalogs and gate tests.
- Spec-driven E2E DSL for backend and frontend (YAML scenarios plus an
  interpreter), with coverage tracing.
- API fuzzing: Schemathesis campaign configuration plus a differential
  per-role fuzzer and auth matrix.
- Custom Dylint lints and an auth matrix derived from the OpenAPI security
  metadata.
- Hardened gates: clippy all-targets, zizmor, CodeQL, scheduled MSRV floor,
  and docs/env-var/OpenAPI/auth-matrix regeneration diffs.

### Packaging, CI, and operations

- Rebranded and repackaged as picasu: crate and binary renamed, `UROCISSA_*`
  became `PICASU_*`, `backend/`/`frontend/` layout, Windows-only artifacts
  removed.
- Config/data/image/users roots split with env overrides
  (`PICASU_CONFIG_HOME`, `PICASU_DATA_HOME`, `PICASU_IMAGE_HOME`,
  `PICASU_USERS_HOME`).
- `picasu-cmd` offline admin CLI for provisioning and recovering users.
- Release pipeline: Linux tarballs (plain and pinned-ffmpeg),
  sha256 checksums, and changelog-derived release notes.
- Docker image and compose file with fixed `/config`, `/data`, and `/images`
  roots.
- CI: parallel backend/frontend jobs, required checks, docs/fuzz/zizmor
  workflows, and pinned tool versions with Renovate/Dependabot.
- Supply-chain hygiene: `cargo deny` and `npm audit`, `SECURITY.md`, and
  pinned GitHub Actions.
- Documentation: mdBook site generated from `docs/` plus the OpenAPI
  reference.

### Notable fixes

- Read-only mode can be lifted again through a re-authenticated API endpoint.
- Authorization bypasses fixed: token-type confusion, share-scoped writes and
  metadata not bound to the share's album, and discarded guard results.
- Fuzzer-found 500s fixed: invite expiry overflow and unknown snapshot IDs.
- Trash state is durable in the sidecar, so a rebuild no longer undeletes it.
- Album deletion no longer resurrects sub-albums on the next sweep.
- Parent albums without their own cover now use the newest eligible descendant
  image.
- Upload cleanup no longer deletes a user's file after a partial index commit.
- Album-delta lock-order inversions (a CI hang) fixed.
