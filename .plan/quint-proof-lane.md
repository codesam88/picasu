---
status: done
type: feature
priority: medium
area: testing
---

# Quint proof lane (closed)

The lane exists: `just quint verify-inductive` runs the partitioned Apalache
check, `just quint check` runs the model audits, and the path-triggered Quint
CI workflow runs both gates on pull requests. The Round4 inductive baseline
(PATHS=3 and PATHS=4) landed on main in PR #237.

Superseded framing: the nightly-lane plan was dropped on 2026-12-12, and the
inductive-invariant work became the Round4 baseline tracked under
`eventual-consistency.md`. The remaining full-model backend bake-off (Apalache
vs TLC) is an open question there. Original implementation detail is in git
history.
