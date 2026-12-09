---
status: backlog
type: feature
priority: medium
area: backend
---

Replace `PUT /put/regenerate-thumbnail-with-frame` (multipart frame upload)
with a JSON endpoint that accepts a video timestamp for server-side frame
extraction. Folded from `video-thumbnail-persistence.md` and
`thumbnail-frame-write-path.md` (2026-12-09).

## Motivation

- Eliminates the other multipart endpoint (only `POST /upload` would remain)
- Makes the endpoint testable via the YAML DSL (JSON body)
- No frame data transfer — client sends a few bytes
- Server-side extraction via ffmpeg is consistent vs browser canvas capture
- ffmpeg is already a hard dependency (checked at startup in `init.rs`)

## Problem: the uploaded frame is not FS-primary

`PUT /put/regenerate-thumbnail-with-frame` takes a client-captured JPEG blob
(canvas snapshot of the paused `<video>` element) and renders both derivative
tiers from it. The uploaded pixels are never stored: they exist only in the
multipart temp file during the request. Consequences:

- A reindex regenerates the poster from the video's first frame, silently
  replacing the operator's chosen poster. The selection is lost.
- A crash between derivative write and DB flush leaves new JPEGs + old hashes
  with no way to reproduce either state (no FS-primary record).
- The output is not a deterministic function of primary state (video bytes +
  sidecar), unlike every other derivative.

## Problem: the write key may not match the serving key

The handler writes the uploaded frame to
`object/compressed/<first two id chars>/<asset_id>.jpg`, while
`AbstractData::compressed_path()` — the path the `GuardHash`/`get-img` serving
route resolves — keys compressed thumbnails by the asset's content `hash`.
`AssetRecord.asset_id` and `AssetRecord.content_hash` are independent
generated values, so the frame may land where the serving route never looks.
First step: follow the frontend's thumbnail URL construction and check it
against the write path, then either fix the write key or document why both
keys coincide.

## Proposal

Record the selection, not the pixels. The frontend sends the video timestamp
(seconds) instead of the canvas blob; the sidecar stores it (e.g.
`picasu:PosterTime`, mirroring `picasu:Rotation`); the index pipeline seeks to
that timestamp with ffmpeg and renders both tiers from the resolved frame.

- Selection becomes FS-primary text: rides moves, survives crashes, forces
  reprocess on rescan (REQ-11/REQ-12 machinery applies unchanged).
- Reindex reproduces the poster instead of losing it.
- Revert by deleting the marker (back to first-frame default).

## Backend

- New endpoint: `PUT /put/set-video-thumbnail-timestamp` with
  `Json<{ hash: String, timestampMs: u64 }>`
- Server extracts frame via
  `ffmpeg -ss <timestampMs/1000> -i <source> -vframes 1 -vf scale=W:H <thumbnail.jpg>`
- Regenerate thumbhash + phash from the new thumbnail
- Remove `PUT /put/regenerate-thumbnail-with-frame` and
  `RegenerateThumbnailForm`
- Write the poster under the same key the serving route resolves
  (`compressed_path()`), closing the write/serve mismatch above.

## Frontend

- Replace `ItemRegenerateThumbnailByFrame.vue` (canvas capture + multipart
  upload) with a component that reads the video player's current time and
  sends a JSON request
- Remove `currentFrameStore` dependency if no longer needed elsewhere

## Testing

- YAML scenario: index a video → `PUT /put/set-video-thumbnail-timestamp` →
  verify thumbnail changed
- YAML scenario: verify the old endpoint returns 404/410
- Pin the write/serve key agreement (a regenerated poster is fetchable via the
  serving route).

## Caveats

- Frame-exactness: ffmpeg `-ss` seek lands on the nearest seek point, not
  necessarily the exact client-captured frame. Poster may differ by a few
  frames. Sidecar records the timestamp; pipeline resolves it
  deterministically; both sides must agree on the resolution rule.
- Spec: new OP or updated OP-10 + REQ for the poster-selection ordering
  (sidecar marker → tiers → DB).
