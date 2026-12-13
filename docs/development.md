# Development

## Layout

- `backend/` — Rust server (Rocket + utoipa): HTTP API, image pipeline,
  metadata DB, file management.
- `frontend/` — Vue 3 + Vuetify + Pinia single-page app, embedded into the
  server binary for release.
- `utils/` — supporting crates: `snapfab` (fixture generator),
  `openapi-sanity`, `paste-shim`, `quint/quint-annotate`.
- `docs/` — this mdBook.
- `scripts/`, `justfile` — pinned tool installs and the dev recipes.
- `.plan/` — the project board (task notes).

## Toolchain

- **Rust** — pinned by `rust-toolchain.toml` (currently 1.100.1).
- **Node.js + npm** — frontend build; CI uses Node 24.
- **just** — the task runner; `just --list` lists every recipe.

External binaries are installed pinned and without root:

- `ffmpeg` / `ffprobe` — runtime requirement of the server (video thumbnails
  and metadata).
- `exiftool` — dev/test only (`utils/snapfab`); the server reads and writes
  metadata in-process and never spawns it.

Install `just`, then the pinned tools:

```bash
curl -sSf https://just.systems/install.sh | bash -s -- --to ~/.local/bin
just setup-dev      # install pinned tools + npm deps, enable the pre-commit hook
just install ffmpeg
just install exiftool
```

A deployment needs only ffmpeg; see the README Quick Start.

## Build, run, check

```bash
just build    # frontend + backend
just run      # build and launch against sandbox/
just check    # lint + format (backend, frontend, docs)
just test     # backend nextest + frontend vitest/playwright
```

To run against your own image folder instead of the sandbox:

```bash
PICASU_IMAGE_HOME=path/to/images ./target/debug/picasu --bootstrap-admin
```

The database and thumbnails live under `$XDG_DATA_HOME` (override with
`PICASU_DATA_HOME`); the image folder is only read.

Optional shared compile cache: `just setup-dev` writes a gitignored
`.cargo/sccache.toml` when `sccache` is on `PATH`. Install it with
`just install sccache`, then `just setup-sccache`; inspect with
`sccache --show-stats` and stop it with `sccache --stop-server` after a
toolchain bump.

## Packaging

`just deb-build <binary> <version> <arch>` builds a `.deb` with `dpkg-deb` via
`deploy/debian/build.sh`, which stages the payload with `deploy/install.sh`.
The release matrix builds amd64/arm64 packages for Ubuntu 24.04 and Debian 13.

## Updating a source checkout

```bash
git pull
just build
just run
```

## Further reading

- [design.md](design.md) — architecture and design decisions.
- [test-strategy.md](test-strategy.md) — test infrastructure.
- [config.md](config.md) — configuration reference.
- [../CONTRIBUTING.md](../CONTRIBUTING.md) — how to contribute.
