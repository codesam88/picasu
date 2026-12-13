---
status: in-progress
type: feature
priority: medium
area: devops
---

## Problem

No Debian package: the only installs are the release tarballs and a source
build. The systemd unit exists but has no packaging and no Debian-style
`/etc/default` overrides.

## Goal

Build `.deb` packages for amd64/aarch64 on Ubuntu 24.04 and Debian 13 (trixie)
with dpkg-deb staging, published as GitHub release assets.

## Design (settled 2026-12-13)

- `deploy/` stays generic: `install.sh`, `picasu.service`, `picasu.toml`,
  `picasu.default`. `deploy/debian/` is the Debian-family packaging hook.
- Backend gets a `--config <file>` flag (the app previously only understood
  `PICASU_CONFIG_HOME`, a directory).
- `/etc/default/picasu` carries `PICASU_ENABLED` (bool), `PICASU_ARGS`,
  `PICASU_CONFIG` (file path). The unit reads it via `EnvironmentFile` and
  no-ops when `PICASU_ENABLED != true`; the package never enables the unit.
- Packaging is `dpkg-deb` staging via `deploy/install.sh --root`, not
  debhelper: identical across the distro/arch matrix and verifiable here.

## Steps

1. Backend `--config <file>` (flag, override, CLI tests). done
2. `deploy/install.sh` generic installer (staging + live). done
3. `deploy/picasu.service` + `deploy/picasu.default` (overrides, no-op gate).
   done
4. `deploy/debian/{control,conffiles,postinst,prerm,postrm,build.sh}`. done
5. `just deb-build` recipe; local `.deb` builds and stages. done
6. CI matrix (amd64/aarch64 × ubuntu-24.04/debian-trixie) + release assets.
   open
7. README systemd/package section. done
