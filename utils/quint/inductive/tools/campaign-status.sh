#!/usr/bin/env bash
# campaign-status.sh — the canonical lane/server/rung status check.
# Read-only: never starts, stops, or signals anything. Safe mid-rung.
#
# Usage:
#   campaign-status.sh              # fleet + clients + newest logs + box
#   campaign-status.sh <port>       # plus that server's verdict lines + live tail
#   campaign-status.sh --rung <id>  # plus that rung's ledger row
#
# Bare output is unchanged from the original one-glance watcher.
set -u
LANE=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}
LOGDIR=$LANE/logs
PROBE=$LANE/probe
LEDGER=${RUNG_LEDGER:-$(cd "$(dirname "$0")" && pwd)/runs.tsv}
KNOWN_MINE_PORTS="4173 4174 4175 4176 4177 4178 4179 4180 4181 4182 8950"

PORT=""; RUNG=""
while [ $# -gt 0 ]; do
  case "$1" in
    --rung) RUNG=${2:-}; [ -n "$RUNG" ] || { echo "usage: $0 [port] [--rung id]"; exit 2; }; shift 2 ;;
    -h|--help) echo "usage: $0 [port] [--rung id]"; exit 2 ;;
    *) PORT=$1; shift ;;
  esac
done

echo "===== fleet (one solver at a time is the rule) ====="
found=0
for pid in $(pgrep -f apalache.jar 2>/dev/null); do
  port=$(ss -tlnp 2>/dev/null | grep "pid=$pid," | grep -oE ":[0-9]+ " | head -1 | tr -d ': ')
  build=$(tr '\0' ' ' < /proc/$pid/cmdline 2>/dev/null | grep -oE "current-pkg|apalache-dist-[0-9.]+|apalache-fix-test/[a-z-]+" | head -1)
  rss=$(awk '/VmRSS/{printf "%.1fG", $2/1048576}' /proc/$pid/status 2>/dev/null)
  age=$(ps -o etime= -p $pid 2>/dev/null | tr -d ' ')
  echo "port=${port:-?} pid=$pid build=${build:-?} rss=${rss:-?} age=$age"
  found=1
done
[ $found -eq 0 ] && echo "(no solver running)"
echo "--- known-mine non-lane listeners (informational, never touch):"
for p in $KNOWN_MINE_PORTS; do
  if ss -tln 2>/dev/null | grep -qE ":$p "; then
    pid=$(ss -tlnp 2>/dev/null | grep ":$p " | grep -oE "pid=[0-9]+" | head -1 | cut -d= -f2)
    exe=$(readlink /proc/$pid/exe 2>/dev/null || echo "?")
    echo "port=$p pid=${pid:-?} exe=$exe (known-mine, ignore)"
  fi
done
echo "===== active client ====="
clients=$(pgrep -af "quint verify" 2>/dev/null | grep -v pgrep | grep -v "campaign-status" | sed 's/.*quint verify/quint verify/' | cut -c1-160)
[ -n "$clients" ] && echo "$clients" || echo "(no quint verify running)"
echo "===== newest rung (probe dir) ====="
latest=$(ls -t $PROBE/out-*.log $PROBE/inductive-proof-*.log 2>/dev/null | head -1)
if [ -n "$latest" ]; then
  echo "-- $latest"
  grep -aE "\[ok\]|\[violation\]|error|Connection" "$latest" | grep -av protobuf | head -3
fi
echo "===== newest server log tail ====="
slog=$(ls -t $LOGDIR/server-*.log 2>/dev/null | head -1)
if [ -n "$slog" ]; then
  echo "-- $slog"
  grep -avE "protobuf|makeExtensions|denial of service|regenerate|wishes to continue|security vulnerability" "$slog" | tail -3
fi

if [ -n "$PORT" ]; then
  echo "===== server $PORT detail ====="
  if [ -f "$LOGDIR/server-$PORT.log" ]; then
    grep -aE "APALACHE version" "$LOGDIR/server-$PORT.log" | head -1 | cut -c1-100
    echo "recent verdict lines (whole log; log path may rotate across runs):"
    grep -aE "state invariant [0-9]+ (holds|violated)|=> TIMEOUT|Ran out of heap|ExecutionsTooShort|NoError|Found [1-9]|The outcome is" "$LOGDIR/server-$PORT.log" | tail -5 | cut -c1-110
    echo "progress (whole log): transitions touched: $(grep -aoE 'Transition #[0-9]+' "$LOGDIR/server-$PORT.log" 2>/dev/null | grep -oE '[0-9]+' | sort -n | uniq | wc -l), disabled: $(grep -ac 'is disabled' "$LOGDIR/server-$PORT.log" 2>/dev/null)"
    echo "--- live tail (last 3 lines, unfiltered — the actual current position):"
    tail -3 "$LOGDIR/server-$PORT.log" | cut -c1-130
    echo "--- known-mine ports above are informational only; never infer lane state from them."
  else
    echo "(no log for port $PORT)"
  fi
fi

if [ -n "$RUNG" ]; then
  echo "===== ledger row: $RUNG ====="
  if [ -f "$LEDGER" ]; then
    row=$(grep -aF "$RUNG" "$LEDGER" | tail -1)
    if [ -n "$row" ]; then echo "$row" | tr '\t' '\n' | head -11; else echo "(rung id not in ledger)"; fi
  else
    echo "(no ledger file)"
  fi
fi

echo "===== box ====="
free -g | sed -n '2,3p'
echo "===== dashboard freshness (automation expired 2026-11-29; static since) ====="
ls -la --time-style=long-iso $LANE/logs/proof-dashboard.svg $LANE/logs/mem-plot.png 2>/dev/null | awk '{print $6, $7, $8}'
