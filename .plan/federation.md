---
status: open
type: feature
priority: medium
area: backend
---

# Federation

## Umbrella options

Self-hosting / federation options:

- self-host with low effort
  - linux VM
  - users with own namespace (and login != displayname)

- storage backends
  - local FS (filesystem, NAS, NFS,...)
  - remote bulk storage with server side buffer
    - originals in bulk, configurable high-res buffer (x MB, 1080p, 1440p,
      2160p,..)
  - remote p2p storage backend (share storage?)
  - per-photo, (per user?) file encryption with local validation

  - storage reports

- Social feeds
  - let users define 'feeds' (public labels? subscription groups?)
  - let users browse/subscribe to feeds

  - activitypub?

## Concrete track: federated share mounts

Folded from `federated-share-mounts.md` (2026-12-09). Track B, after Track A
(`.plan/personal-root-sharing.md`, local identity grants, done first).
Settled: v1 is multi-origin; persistence is server-side so mounts roam across
browsers. Verified context: shares are album-granular bearer capabilities
(`model/album.rs`, `create_share` / `edit_share` / `delete_share`,
`GET /get/share/token` creator-only reveal, GuardPresenter chain in
`router/auth.rs`, AUTH-9/10/13/19); frontend holds one global share in
`shareStore.ts` + IndexedDB with a global axios interceptor.

### Problem / purpose

There is no way to collect share tokens received from other sites. The
receiver keeps the URL out-of-band (chat, mail, notes) and re-opens it each
time; nothing lists, labels, or health-checks the set of foreign albums shared
with me. Make the received share an explicit managed object: a mount registry
per user plus a consumer section in Personal / My Albums that browses each
mounted foreign album.

### Solution strategy

Chosen: server-side mount registry. Each mount is
`{owner, remote origin, albumId, bearer ref, password ref?, label}`. The
server owns the list (roaming); the mount appears as one consumer section per
mount in Personal / My Albums. Fetch architecture decided by the S1 spike;
both candidates keep the registry server-side:

- (a) Browser-direct multi-origin: server stores the mount list, the browser
  fetches the remote origin per mount with a per-mount baseURL. Needs remote
  CORS (`Access-Control-Allow-Origin`) and per-request credentials; the server
  never proxies bytes.
- (b) Backend-proxied: the backend fetches the remote on the user's behalf,
  caches briefly, and vaults credentials. Browser stays same-origin; the
  server handles CORS, egress, and secrets.

Rejected alternatives:

- Browser-local only (IndexedDB `shareInfo` extension): no roaming across
  browsers, violates the settled server-side decision. Local caching may
  remain as a perf layer, never the source of truth.
- Reusing the bearer as a personal-root grant (paste foreign bearer into own
  tree): copy escalation with no identity, no revocation propagation, and it
  confuses the AUTH-9/10 album-scoped read-only chain. Mounts stay references,
  never imports.

### Implementation steps

#### S1 — Spike: (a) vs (b) with findings

Scope: throwaway probes against two dev instances, no schema change. Findings:
CORS headers on share endpoints, preflight cost, cookie vs header auth
cross-origin, vault/encryption options at rest, egress timeout/allowlist cost,
thumbnail and `/imported/` video range-request behavior. Done: decision (a) or
(b) recorded with CORS / vault / egress evidence; the losing path's code is
deleted.

#### S2 — Mount CRUD API + secret custody

Scope: new mount table keyed by owner, `POST/PUT/DELETE` mount endpoints under
`GuardUser`, origin validation and allowlist. Bearer and password refs are
encrypted at rest, never appear in listings (AUTH-13 pattern:
fingerprint/metadata only), reveal is owner-only and logged. Done: owner CRUD
tests, cross-user 404, listing carries no secret material, `openapi-check`
green.

#### S3 — Per-mount probe, prefetch, eviction

Scope: probe on add and lazy refresh: 401 means password required, 403 means
expired/revoked, network error means unreachable. Short-lived read cache with
lazy eviction plus manual remove; no push on remote revoke. Done:
wrong-password, expired, revoked-remote, and unreachable tests green.

#### S4 — Frontend consumer section

Scope: Personal / My Albums gains one grid per mount (label, origin, status).
Per-request credentials replace the `shareStore.ts` / `axiosInterceptor.ts`
global singleton; service-worker re-attach key for `/imported/` and `.mp4`
follows the per-mount key. Done: multi-mount browsing tests, password-prompt
flow, `just frontend-test` green.

#### S5 — Hardening, docs, matrix

Scope: origin allowlist, URL validation, fetch timeouts, abuse/egress notes;
`docs/authz-model.md` and auth-matrix updates for the new endpoints. Done:
`just check`, `just docs-check` green.

### Explicitly out of scope

Unified timeline or search across mounts (separate sections, no merged search
in v1); write access to mounts (read-only share semantics unchanged); remote
share management; migration of the existing singleton `shareStore.ts` holder
path beyond S4.

### Risks

Server becomes custodian of foreign capabilities: a breach exposes other
sites' bearers, so encryption at rest and minimal logging are load-bearing.
Password storage doubles that exposure; consider OS-keyring/KMS indirection in
the S1 findings. No revocation push: a revoked remote mount reads as healthy
until the next probe. Timeline merge is out of scope on purpose (ranking and
dedup across origins need their own plan). Egress abuse: proxied mode (b)
turns this server into a fetch oracle without a strict origin allowlist,
timeouts, and rate limits.

### Gates

`just backend-test`, `just frontend-test`, `just check`, `just docs-check`,
`openapi-check`. Tests pin wrong password, expired, revoked-remote,
copy-escalation refusal (mount never becomes a local grant), and XSS/storage
handling of labels.
