---
status: done
type: feature
priority: high
area: frontend
---

## Closed

Delivered. Canonical vocabulary is **User Share** (between users) and **Public
Share** (bearer link); "Personal Share" is retired. The tabbed `/shares` page
design was superseded: the panels moved into the user Settings modal, and
`/config` keeps the admin cleanup view only. Current surfaces are described in
`docs/frontend.md` (User sharing); API paths are in the OpenAPI reference.

## Settled decisions

- Vocabulary covers UI strings, docs, identifiers, API, and stored formats;
  legacy stored rows stay readable through the decode fallback.
- User Shares list outgoing grants only; inbound browsing stays in My Albums
  granted entries. Public Shares keep their existing API paths.
- Grant management lives in the Settings modal; `/config` keeps admin cleanup
  only, and non-admin `/config` shows the Server tab only.
- The User Share option is disabled with a reason outside the caller's own
  personal tree, never silently hidden.
