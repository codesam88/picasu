---
status: backlog
type: bug
priority: low
area: backend
---

## Notes

Video poster ("Capture Frame as Thumb") is not crash-consistent.

`PUT /put/regenerate-thumbnail-with-frame` takes a client-captured JPEG blob
(canvas snapshot of the paused `<video>` element) and renders both derivative
tiers from it. The uploaded pixels are never stored: they exist only in the
multipart temp file during the request. Consequences:

- A reindex regenerates the poster from the video's first frame, silently
  replacing the operator's chosen poster. The selection is lost.
- A crash between derivative write and DB flush leaves new JPEGs + old hashes
  with no way to reproduce either state (no FS-primary record).
- The output is not a deterministic function of primary state (video bytes +
  sidecar), unlike every other derivative. No REQ covers it; OP-10 notes
  "regen frame can orphan" in passing.

## Proposal

Record the selection, not the pixels. The frontend sends the video timestamp
(seconds) instead of the canvas blob; the sidecar stores it (e.g.
`picasu:PosterTime`, mirroring `picasu:Rotation`); the index pipeline seeks to
that timestamp with ffmpeg and renders both tiers from the resolved frame.

- Selection becomes FS-primary text: rides moves, survives crashes, forces
  reprocess on rescan (REQ-11/REQ-12 machinery applies unchanged).
- Reindex reproduces the poster instead of losing it.
- Revert by deleting the marker (back to first-frame default).

## Caveats

- Frame-exactness: ffmpeg `-ss` seek lands on the nearest seek point, not
  necessarily the exact client-captured frame. Poster may differ by a few
  frames. Sidecar records the timestamp; pipeline resolves it
  deterministically; both sides must agree on the resolution rule.
- Frontend change: number instead of blob in the request.
- Spec: new OP or updated OP-10 + REQ for the poster-selection ordering
  (sidecar marker → tiers → DB).
