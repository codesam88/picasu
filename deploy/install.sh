#!/usr/bin/env bash
# Picasu installer. Stages the binary, global config, /etc/default override,
# and systemd unit into a target root; on a live system it also creates the
# service user and data dir. The Debian packaging stages with --root and
# creates the user from its postinst instead.
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: install.sh --binary <path> [options]

  --binary <path>      Picasu binary to install (required)
  --root <dir>         Staging root (default /); a non-/ root only stages
                       files and touches no user or service state
  --prefix <dir>       Binary prefix (default /usr)
  --config <path>      Config file (default <root>/etc/picasu/config.toml)
  --defaults <path>    Override file (default <root>/etc/default/picasu)
  --service <path>     systemd unit (default <root>/usr/lib/systemd/system/picasu.service)
  --user <name>        Service user (default picasu)
  --group <name>       Service group (default picasu)
  --data <dir>         Data dir (default <root>/var/lib/picasu)
  --enable             systemctl enable the unit (live system only)
  --start              systemctl start the unit (live system only)
  -h, --help           Show this help
EOF
}

root=/
prefix=/usr
config=
defaults=
service=
user=picasu
group=picasu
data=
enable=0
start=0
binary=

while [ $# -gt 0 ]; do
    case "$1" in
        --binary) binary=${2:?--binary needs a path}; shift 2 ;;
        --root) root=${2:?--root needs a path}; shift 2 ;;
        --prefix) prefix=${2:?--prefix needs a path}; shift 2 ;;
        --config) config=${2:?--config needs a path}; shift 2 ;;
        --defaults) defaults=${2:?--defaults needs a path}; shift 2 ;;
        --service) service=${2:?--service needs a path}; shift 2 ;;
        --user) user=${2:?--user needs a name}; shift 2 ;;
        --group) group=${2:?--group needs a name}; shift 2 ;;
        --data) data=${2:?--data needs a path}; shift 2 ;;
        --enable) enable=1; shift ;;
        --start) start=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
done

[ -n "$binary" ] || { echo "error: --binary is required" >&2; exit 2; }
[ -f "$binary" ] || { echo "error: binary not found: $binary" >&2; exit 2; }

here=$(cd "$(dirname "$0")" && pwd)
config=${config:-$root/etc/picasu/config.toml}
defaults=${defaults:-$root/etc/default/picasu}
service=${service:-$root/usr/lib/systemd/system/picasu.service}
data=${data:-$root/var/lib/picasu}

install -Dm 0755 "$binary" "$root$prefix/bin/picasu"
install -Dm 0644 "$here/picasu.toml" "$config"
install -Dm 0644 "$here/picasu.default" "$defaults"
install -Dm 0644 "$here/picasu.service" "$service"

# A staging root (packaging) stops here; the package's postinst owns the user.
if [ "$root" != "/" ]; then
    exit 0
fi

if ! getent group "$group" >/dev/null; then
    groupadd --system "$group"
fi
if ! getent passwd "$user" >/dev/null; then
    useradd --system --gid "$group" --home-dir "$data" --shell /usr/sbin/nologin "$user"
fi
install -d -o "$user" -g "$group" -m 0750 "$data"

if command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload || true
    if [ "$enable" = 1 ]; then
        systemctl enable picasu
    fi
    if [ "$start" = 1 ]; then
        systemctl start picasu
    fi
fi
