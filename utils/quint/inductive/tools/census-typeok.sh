#!/usr/bin/env bash
# Per-VC consecution census: measures, for each TypeOK conjunct k, whether
# its consecution over a transition set completes, and how long the
# invariant check takes. Rows land in a TSV; every rung carries the run
# wrapper's monitor and cites the server log's invariant-verdict line.
#
# Usage: census-typeok.sh <port> <vc> [<vc>...]     # sequential rungs
# Env:   TF_FILTER (default: step 0 + transition 0), HEAP via the server.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
PORT=$1; shift
SPEC=$HERE/../inductive-proof.qnt
SERVER=$HERE/apalache-server.sh
LANE_DIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}
LOGDIR=$LANE_DIR/logs
TSV=$LOGDIR/census-$(date +%Y%m%d-%H%M).tsv
TF=${TF_FILTER:-"(0->.*|1->(0))"}

# validate the transition filter against its range (transition 0 only)
bash "$HERE/check-filter.sh" "$TF" 0 0 > /dev/null || { echo "invalid TF"; exit 1; }

mkdir -p "$LOGDIR"
: > "$TSV"
for vc in "$@"; do
  name="census-vc$vc-t0"
  CFG=$LANE_DIR/census-vc$vc.json
  printf '{\n  "checker": {\n    "no-deadlock": true,\n    "tuning": {\n      "search.invariantFilter": "1->state(%d)",\n      "search.transitionFilter": "%s"\n    }\n  }\n}\n' "$vc" "$TF" > "$CFG"
  # byte offset of the server log at rung start: the invariant verdict
  # is grepped from this rung's window only (the server log accumulates
  # across requests).
  invlog="$LOGDIR/server-$PORT.log"
  off=$(stat -c %s "$invlog" 2>/dev/null || echo 0)
  t0=$(date +%s)
  "$SERVER" run "$name" "$SPEC" "$PORT" \
    --main inductive_proof --init initCompletion --step stepCompletion \
    --invariant TypeOK --backend apalache --inductive-invariant TypeOK \
    --max-steps 2 --apalache-config "$CFG" > "$LOGDIR/$name.out" 2>&1
  rc=$?
  wall=$(($(date +%s) - t0))
  verdict=$(grep -oE "No violation found|Found an issue|Connection dropped|out of heap|Unknown" "$LOGDIR/$name.log" 2>/dev/null | tail -1)
  [ -z "$verdict" ] && verdict=NO-VERDICT
  inv=$(tail -c +"$((off + 1))" "$invlog" 2>/dev/null | grep -oE "state invariant $vc (holds|violated)" | tail -1)
  echo -e "$vc\t$rc\t${wall}s\t$verdict\t$inv" >> "$TSV"
  echo "census vc=$vc rc=$rc wall=${wall}s verdict=$verdict inv='$inv'"
done
echo "TSV=$TSV"
