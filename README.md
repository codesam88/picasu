# Picasu - a filesystem-first photo gallery

_**Disclaimer** Picasu is a fully vibe-coded, experimental project.
Use at your own risk._

Picasu is a self-hosted photo gallery based on
[urocissa](https://github.com/tedsamhain/urocissa). In contrast to most
galleries (and certainly most galleries written in a modern, memory-safe
language), Picasu treats your filesystem as the source of truth - additional
database content is purely used to accelerate lookups and will be re-generated
based on filesystem updates. This results in a few desirable features:

- Launch Picasu on an existing image repo to generate an online view with paths
  mapped to Albums
- Share an image repository over the network to edit or re-arrange with
  external tools[^1], Picasu will detect and adopt the changes on the fly
- Stay in control over your files, to know what you have backed up or to move on

[^1]: Metadata is (will be) kept in XMP sidecars, which is supported by many
professional photo editing tools.

## Installation

Picasu is a single-file binary. Video processing needs `ffmpeg`/`ffprobe` on
`PATH`.

### Pre-built packages

Download the latest release from the
[releases page](https://github.com/codesam88/picasu/releases).

- `picasu-linux-<version>.tar.gz` - the server; install `ffmpeg` from your
  distribution.
- `picasu-linux-<version>-ffmpeg.tgz` - the server plus the pinned static
  ffmpeg, for hosts without a package manager.

Verify the download against the SHA256 shown next to each asset on the release
page, then run:

```bash
echo "<sha256>  picasu-linux-<version>.tar.gz" | sha256sum -c -
tar -xzf picasu-linux-<version>.tar.gz
cd picasu-linux
./picasu
```

### Build from source

```bash
git clone https://github.com/codesam88/picasu.git
cd picasu
npm ci --prefix frontend
npm run --prefix frontend build
cargo build -p picasu --features "embed-frontend auto-open-browser"
```

See [docs/development.md](docs/development.md) for layout, tools, and
dependencies.

## Quick Start

Point Picasu at an existing image folder and bootstrap the first admin:

```bash
PICASU_IMAGE_HOME=path/to/images ./picasu --bootstrap-admin
```

The image folder is only read; the database and thumbnails are created under
`$XDG_DATA_HOME` (override with `PICASU_DATA_HOME`).

### Configuration

`config.toml` is auto-created on first launch. Key settings:

| Env var                  | Config key                | Overrides                     |
| ------------------------ | ------------------------- | ----------------------------- |
| `PICASU_CONFIG_HOME`     | (location of config.toml) | Config directory              |
| `PICASU_IMAGE_HOME`      | `gallery.image_home`      | Image root                    |
| `PICASU_DATA_HOME`       | `gallery.data_home`       | Data directory                |
| `PICASU_READ_ONLY_MODE`  | `gallery.read_only_mode`  | Read-only mode                |
| `PICASU_BOOTSTRAP_ADMIN` | `gallery.bootstrap_admin` | First-time admin registration |
| `PICASU_PORT`            | `server.port`             | Listen port (default: 5673)   |
| `PICASU_ADDRESS`         | `server.address`          | Listen address (default: any) |

See [docs/config.md](docs/config.md) for the full reference.

## System service (systemd)

`.deb` packages for amd64/arm64 on Ubuntu 24.04 and Debian 13 are published
with each release, named `picasu_<version>_<arch>_<distro>.deb`. They install
`/usr/bin/picasu`, the global config `/etc/picasu/config.toml`, the override
file `/etc/default/picasu`, and the systemd unit — but do not enable or start
the service.

To enable and run it:

```bash
sudo sed -i 's/^PICASU_ENABLED=.*/PICASU_ENABLED=true/' /etc/default/picasu
sudo systemctl enable --now picasu
```

`/etc/default/picasu` carries the overrides the unit reads:

| Var             | Meaning                                              | Default                    |
| --------------- | ---------------------------------------------------- | -------------------------- |
| `PICASU_ENABLED` | `true` to serve; `false` exits immediately          | `false`                    |
| `PICASU_ARGS`    | extra command-line args passed to the binary        | (empty)                    |
| `PICASU_CONFIG`  | global config file                                  | `/etc/picasu/config.toml`  |

Without a package, the same layout installs from the unpacked release
tarball:

```bash
sudo deploy/install.sh --binary picasu-linux/picasu
```

`deploy/install.sh` puts the binary in `/usr/bin`, the config and override
file in `/etc`, and the unit in `/usr/lib/systemd/system`, and creates the
`picasu` user and `/var/lib/picasu`. Point `gallery.image_home` at the photo
library and add that path to the unit's `ReadWritePaths`.

## Development & Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to contribute, and the
[development guide](docs/development.md) for the project layout, toolchain,
dependencies, and day-to-day commands.

First-time setup on a fresh clone:

```bash
just setup-dev    # install tooling + npm deps, enable the pre-commit hook
```

`setup-dev` enables the `.githooks/pre-commit` hook via
`git config core.hooksPath .githooks`; it regenerates derived docs and runs
format/lint plus targeted checks on the staged areas before every commit.

Picasu aims to maximally leverage best practice development and validation
infrastructure. Since everything is vibe-coded nowadays, the strategy is to
cover all major features with end-to-end tests, as well as self-tests and
negative tests for the test-infrastructure itself. For more details check
[docs/design.md](docs/design.md) and
[docs/test-strategy.md](docs/test-strategy.md).

## License

MIT — see [LICENSE](LICENSE). Picasu is based on urocissa by
[hsa00000](https://github.com/hsa00000), also MIT-licensed.
