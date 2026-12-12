---
status: done
type: chore
priority: medium
area: devops
---

## Problem

The dylint lint crates (`utils/dylint-lints/*`) are detached Cargo workspaces
pinned to nightly-2026-08-01, so the root fmt/clippy gates
(`just backend-check`, `just utils-check`) never see them. CI's `dylint` job
ran only `just dylint-check` and `cargo test`, so fmt and clippy drift
accumulated: three of four crates failed `cargo fmt --check`, and
`auth3_no_forward_denial` failed `cargo clippy -- -D warnings`
(`clippy::collapsible_match`). CI also installed rustfmt/clippy only for
stable, not for the pinned nightly.

## Goal

Give the lint crates the same fmt+clippy gate the other Rust crates have, and
clear the existing violations.

## Resolution (2026-12-12)

Added `just dylint-lint` (`cargo fmt --check` + `cargo clippy --all-targets
-- -D warnings` per crate), wired it into the `dylint` CI job, and added
`clippy,rustfmt` to the pinned nightly install. Fixed the three fmt diffs
and collapsed the nested `if let` in
`auth3_no_forward_denial::spells_outcome_enum`. The rule is CI-only like
`dylint-check`; `docs/quality-gates.md` records it.
