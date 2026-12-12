---
status: in-progress
type: meta
priority: medium
area: full-stack
---

# v01-bugfixes

Small, high-RoI fixes swept from the plan board and the 0.1.0 release review.
Each item is independently committable; the numbering is the working order.

## Items

1. **ENOENT during indexing** (`.plan/index-move-scan-race.md`) — a file that
   vanishes between the walk and the pipeline read logs `ERROR ... ENOENT` and
   leaves a grey placeholder row. Treat a missing file as a clean skip plus
   cleanup instead of an error. done
2. **`POST /get/prefetch` body schema** (`.plan/bug-prefetch-request-body.md`)
   — `request_body = serde_json::Value` publishes an empty schema; describe
   the filter expression grammar in the operation doc comment. done
3. **Release gate parity** (`.plan/release-hardening.md` G10) — the release
   workflow runs only `openapi-routes-release`; add the full
   `just openapi-check`. done
4. **Mark test releases prerelease** (`.github/workflows/release.yml`) —
   `gh release create` lacks `--prerelease`. done
5. **Sweep/intake generation race** (`.plan/sweep-intake-generation-race.md`)
   — a deleted row can survive a rescan when intake completes concurrently;
   fix the sweep guard. open
6. **AUTH3 forward-denial arm** (`.plan/dylint-tighten-forward-resolution.md`)
   — the resolution arm fires on any `request::…::Outcome`-shaped enum, not
   just `Forward`. done
7. **Dead frontend code** (`.plan/frontend-vue-consolidation.md`) — knip sweep
   done (`.plan/frontend-knip-gate.md`); the `getIsolationIdByRoute` inlining
   remains (constant-folding, not dead code). in-progress
8. **`docs/linux.md` update path** — superseded: `docs/linux.md` is gone; the
   README Quick Start covers the release tarball + upgrade and
   `docs/development.md` covers source updates. done
9. **Prefetch body flag + negative fuzz check** — `/get/prefetch` publishes
   `requestBody.required: true` while the body is optional; mark it optional
   and enable Schemathesis `negative_data_rejection` so this class of
   spec-vs-server drift is caught. done

## Notes

Swept 2026-12-12 from the open/backlog board plus the release review. There
are no open GitHub issues or security alerts; these are the tracked known
gaps.
