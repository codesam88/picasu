#!/usr/bin/env bash
# TypeOK preservation series: for each conjunct k and each transition
# batch, run the partitioned consecution rung (init = full TypeOK, one
# step, target state(k)) and log verdict + wall + the windowed
# invariant line. Rungs are the actual proof obligations: a green row
# discharges conjunct k's preservation over that batch's transitions
# (enabled transitions non-vacuously, SMT-proven-disabled ones
# vacuously — see the run's detailed.log for the per-transition split).
#
# Usage: series-typeok.sh <port> <vc>...          # batches fixed below
# Env:   HEAP via the server; BATCHES override (space-separated
#        "start:end" pairs).
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
PORT=$1; shift
SPEC=$HERE/../inductive-proof.qnt
SERVER=$HERE/apalache-server.sh
CHECKF=$HERE/check-filter.sh
LANE_DIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}
LOGDIR=$LANE_DIR/logs
TSV=$LOGDIR/series-$(date +%Y%m%d-%H%M).tsv
BATCHES=${BATCHES:-"0:99 100:199 200:299 300:371"}
LAST=371

mkdir -p "$LOGDIR"
: > "$TSV"
for vc in "$@"; do
  for batch in $BATCHES; do
    s=${batch%%:*}; e=${batch##*:}
    name="series-vc$vc-t$s-$e"
    # generate + validate the filter for this batch (alternation must be
    # '|'-joined; whole-word match semantics)
    TF="(0->.*|$(seq "$s" "$e" | sed 's/^/1->/' | paste -sd'|'))"
    if ! bash "$CHECKF" "$TF" "$s" "$e" > /dev/null; then
      echo "series vc=$vc batch=$s:$e FILTER-INVALID" | tee -a "$TSV"
      continue
    fi
    CFG=$LANE_DIR/series-vc$vc-$s-$e.json
    printf '{\n  "checker": {\n    "no-deadlock": true,\n    "tuning": {\n      "search.invariantFilter": "1->state(%d)",\n      "search.transitionFilter": "%s"\n    }\n  }\n}\n' "$vc" "$TF" > "$CFG"
    invlog="$LOGDIR/server-$PORT.log"
    off=$(stat -c %s "$invlog" 2>/dev/null || echo 0)
    t0=$(date +%s)
    "$SERVER" run "$name" "$SPEC" "$PORT" \
      --main inductive_proof --init initCompletion --step stepCompletion \
      --invariant "${INV:-TypeOK}" --backend apalache --inductive-invariant "${INV:-TypeOK}" \
      --max-steps 2 --apalache-config "$CFG" > "$LOGDIR/$name.out" 2>&1
    rc=$?
    wall=$(($(date +%s) - t0))
    verdict=$(grep -oE "No violation found|Found an issue|Connection dropped|out of heap|Unknown" "$LOGDIR/$name.log" 2>/dev/null | tail -1)
    [ -z "$verdict" ] && verdict=NO-VERDICT
    inv=$(tail -c +"$((off + 1))" "$invlog" 2>/dev/null | grep -oE "state invariant $vc (holds|violated)" | tail -1)
    echo -e "$vc\t$s-$e\t$rc\t${wall}s\t$verdict\t$inv" >> "$TSV"
    echo "series vc=$vc t=$s-$e rc=$rc wall=${wall}s verdict=$verdict inv='$inv'"
    # restart only if actually dead: start on an alive port spawns a
    # doomed bind-conflict process each time
    "$SERVER" status "$PORT" 2>/dev/null | grep -q ALIVE || \
      "$SERVER" start "$PORT" > /dev/null 2>&1
  done
done
echo "TSV=$TSV"
