---
status: in-progress
type: chore
priority: high
area: backend
---

## Notes

Systematic review of every FS/API function against the two derivative tiers
(`object/thumb`, `object/preview`) + compressed mp4. Goal: for each mutating
path, pin ordering (sidecar → derivatives → DB), crash-heal behavior, and spec
coverage (REQ/OP). Update `pipeline/operations.json` last, once all settled.

Related minor item: `.plan/video-thumbnail-timestamp-api.md` (backlog) —
custom video poster frame is not FS-primary; proposal is sidecar timestamp.

## Step 1: inventory (done, from code audit — all preliminary, unconfirmed)

- Rotate (`OP-6`, REQ-11 verified): sidecar → both tiers (atomic rename) → DB
  flush. Healable via reindex-from-sidecar (preliminary).
- Regenerate (`PUT /put/regenerate-thumbnail-with-frame`, no OP): both tiers
  from uploaded blob, no sidecar anchor, no heal by reindex (frame not
  stored). See video-thumbnail-timestamp-api.md (preliminary).
- Delete (`OP-3`): FS (original + sidecar + all derivatives, dupe-guarded) →
  single-txn row remove. Healable-ish; dupe-guard races across concurrent
  deletes → orphan leak (preliminary).
- Assign/move (`OP-4`/`OP-5`, REQ-12/REQ-15 verified): derivatives untouched
  (content-addressed). Single-asset: sidecar copy-before-rename, single-txn
  row move. Album-tree: whole-tree rename carries sidecars implicitly, no
  per-file verification; partial tree rename → ghost window until rescan
  (preliminary). No multi-select endpoint — frontend loops single calls,
  partial multi-move is client-side (preliminary).
- Upload (`OP-2`): no derivatives at request time; async index generates
  before row flush. Unindexed window (N8), healable by scan (preliminary).
- Metadata edits (`OP-7`): sidecar → store, no derivatives. Forward-healing
  (preliminary).
- Shares: DB-only (G5 exception), no derivatives (preliminary).
- Video transcode: posters before pending flush, mp4 after; pending flag gates
  viewer. No resubmit path for stuck pending rows — confirm whether they wait
  for scan/backstop (open question).
- Index (`OP-1`): derivatives before row flush; unconditional regen heals
  split tiers on rescan (preliminary).

## Preliminary findings (unconfirmed — triage and decide before acting)

1. (PRELIM) `generate_compressed_video` writes mp4 directly (ffmpeg `-y`,
   `fs::copy`) — no atomic temp+rename. Crash may leave torn mp4. Needs
   confirmation + G0 applicability check. Candidate fix: temp + rename like
   JPEG tiers.
2. (PRELIM) Delete dupe-guard (`get_dupe_ids` pre-read) may race across
   concurrent deletes of shared-hash dupes → orphan derivative leak. Needs
   reproduction or accepted-leak decision.
3. (OPEN) No resubmit path for stuck `pending` video rows (transcode
   failed/crashed). Confirm whether scan/backstop covers it.
4. (PRELIM) Regenerate endpoint semantics (see
   video-thumbnail-timestamp-api.md). Decide: document retry-heal vs
   sidecar-anchored redesign.
5. (PRELIM) Album-tree move relies on tree-rename atomicity, no per-file
   verification; partial rename → ghost window until rescan. Confirm FS
   guarantees + decide whether to verify.
6. (PRELIM) No atomic multi-assign endpoint; partial multi-move is
   client-side. Decide whether server-side batch is wanted.
7. `operations.json` OP-10 still names deleted `generate_thumbnail_for_image`,
   says "thumbnail" singular, "regen frame can orphan" predates two-tier +
   content-hash fix. Rewrite after 1-6 triaged (spec update last).

## Steps

- [x] Step 1: inventory all FS/API functions (audit above, preliminary)
- [ ] Step 2: triage preliminary findings 1-6 (confirm/reject, decide fix vs
      accept)
- [ ] Step 3: implement decided fixes (one per commit, test-gated)
- [ ] Step 4: update `pipeline/operations.json` (+ REQ/OP ids, gate tests) —
      last
- [ ] Step 5: `just docs-check` / `just docs-regen`, quint checks green
