---
status: done
type: feature
priority: high
area: backend
---

## Closed

Delivered. The current contract lives in `docs/uix-conventions.md`,
`docs/frontend.md` (User sharing), `docs/design.md`, and `docs/authz-model.md`
(admission predicates and tests). Code comments cover cover resolution and
virtual-id opacity.

## Settled decisions

1. `/my-albums` shows one entry per album-scoped grantor, emitted by
   `get-albums` as a `virtual:grantor:<sharer>` row. A whole-root grant keeps
   its real root tile and suppresses the virtual entry.
2. Navigation is uniform: every album-scoped entry, single- or multi-grant,
   opens the drill-in at `/my-albums/:sharer/:subPath(.*)*`; no direct album
   link and no inline expansion.
3. Roots mode (`include_personal`, `root_album:true`) admits own roots and
   real whole-root grantor roots only. Drill-in mode (`sharer=<id>`,
   `include_personal`, no `root_album`) admits a non-trashed album owned by
   that sharer and covered by a live user share, with type, trash and search
   still enforced.
4. Drill-in levels render as the standard album grid: granted albums are
   title-only native tiles linking to `/album/<id>`, intermediates are
   non-target folder tiles one level deeper, and the toolbar carries the
   `My Albums / <sharer> / …` trail.
5. Pruning follows the existing re-sync on revoke, trash, or move-out; the
   timeline never merges granted content.
6. Test ids are `virtual-root-<sharer>` for entries and
   `virtual-root-album-<id>` for granted tiles.

Follow-ups folded into the docs: title-only tiles (subtitle removed), the
toolbar trail replacing the page title across own, global, and granted views,
and stale-store rendering during refetch.
