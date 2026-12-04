---
status: in-progress
type: feature
priority: high
area: backend
---

## Notes

Working spec for root-relative asset paths. Refine in place; keep concise.

## Problem / purpose

The database stores host absolute paths: `ASSET_BY_PATH` canonical-absolute
key, `AssetRecord.path` absolute (`backend/src/model/asset.rs:58-66`),
`AlbumMetadata.dir_path` absolute (`backend/src/model/album.rs:320`), and
`DIR_ALBUM_CACHE` absolute-to-id (`backend/src/process/dir_album.rs`).
`GET /get/get-albums` and `get-export` relativize at the edge;
`GET /get/metadata` and `get-data FileEntry.file` return the stored absolute
uncensored for user sessions (only share-hide clears via
`transitor.rs:clear_abstract_data_metadata`).

Absolute paths in the DB are a leak class, force a DB rewrite on home move,
and make backups non-portable. Design rule: no host absolute path crosses the
API; tagged `uploadFolder` is already home-move safe.

## Settled decisions

- Store `(root, rel)` only — `root` is `Global` or `Personal{owner}`, `rel` is
  root-relative.
- Resolve to absolute only at the filesystem boundary via
  `get_resolved_image_home` / `users_dir_for`.
- No old-DB conversion; rebuild from filesystem plus sidecars, per precedent
  `.plan/asset-path-primary-index.md` (done).
- Related: personal-root-sharing grants need stable scope resolution;
  home-move safety is a goal, not a migration.

## Solution strategy

Chosen: persist `(root, rel)` in every path key and record,
canonicalize-then-relativize at ingest, and re-resolve to absolute only where
the filesystem is touched. API serves relative paths or asset IDs; absolute
form never leaves the server.

Rejected — edge-only relativize: keep absolute in the DB and strip at each
route. Decisive drawback: the DB stays non-portable, every new reader risks
re-introducing the leak, and home moves still require a full DB rewrite.

## Implementation steps

### 1 — Schema to root plus relative

Scope: `ASSET_BY_PATH` key, `AssetRecord`, `AlbumMetadata`, `DIR_ALBUM_CACHE`
to `(root, rel)`; canonical-relative rules for separators, normalization,
case/Unicode, and symlink containment under the owning root. Done: unit tests
for normalization, containment refusal, and key uniqueness per root.
Non-goals: query-index redesign.

### 2 — Indexer, watcher, and move boundaries

Scope: indexer, watcher, create/move/delete in `operations/`, `tasks/`,
`process/dir_album.rs`. Canonicalize-then-relativize on ingest; directory
moves rewrite `rel` only; cross-owner moves denied. Done: integration tests
for ingest, rename, and cross-root refusal; `just backend-test` green.
Non-goals: federation.

### 3 — Read paths serve relative only

Scope: `router/get/get_list.rs`, `get-export`, `router/get/metadata`,
`get-data` (`FileEntry.file`), `process/transitor.rs`. `get-albums` / export
keep their relative contract; metadata / `get-data` serve relative or drop the
absolute; share-hide behavior preserved. Done: scenario tests assert no
absolute in user and share responses. Non-goals: frontend path-format changes.

### 4 — Rebuild plus home-move test

Scope: filesystem-plus-sidecar rebuild path; config-change drill (`IMAGE_HOME`
/ `USERS_HOME` move with DB untouched). Done: rebuild produces identical
`(root, rel)` index; moved home resolves without DB rewrite. Non-goals: live
migration of legacy absolute rows — rebuild only.

### 5 — Docs and authz notes

Scope: `docs/design.md` Roots section (no absolute in DB or API), authz
scoping note for personal-root grants. Done: `just docs-check` green.
Non-goals: new grant semantics.

## Gates

`just backend-test` (`PICASU_WEAK_PWHASH=1` nextest), `just check`,
`just docs-check`.

## Non-goals

Query-index redesign; federation; legacy-DB migration.

## Open risks

1. `Outside` / `UsersRoot` paths are never stored — define ingest refusal
   explicitly.
2. Legacy absolute rows on rebuild — dropped, not converted; confirm sidecar
   coverage.
3. Symlink policy — containment versus dereference needs one rule shared by
   indexer, watcher, and serving.
