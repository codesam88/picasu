---
status: done
type: feature
priority: high
area: backend
---

## Closed

Superseded by the grantor drill-in. The initial virtual-row emission described
here was reverted, then restored as the current entry and drill-in flow. The
server-emitted `virtual:grantor:<sharer>` row, deduped against a real grantor
root, remains the implementation and is specified in `docs/authz-model.md`.
Current UI behavior is in `docs/frontend.md` (User sharing) and
`docs/design.md`; the superseded inline-expansion and single-grant direct-link
design is not retained.
