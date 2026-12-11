#!/usr/bin/env bash
# Execution monitor for an Apalache checker run: samples the server's RSS
# and free memory every 5 s and emits a MARKER line whenever the server
# log's execution phase changes (VCGen, per-invariant holds, phase
# transitions), so memory growth is attributable to check phases.
# Usage: monitor-loop.sh <server_pid> <port> <run_log> <out_file> <server_log>
# Terminates when the run log carries its "exit:" line.
set -u
JPID=$1
PORT=$2
RUNLOG=$3
OUT=$4
SRVLOG=${5:-$(dirname "$RUNLOG")/server-$PORT.log}
: > "$OUT"
last_state=""
while true; do
  r=$(ps -o rss= -p "$JPID" 2>/dev/null | tr -d ' ')
  marker=$(tail -20 "$SRVLOG" 2>/dev/null | grep -oE 'Step [0-9]+: picking a transition out of [0-9]+|State [0-9]+: Checking [0-9]+ state invariants|State [0-9]+: state invariant [0-9]+ (holds|violated)|holds in the initial state|preserves the inductive invariant|VCGen produced [0-9]+|The outcome is: [A-Za-z]+|BoundedChecker|TransitionFinderPass|PreprocessingPass' | tail -1)
  ts=$(date +%H:%M:%S)
  if [ "$marker" != "$last_state" ]; then
    echo "$ts rss_kb=$r free_gb=$(free -g | sed -n 2p | awk '{print $7}') MARKER: $marker" >> "$OUT"
    last_state="$marker"
  else
    echo "$ts rss_kb=$r" >> "$OUT"
  fi
  grep -q '^exit:' "$RUNLOG" 2>/dev/null && break
  sleep 5
done
