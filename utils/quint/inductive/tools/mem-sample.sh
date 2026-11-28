#!/usr/bin/env bash
# One memory sample of every listening Apalache server + the system,
# appended to a dated TSV. Designed to run every minute from an
# automation; feeds tools/mem-plot.py.
set -u
LOGDIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}/logs
mkdir -p "$LOGDIR"
TSV=$LOGDIR/memsample-$(date +%Y%m%d).tsv
ts=$(date +%H:%M)
read_mem() { awk '/^'"$1"':/{print $2}' /proc/$2/status 2>/dev/null; }
for pid in $(pgrep -f apalache.jar); do
  port=$(ss -tlnp 2>/dev/null | grep "pid=$pid," | grep -oE ":[0-9]+ " | head -1 | tr -d ': ')
  [ -z "$port" ] && continue
  rss=$(read_mem VmRSS $pid); sw=$(read_mem VmSwap $pid)
  avail=$(free -m | sed -n 2p | awk '{print $7}')
  sysw=$(free -m | sed -n 3p | awk '{print $3}')
  echo -e "$ts\t$port\t${rss:-0}\t${sw:-0}\t${avail:-0}\t${sysw:-0}" >> "$TSV"
done
