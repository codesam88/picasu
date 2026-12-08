---
status: in-progress
type: chore
priority: high
area: devops
---

## Problem

`release.yml` (196 lines) publishes install tarballs with no integrity,
changelog, or version truth. Zero tags exist, so the workflow has never been
exercised.

## Survey evidence

Flow: tag `[0-9]*` / `test` branch / dispatch triggers; `codeql` gate
with a malformed reusable-workflow ref (`uses: $/.github/workflows/codeql.yml:30`);
`build-linux` on ubuntu-22.04 x86_64 only; frontend build + `cargo build`
with `embed-frontend`; `--check-openapi` subset gate (vs full
`just openapi-check`); media tools cached + digest-checked; tarball
version from `GITHUB_REF_NAME` with `0.0.0` fallback; `gh release create
--notes ""` with no sha256 and no SBOM.

Gaps:

- G1 — no sha256 checksums published alongside the tarballs.
- G2 — no SBOM and no attestation (`id-token` permission missing).
- G3 — release notes are empty (`--notes ""`).
- G4 — no version cross-check: Cargo `0.1.0` vs frontend `2.1.0` vs tag are
  never compared.
- G5 — no `concurrency` block; overlapping release runs can interleave.
- G6 — cache access: `cache-mode: none` is the real, effective workflow key
  (GitHub docs; zizmor 1.31 suppresses `cache-poisoning` when it is set). Keep
  it and drop the redundant setup-node `cache` input.
- G7 — `contents: write` with no `environment` protection on the publish step.
- G8 — reusable-workflow ref form: `uses: $/.github/workflows/codeql.yml` is
  GitHub's recommended self-repository syntax (2026-07-30) and zizmor's
  `self-repository` audit enforces it; `./...` is flagged. No change needed.
- G9 — single-arch build (x86_64 Linux only).
- G10 — subset OpenAPI gate (`--check-openapi` only) instead of the full
  `just openapi-check`.

## Strategy options

(a) Minimal hardening in the current workflow: fix the ref, add concurrency,
publish sha256, fill in notes by hand per release.

(b) Tag-check + curated `CHANGELOG.md` (Unreleased section, AI-assisted from
`.plan/` + PR descriptions) + sha256 + concurrency + reusable-ref fix.

(c) Full supply-chain posture: SLSA attestation + SBOM + multi-arch builds +
environment protection on the publish job.

Recommendation (phased, settled 2026-11-04): phase 0 — correctness (fix
reusable ref, concurrency, `cache-mode` comment or removal, version
cross-check where the tag drives and Cargo/frontend mismatch fails); phase 1 —
integrity (sha256 checksums now + a curated `CHANGELOG.md` whose tag section
drives release notes); phase 2 — supply-chain deferred (SBOM + attestation
wait until phases 0–1 have shipped at least one tagged release). See Interview
for what is settled vs still open.

Rejected / drawbacks: jumping straight to (c) adds provenance machinery to a
workflow that has never run once — untestable weight. Staying at (a) leaves
version truth and the changelog manual, which drifts under release pressure.
Multi-arch in phase 0 doubles build/test cost before single-arch release is
proven.

Settled 2026-12-08: git-cliff is dropped. The history contains the squashed
urocissa import and later upstream merges, so a generated commit dump is not a
meaningful "changes on top of the fork" delta. `CHANGELOG.md` is curated: an
`## [Unreleased]` section accumulates changes (drafted by AI from `done` plan
files and merged PR descriptions), and the release step extracts the tag's
section. git-cliff is not used.

## Steps

0. Version alignment (prerequisite for the cross-check): backend `Cargo.toml`
   stays `0.1.0`; set `frontend/package.json` to `0.1.0` (from `2.1.0`) and
   refresh `package-lock.json`. The tag is `0.1.0` — no `v` prefix, because
   `on.push.tags` is `[0-9]*`. Regenerate OpenAPI/docs after the manifest
   change.
1. Phase 0 correctness, `.github/workflows/release.yml` only: keep the
   `uses: $/.github/workflows/codeql.yml` self-repository ref (zizmor
   `self-repository`); add a top-level `concurrency` block cancelling
   superseded release runs; keep `cache-mode: none` (the effective cache
   kill-switch) and drop the redundant setup-node `cache` input so no shared
   cache feeds a published artifact (zizmor `cache-poisoning`); add a version
   cross-check step — the tag drives the version, fail on any Cargo
   (`Cargo.toml`) vs frontend (`package.json`) vs tag mismatch (no `0.0.0`
   silent fallback).
2. Phase 1 integrity, `release.yml` + `docs/linux.md` + curated
   `CHANGELOG.md`: generate `sha256sums.txt` over both tarballs, upload it as
   an artifact and attach it to the release; extract the tag's section from
   `CHANGELOG.md` as the release notes (`--notes-file`, never `--notes ""`);
   document the checksum verification step in `docs/linux.md`. The tag's
   section must exist before the tag is pushed; the extraction step fails if
   it does not. First tag is `0.1.0` (no `v` prefix, matching
   `on.push.tags: [0-9]*`).
3. Phase 2 supply-chain (deferred), `release.yml`: add `id-token:
write`, emit an SBOM and build attestation. Explicitly out of
   phases 0–1; starts only after one tagged release has shipped on
   the phase 0+1 workflow.
4. Gate review: `zizmor` clean on the workflow, YAML lint (`actionlint` if
   available, else `yamllint`), and `grep` transcripts showing the old failure
   modes gone (malformed `uses:`, `--notes ""`, `0.0.0` fallback without
   check).

Out of scope: Docker image provenance and dependency centralization (separate
plan).

## Done criteria

- `zizmor` reports no findings on `release.yml`.
- Workflow YAML lint passes (`actionlint` if available, else `yamllint`).
- `grep` transcripts attached to the change: self-repository ref is `$/`, no
  `--notes ""`, version check present, sha256 step present, changelog section
  extraction present.
- No tag was pushed to verify (dry-run / lint only).

## Verification

- `just plan-lint` (frontmatter gate for this file).
- `actionlint` if available, otherwise `yamllint`, on the edited workflow —
  run at implementation time, not here.
- Explicitly out: pushing a tag to exercise the workflow for real.

## Interview

Settled 2026-11-04:

- Version source of truth: tag drives everything; cross-check fails on
  Cargo/frontend mismatch.
- Changelog: curated `CHANGELOG.md` with an `## [Unreleased]` section that
  accumulates changes (AI-drafted from `done` plans and merged PR
  descriptions); release notes are the tag's section, never `--notes ""`.
  Superseded 2026-12-08 by the curated approach (git-cliff dropped).
- SBOM/attestation: deferred to phase 2; phase 1 ships checksums now.

Still open:

1. Stay single-arch (x86_64) for the first hardened release, or add aarch64
   from the start?
2. Environment protection on the publish step: required reviewers / deploy
   environment, or keep `contents: write` unguarded?
