# inotify filesystem watcher: rescan as the consistency backstop

Distilled from Syncthing (watcher + periodic rescan) and Watchman (query
consistency via ticks/cookies, audit). Applies to this repo's watcher in
`backend/src/tasks/batcher/start_watcher.rs` (`notify` 8.2.1 over
inotify/kqueue/FSEvents): the watcher is the fast path, the rescan is the
bound on convergence.

## Rules

1. Watcher plus periodic rescan, never watcher alone. Proving no event was
   missed is proving a negative (Syncthing keeps hourly full scans with the
   watcher on; overflow and platform deficiencies are the reasons). The rescan
   interval is the documented upper bound on convergence — "eventual" without
   a bound is not a contract.
2. Debounce and order submissions: accumulate change events briefly, scan
   deletes last (Syncthing delays deletes; deletes scanned after creates avoid
   resurrecting rows). A change observed mid-pipeline must supersede, never
   apply over, newer state (generation counters or equivalent; stale items are
   dropped, never applied).
3. Reads never observe partial writes. Derived artifacts are written
   atomically (temp file plus rename, or immutable content-addressed paths) or
   readers are fenced. A torn read is corruption, not staleness, and retried
   reads do not heal it if the bytes on disk are already mixed.
4. Audit the index against the source. A crawl-vs-query comparison
   (`watchmanctl audit` pattern) is the operational check that the convergence
   bound holds; simulator traces and unit properties cannot see missed
   submissions.
5. Presentation distinguishes no-data from stale-data. Skeleton only on first
   load; on refetch keep old content and mark it updating (dim, never blank).
   Errors and known-deleted items get explicit states (message plus retry,
   tombstone) — a skeleton that waits on a failed request waits forever.
6. Stale values must look stale where acting on them matters. Dim or disable
   consequential actions on unconfirmed data; carry the version the action was
   computed from so the server can reject stale submissions.
7. Validate at the moment of the effect, not only at a boundary before it. A
   version or existence check done before an enqueue is a TOCTOU: the write
   lands later, after further interleavings. The single writer (or the storage
   layer) must re-validate the captured version — lease, fencing token, or
   freshness — at apply time and drop or defer stale writes. Leases bound how
   long a holder can write; a monotonic fencing token is what the storage
   layer checks, because two holders can otherwise both believe they won.
8. A rename arrives as two events whose pairing is not guaranteed.
   `IN_MOVED_FROM` and `IN_MOVED_TO` share a cookie but can be split across
   reads, and a missed pair is indistinguishable from a delete plus a create
   (LWN, "Filesystem notification, part 2"). Pair by cookie, never by
   adjacency, and treat an unpaired `MOVED_FROM` as a delete only after the
   debounce window — otherwise a move is applied as remove-then-index and the
   index can describe the old path.

## Mapping to this repo

- Rules 1–2: watcher debounce plus per-path generations
  (`backend/src/tasks/path_epoch.rs`), `is_stale` dequeue guards, and the
  stale-path sweep as the recrawl. Still partial: the scan's dir-album pass
  creates and reindexes album rows without a lease, and `reindex_dir_album`
  reads `.albuminfo.xmp` before it leases, so a concurrent album edit can be
  overwritten by the scan's stale read.
- Rule 7: `process_file` gates its flush on a last `path.exists()`
  (`backend/src/workflow/mod.rs`) and then only *enqueues* a `WriteOp::Flush`;
  the row is applied later by the serial writer, so a delete in that window
  still lands a row. The writer does not re-validate the path.
- Rule 3: `NoTornRead` is modeled, `torn_thumbnail` guards it. Thumbnails
  already write atomically (temp sibling plus rename,
  `backend/src/process/thumbnail.rs:write_atomically`); `save_with_format`
  writes to the temp path, never the destination. Unverified for the video
  transcode and sidecar/albuminfo writes.
- Rule 4: no crawl-vs-rows audit tool exists.
- Rules 5–6: grid placeholders and scan-status surfacing are partial; per-gap
  presentation states are unrecorded.
