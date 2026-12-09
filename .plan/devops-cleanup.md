---
status: in-progress
type: feature
priority: medium
area: backend
---

## Notes

Review and revise the devops layer: justfile recipe structure, gate taxonomy,
generated-artifact policy and CI responsibilities. Motivation: the quint
restructure (utils/quint/justfile, 2026-11-14/15) established a working
pattern — a per-tool module with a harmonized verb set — that the rest of the
repo does not follow yet, and the generated-artifact and CI wiring grew
gate-by-gate without a policy.

Current state (2026-12-09, verified):

- Recipe structure: root justfile carries ~65 recipes. Three submodules:
  `bench`, `quint`, `fuzz` (`mod` at justfile:146,153,158). The utils crates
  (`snapfab`, `paste`/paste-shim, `openapi-sanity`; `quint-annotate` ships as
  package `quint`) are wired through flat `utils-format`/`utils-check`/
  `utils-test` enumerations — every new utils crate edits three lists.
- Verb taxonomy: backend/frontend/docs use `format`/`check`/`test`; utils
  crates have no lint/format split (clippy+fmt in one `utils-check`); the
  quint module harmonizes `lint`/`format`/`check`/`test`/`fulltest`/
  `selftest`/`docs`/`doc-check`; the fuzz module has `check`/`matrix`/
  `roles`/`run`/`diff`/`clean`.
