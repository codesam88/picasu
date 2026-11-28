#!/usr/bin/env bash
# Summarize series-typeok.sh output: per-rung wall time, verdict, and
# memory curve statistics from the run wrapper's mem logs. Rows: rung,
# wall, verdict, peak RSS, check-window RSS (RSS at check start vs at
# the outcome marker), and a load summary across servers.
#
# Usage: series-report.sh [logdir]   (defaults to the lane log dir)
set -u
LOGDIR=${1:-$HOME/.cache/apalache-lane/logs}

# collect rung rows from every series TSV (newest first)
for tsv in $(ls -t "$LOGDIR"/series-*.tsv 2>/dev/null); do
  name=$(basename "$tsv")
  echo "== $name"
  # TSV: vc, batch, rc, wall, verdict, inv
  awk -F'\t' 'NF>=5 {
    printf "  vc=%-3s t=%-8s %6ss %-18s %s\n", $1, $2, $4, $5, $6
    n++; total+=$4+0; if ($4+0>maxw) maxw=$4+0
  } END {
    if (n>0) printf "  -- %d rungs, total %d s (%.1f min), mean %.0f s, max %.0f s\n", n, total, total/60, total/n, maxw
  }' "$tsv"
done

# per-rung memory: peak RSS and the RSS at the first/last marker
echo "== memory curves (newest mem-series-*.log)"
for m in $(ls -t "$LOGDIR"/mem-series-*.log 2>/dev/null | head -40); do
  base=$(basename "$m" .log); rung=${base#mem-}
  peak=$(grep -oE "rss_kb=[0-9]+" "$m" | awk -F= '{print $2}' | sort -n | tail -1)
  first=$(grep -oE "rss_kb=[0-9]+" "$m" | head -1 | awk -F= '{print $2}')
  # check window: RSS at the last BoundedChecker marker vs at the outcome
  atcheck=$(grep -B0 "MARKER: BoundedChecker" "$m" | tail -1 | grep -oE "rss_kb=[0-9]+" | awk -F= '{print $2}')
  [ -z "$atcheck" ] && atcheck=0
  printf "  %-28s first=%-9s atcheck=%-9s peak=%-9s KB\n" "$rung" "$first" "$atcheck" "$peak"
done

# server liveness + swap: the box has 32 GB swap; swap-absorbed peaks
# are acceptable temporarily, steady-state growth means the batch size
# or server count is wrong (the user's rule). Enumerate LISTENING java
# ports via ss (the cmdline match must be 'apalache.jar' alone:
# config-file-launched servers have options between the jar and the
# 'server' subcommand).
echo "== servers + swap"
for pid in $(pgrep -f apalache.jar); do
  port=$(ss -tlnp 2>/dev/null | grep "pid=$pid," | grep -oE ":[0-9]+ " | head -1 | tr -d ': ')
  [ -z "$port" ] && continue
  rss=$(awk '/VmRSS/{print $2}' /proc/$pid/status 2>/dev/null)
  sw=$(awk '/VmSwap/{print $2}' /proc/$pid/status 2>/dev/null)
  echo "  pid=$pid port=$port rss=${rss:-?}kB swap=${sw:-0}kB"
done
free -g | sed -n '2,3p' | awk '{print "  " $0}'
