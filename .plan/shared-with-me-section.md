---
status: done
type: feature
priority: high
area: frontend
---

## Closed

Superseded: the "Shared with me" section and its tree helper are gone.
Album-scoped grants now surface through the server-emitted grantor entry and
drill-in; see `docs/frontend.md` (User sharing) and `docs/design.md`. The
listing contract this task pinned (`grantedBy` plus the owner-prefixed
relative `dirPath`) is stated in `docs/authz-model.md`.