- Generated artifacts, all committed: `backend/openapi.json`,
  `backend/auth-matrix.json`, `docs/auth-matrix.md`,
  `docs/openapi-reference.md`, `docs/quality-gates.md`,
  `docs/eventual-consistency.md`, `utils/quint/pipeline/traceability.json`.
  Drift is caught by CI's `openapi-regen` + `docs-regen` + `git diff
  --exit-code`; there is no per-artifact named gate (`openapi-json-match`,
  `gates-check`, `auth-matrix-check` do not exist — the recipes are
  `openapi-routes-match` and `gates-test`). `traceability.json` is checked
  locally by `specs-check` (in `quint::check`), not by CI.
- precommit: on main = full `check` + `test`; on branches = targeted checks
  per changed path. Both regenerate on the existing path gate; generated files
  are reported for a separate commit, not staged (see Settled policy).
- CI: PR lanes run backend-check/utils-check/openapi-regen/env-var-check/
  gates-test, fuzz-check, fuzz-matrix, frontend/docs checks, and a
  zero-tolerance dylint job. No quint model runs in CI.
- Checker-layer RoI items from the 2026-11-15 review fold in here: shared
  `.qnt` declaration parser (operations-check mirrors specs-check), schema
  id-enum de-churn, coverage matrix as a generated report.

## Settled policy (2026-12-09)

Generated artifacts stay committed. `main` is kept current by the CI
regen+diff gate; precommit regenerates and reports drift but never fails on
it, and never stages generated files, so the wiring and its generated output
are committed separately.

- Generated set for this work: `backend/openapi.json`,
  `backend/auth-matrix.json`, `docs/auth-matrix.md`,
  `docs/openapi-reference.md`, `docs/quality-gates.md`.
- Precommit runs the existing `openapi-regen`/`docs-regen` on the existing
  path gate (now also on main), stages everything except the generated set,
  and prints any generated file still dirty, with the separate-commit hint.
  Exit 0; regen/tool errors still fail.
- CI keeps `openapi-regen` + `docs-regen` + `git diff --exit-code` as the only
  failing gate.
- Quint-owned artifacts (`docs/eventual-consistency.md`,
  `utils/quint/pipeline/traceability.json`) are out of scope here; a separate
  branch owns them.

## Goal

One recipe taxonomy, applied uniformly:

- Every `utils/*` tool gets a submodule justfile like bench/quint with the
  harmonized verbs: `format`, `lint`, `check`, `test`, `gen` (where the tool
  generates artifacts), optional `selftest`/`fulltest`.
- Root aggregates (`check`, `test`, `precommit`, CI) compose the modules
  instead of enumerating flat recipes; adding a utils tool stops requiring
  edits to three root lists.
- Generated-artifact policy, stated once: which artifacts are committed
  (reviewable) vs generated-at-check-time; committed ones are auto-regenerated
  at precommit (or in the PR lane) instead of failing staleness gates; regen
  failures surface as review, not as blocked commits. Applies to openapi.json,
  quality-gates.md, eventual-consistency.md, auth-matrix artifacts,
  traceability.json.
- Gate taxonomy: `check` = fast static/structural (any code change); `test` =
  behavioral incl. model runs; PR gates = check + targeted tests; nightly/main
  = fulltest, fuzz-matrix, audits, (optionally) a quint proof lane.
- Fuzzing: decide whether `utils/schemathesis` becomes a module like
  bench/quint (verbs: `check`, `test`/`matrix`, `serve`) or stays
  script-driven; fuzz jobs get an explicit CI slot (PR-lane smoke vs nightly
  campaign).
- Quint proof jobs: fulltest (elevated samples) as the nightly proof lane;
  decide explicitly whether model checking (`quint verify`) has a slot
  (modeled in .plan/quint-proof-lane.md) and where the quint-connect MBT
  driver runs (.plan/quint-mbt-driver.md); the schemathesis items (OpenAPI
  links, G3 read-contract checks) belong in the fuzz-job slot above. A proof
  lane is an opt-in scheduled job, not a gate — the modeling workflow
  deliberately keeps verify out of the standard loop (minutes-to-hours).

## Steps

1. Survey: full recipe/caller inventory (quality-gates.mjs output),
   generated-artifact list with owners, CI lane map (PR vs main vs nightly),
   precommit branch coverage.
2. Design: module pattern spec for utils tools, verb taxonomy, gate/CI lane
   map. Generated-artifact policy is settled (see Settled policy). Sign-off
   on: proof/fuzz lanes.
3. Implement module justfiles for the utils tools; root aggregates compose
   modules; remove the flat enumerations.
4. [done 2026-12-09] Generated-artifact policy: precommit regenerates on main
   and branches, stages everything except the generated set, and reports dirty
   generated files without failing; CI regen+diff is the only failing gate.
   See Settled policy.
5. Checker-layer items: shared .qnt declaration parser, schema enum de-churn,
   coverage matrix as generated report.
6. CI: move PR lanes to `check` + targeted tests; add nightly lane (fulltest,
   fuzz-matrix, audits); keep dylint advisory; update quality-gates doc.
7. Validate: full `check`/`test` green; selftests green; the add-a-utils-crate
   scenario exercised (no root-list edits needed).

## Open questions

- `gen` vs `generate` as the verb name (quint module currently has
  `docs`/`doc-check` — rename to `gen`/`gen-check` for uniformity?).
- Does the nightly proof lane run `quint verify` (model checking) on a
  schedule, or only fulltest sampling? (Verify is exhaustive and slow; the
  current models are sampled-only by policy.)
- dylint-check: advisory CI-only today — keep, or fold into a lint lane behind
  a toolchain check?

Resolved: fuzzing is already a `mod` submodule (`utils/fuzz`); the
`utils/schemathesis` path in older notes is stale. `traceability.json` is
owned by the separate quint branch and is out of scope here.

Reference: utils/quint/justfile (the module pattern), utils/bench/justfile,
.plan/quint-annotation-crate.md (gate layering), AGENTS.md (workflow).

Done pattern (2026-11-15): utils/quint now carries two subfolders —
`quint-annotate/` (proc-macro crate, package name `quint`) and `coverage/` (TS
validation tool, dispatcher `coverage/bin/check.ts`) — alongside `pipeline/`
and `tests/`, validating the utils-tool-as-submodule layout.

## Appendix 2026-11-17 — dead_code / unsafe survey (folded into lint hygiene scope)

dead_code:

- Stale `#[allow(dead_code)]` (~15, item now used): error.rs
  Serialization/with_context; db.rs:242 clear_all_asset_tables_drop;
  asset_store.rs:35 list_asset_paths_under; cache.rs:379; files.rs:153/250/264
  get_resolved_users_home/users_dir_for/classify_path; config.rs:258;
  asset.rs:86; intake.rs:55; auth.rs:5; snapfab/test_image.rs:474.
- Test-only unconditional allows (~14) →
  `cfg_attr(not(test), allow(dead_code))`: asset_store 380/433; asset.rs
  131/137/148/160; album.rs 23/31/46/52; format.rs 206/214/233;
  workflow/mod.rs:113; router/get/mod.rs:22/35.
- Intentional keeps: observe_stub.rs:13; feature-gated unused_*
  (get_metadata.rs, get_page.rs, builder.rs).
- True dead fn: workflow/mod.rs:72 index_media_file (zero callers, retired per
  unify-index-rebuild).
- Decision needed: GuardReauth.claims router/auth.rs:1105 never read.
- Zero-caller removals: OptionExt error.rs:231; MyCow::get_hash cache.rs:360.
- Mechanism: `cargo clippy --all-targets -- -D warnings` promotes dead_code to
  error, so allows mask failures.

unsafe:

- lib.rs:1 `#![deny(unsafe_code)]` (lib only); main.rs:72/80/88 env::set_var
  single-threaded keep; init.rs:156 pid_is_alive libc::kill(pid,0) keep
  fn-level; tasks/runtime.rs:79 lower_this_thread_priority syscall+setpriority
  keep fn-level.
- auth/user_store.rs:1 module-level allow(unsafe_code) too broad for single
  test call :1034 libc::kill SIGKILL → narrow + SAFETY comment.
- utils dylint `#[unsafe(no_mangle)]` required keep; frontend 2 eslint-disable
  no-unsafe-* (serviceWorker.ts:42, axiosInterceptor.ts:54) low priority; docs
  only test-strategy.md:32 mentions unsafe.

Note: minimal lint-hygiene fix (remove ~15 stale allows; narrow user_store.rs
allow + SAFETY) verifiable by `just backend-check` + `just utils-check`.
Test-only gating, index_media_file removal, GuardReauth.claims, and
deny-parity are separate decisions.
