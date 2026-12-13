#!/usr/bin/env bash
# Build a .deb for one target with dpkg-deb. Stages the payload with the
# generic deploy/install.sh, then adds the Debian metadata and maintainer
# scripts. Not debhelper-based, so the staging is identical across the
# distro/arch release matrix.
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: build.sh --binary <path> --version <ver> [options]

  --binary <path>    Picasu binary to package (required)
  --version <ver>    Package version (required)
  --arch <arch>      Debian architecture: amd64, arm64 (default amd64)
  --out <dir>        Output directory (default .)
  -h, --help         Show this help
EOF
}

arch=amd64
version=
binary=
out=.

while [ $# -gt 0 ]; do
    case "$1" in
        --arch) arch=${2:?--arch needs a value}; shift 2 ;;
        --version) version=${2:?--version needs a value}; shift 2 ;;
        --binary) binary=${2:?--binary needs a path}; shift 2 ;;
        --out) out=${2:?--out needs a path}; shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
done

[ -n "$binary" ] || { echo "error: --binary is required" >&2; exit 2; }
[ -n "$version" ] || { echo "error: --version is required" >&2; exit 2; }
[ -f "$binary" ] || { echo "error: binary not found: $binary" >&2; exit 2; }

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

"$repo/deploy/install.sh" --binary "$binary" --root "$stage"

mkdir -p "$stage/DEBIAN"
sed -e "s/@ARCH@/$arch/" -e "s/@VERSION@/$version/" "$here/control" > "$stage/DEBIAN/control"
install -m 0755 "$here/postinst" "$stage/DEBIAN/postinst"
install -m 0755 "$here/prerm" "$stage/DEBIAN/prerm"
install -m 0755 "$here/postrm" "$stage/DEBIAN/postrm"
install -m 0644 "$here/conffiles" "$stage/DEBIAN/conffiles"

mkdir -p "$out"
dpkg-deb --build --root-owner-group "$stage" "$out/picasu_${version}_${arch}.deb"
echo "wrote $out/picasu_${version}_${arch}.deb"
