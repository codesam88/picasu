#!/bin/bash
# campaign-status.sh — one-glance watcher for the proof campaign.
# Read-only: safe to run at any time, including mid-rung.
LANE=/home/codesam/.cache/apalache-lane
echo "===== fleet (one solver at a time is the rule) ====="
found=0
for pid in $(pgrep -f apalache.jar 2>/dev/null); do
  port=$(ss -tlnp 2>/dev/null | grep "pid=$pid," | grep -oE ":[0-9]+ " | head -1 | tr -d ': ')
  build=$(tr '\0' ' ' < /proc/$pid/cmdline 2>/dev/null | grep -oE "current-pkg|apalache-dist-[0-9.]+|apalache-fix-test/[a-z-]+" | head -1)
  rss=$(awk '/VmRSS/{printf "%.1fG", $2/1048576}' /proc/$pid/status 2>/dev/null)
  age=$(ps -o etime= -p $pid 2>/dev/null | tr -d ' ')
  echo "port=${port:-?} pid=$pid build=${build:-?} rss=$rss age=$age"
  found=1
done
[ $found -eq 0 ] && echo "(no solver running)"
echo "===== active client ====="
pgrep -af "quint verify" 2>/dev/null | sed 's/.*quint verify/quint verify/' | cut -c1-160
echo "===== newest rung (probe dir) ====="
latest=$(ls -t $LANE/probe/out-*.log 2>/dev/null | head -1)
if [ -n "$latest" ]; then
  echo "-- $latest"
  grep -aE "\[ok\]|\[violation\]|error|Connection" "$latest" | grep -av protobuf | head -3
fi
echo "===== newest server log tail ====="
slog=$(ls -t $LANE/logs/server-*.log 2>/dev/null | head -1)
if [ -n "$slog" ]; then
  echo "-- $slog"
  grep -avE "protobuf|makeExtensions|denial of service|regenerate|wishes to continue|security vulnerability" "$slog" | tail -3
fi
echo "===== box ====="
free -g | sed -n '2,3p'
echo "===== dashboard freshness (automation expired 2026-11-29; static since) ====="
ls -la --time-style=long-iso $LANE/logs/proof-dashboard.svg $LANE/logs/mem-plot.png 2>/dev/null | awk '{print $6, $7, $8}'
