#!/usr/bin/env bash
# Partitioned inductive-invariant check for the inductive lane.
#
# quint verify --inductive-invariant cannot run the full 372-transition
# consecution in one request (two checker-side resource failures: quint
# runs the deadlock check in inductive mode, and the single-run
# full-transition-set form grows unboundedly — see
# .plan/quint-inductive-proof.md, "Resource calibration"). The protocol
# composes the same verification conditions soundly:
#
#   - `"no-deadlock": true` (consecution quantifies over arbitrary
#     I-states; deadlock detection is meaningless there),
#   - VC batches via search.invariantFilter,
#   - transition partitions via search.transitionFilter (each partition
#     ≤362 transitions; every partition rung measured flat),
#   - the composed verdict = every VC of the invariant holds over every
#     transition; each partition rung is individually recorded.
#
# Usage:
#   partitioned-typeok.sh [invariant] [port] [workers]
#
# With no arguments it checks TypeOK (the 15-domain floor). Round runs
# pass their checked invariant, e.g. Round1. WORKERS>1 splits the batch
# list across that many servers (ports auto-selected) and runs them
# concurrently at nice 10 (each run is single-core, RSS ≤ ~5 GB; 4
# workers measured ~18 GB free remaining on a 62 GB host with ~22 GB
# baseline usage — 4 is the practical default).
set -u

HERE=$(cd "$(dirname "$0")" && pwd)
SPEC=$HERE/../inductive-proof.qnt
LANE_DIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}
LOGDIR=$LANE_DIR/logs
INV=${1:-TypeOK}
PORT=${2:-auto}
WORKERS=${3:-${WORKERS:-1}}
SERVER=$HERE/apalache-server.sh

# VC batches: in the invariant's top-level conjunction order (VCGen
# flattens nested vals and distributes a forall over a conjunctive
# body — the filter indexes the flattened top-level conjuncts,
# 0-based). TypeOK flattens to 15 domain conjuncts; Round1 = TypeOK
# and KeyCoherent flattens to 20 (MetadataKeyCoherent's two
# implications are VCs 17 and 18, IdBudget is VC 19); Round2 = Round1
# and the reachability rows + album coherence flattens to 25; Round3 =
# Round2 and the guard-support group flattens to 28; Round4 = Round3
# and the seven goal-directed quiescence-gated aspects flattens to 35
# (VCs 28..34, one per aspect; the aspect bodies are helper defs, which
# VCGen does not distribute).
# ALWAYS verify the count against the server log's "VCGen produced N"
# and extend the batches to cover every index.
BATCHES=("0|1" "2" "3" "4|5" "6|7" "8|9" "10|11" "12|13" "14")
case "$INV" in
  TypeOK) ;;
  Round1) BATCHES+=("15|16" "17|18" "19") ;;
  Round2) BATCHES+=("15|16" "17|18" "19" "20|21" "22|23" "24") ;;
  Round3) BATCHES+=("15|16" "17|18" "19" "20|21" "22|23" "24" "25" "26" "27") ;;
  Round4) BATCHES+=("15|16" "17|18" "19" "20|21" "22|23" "24" "25" "26" "27"
                    "28" "29" "30" "31" "32" "33" "34") ;;
  *) echo "unknown invariant '$INV': extend BATCHES to cover its top-level conjuncts"; exit 2 ;;
esac

# Verdict classifier: an [ok] is only OK when the checker actually
# explored executions. Vacuity (ExecutionsTooShort), deadlocks,
# counterexamples and checker deaths are distinct classes — never
# collapse them into green.
verdict_of() { # client_log server_log
  local f=$1 slog=$2
  if grep -qE 'ExecutionsTooShort|All executions are shorter' "$f" "$slog" 2>/dev/null; then
    echo VACUOUS
  elif grep -q 'Found an issue' "$f" 2>/dev/null; then
    echo VIOLATED
  elif grep -qE 'Connection dropped|RST_STREAM|out of heap' "$f" 2>/dev/null; then
    echo DIED
  elif grep -qE 'reached a deadlock' "$f" 2>/dev/null; then
    echo DEADLOCK
  elif grep -q 'No violation found' "$f" 2>/dev/null; then
    echo OK
  else
    echo NO-VERDICT
  fi
}

SUM=$LOGDIR/partitioned-$INV-$(date +%Y%m%d-%H%M).tsv
: > "$SUM"

# Transition partitions: GENERATED from ranges (hand-written regexes
# missed indices 1–9 once and cost weeks). Admits step 0 (the Init
# transition) and enumerates every transition index in the range —
# no gaps by construction.
gen_filter() { # start end  (inclusive; 0 admits the Init transition AND transition 0 at step 1)
  local s=$1 e=$2 terms=() t
  if [ "$s" -eq 0 ]; then terms+=("0->.*"); else terms+=("0->(0)"); fi
  for t in $(seq "$s" "$e"); do terms+=("1->$t"); done
  # alternation must be '|'-joined: matches() requires the whole word to
  # match, and a space-joined list silently rejects every word (the
  # t10/M2b TooShort class).
  local IFS='|'
  echo "(${terms[*]})"
}
P1=$(gen_filter 0 185)    # step 0 + transitions 0..185
P2=$(gen_filter 186 371)  # transitions 186..371

# Filter validation: prove every intended transition word matches the
# filter WHOLE (java Pattern.matches semantics) before burning rung time.
# The defect class is a syntactically plausible filter that silently
# rejects everything (round-4 P1/P2; the space-joined gen_filter) — both
# reproduced here as failing shapes.
CHECKF=$HERE/check-filter.sh
for part in "$P1:0:185" "$P2:186:371"; do
  TF=${part%%:*}; rest=${part#*:}; s=${rest%%:*}; e=${rest##*:}
  echo "TF[$s..$e]=$TF"
  if ! bash "$CHECKF" "$TF" "$s" "$e"; then
    echo "SERIES INVALID: transition filter does not cover its range"
    exit 1
  fi
done
# invariantFilter words are "$stepNo->state$no" (e.g. 1->state3); the
# batch string is a regex over the indices — validate the first and last
# index of each batch.
for b in "${BATCHES[@]}"; do
  first=${b%%|*}; last=${b##*|}
  inv_pat="1->state($b)"
  for i in "$first" "$last"; do
    w="1->state$i"
    if [[ ! "$w" =~ $inv_pat ]]; then
      echo "SERIES INVALID: invariantFilter does not match word $w (batch $b)"
      exit 1
    fi
  done
done
echo "FILTERS VALIDATED"

run_worker() {
  local wid=$1; shift
  local port=$1; shift
  local batches=("$@")
  for b in "${batches[@]}"; do
    for pi in 1 2; do
      if [ "$pi" = 1 ]; then TF=$P1; else TF=$P2; fi
      CFG=$LANE_DIR/apalache-$(basename "$INV")-w$wid-b${b//|/-}-p${pi}.json
      printf '{\n  "checker": {\n    "no-deadlock": true,\n    "tuning": {\n      "search.invariantFilter": "1->state(%s)",\n      "search.transitionFilter": "%s"\n    }\n  }\n}\n' "$b" "$TF" > "$CFG"
      name="partitioned-$(basename "$INV")-w$wid-vc${b//|/-}-p${pi}"
      echo "RUN $name (VCs $b, partition $pi)"
      "$SERVER" run "$name" "$SPEC" "$port" \
        --main inductive_proof \
        --init initCompletion --step stepCompletion \
        --invariant "$INV" --backend apalache --inductive-invariant "$INV" \
        --apalache-config "$CFG"
      rc=$?
      slog="$LOGDIR/server-$port.log"
      verdict=$(verdict_of "$LOGDIR/$name.log" "$slog")
      echo -e "$b\t$pi\t$rc\t$verdict" >> "$SUM"
    done
  done
}

# Script-hash guard: tools edited while a series runs shift bash's
# parse offset mid-execution (observed twice). Record the hashes; the
# parent re-checks after the series.
sha256sum "$HERE"/*.sh > "$LOGDIR/series-$INV-shas.txt"

# Control rung: the protocol selftest must be green on one of the
# series' servers before any model rung is trusted — the positive
# negative-control (a known-false invariant that must be detected,
# a passing shape, and the broken-filter shape classifying VACUOUS).
if ! bash "$HERE/protocol-selftest.sh" "${PORTS[0]:-$PORT}"; then
  echo "SERIES INVALID: protocol selftest failed — no model rung is trusted"
  exit 1
fi

if [ "$WORKERS" -le 1 ]; then
  if [ "$PORT" = "auto" ]; then
    PORT=$("$SERVER" find-ports 1)
  fi
  # The selftest starts/stops a dedicated server on the same port;
  # re-verify liveness before the model rungs.
  ALLOW_CONCURRENT=1 MIN_FREE_GB=12 "$SERVER" start "$PORT" > /dev/null 2>&1
  run_worker 0 "$PORT" "${BATCHES[@]}"
else
  ALLOW_CONCURRENT=1
  export ALLOW_CONCURRENT
  MIN_FREE_GB=12
  # Auto-select free ports (random range, availability-probed) when the
  # caller passes "auto"; otherwise use the given base + consecutive.
  if [ "$PORT" = "auto" ]; then
    read -a PORTS <<< "$("$SERVER" find-ports "$WORKERS")" || { echo "port selection failed"; exit 1; }
  else
    PORTS=()
    for w in $(seq 0 $((WORKERS - 1))); do PORTS+=($((PORT + w))); done
  fi
  # Split the batch list across WORKERS servers.
  declare -a pids=()
  for w in $(seq 0 $((WORKERS - 1))); do
    port_w=${PORTS[$w]}
    "$SERVER" stop "$port_w" > /dev/null 2>&1
    ALLOW_CONCURRENT=1 MIN_FREE_GB=12 "$SERVER" start "$port_w" || exit 1
    sl=$((w * ${#BATCHES[@]} / WORKERS))
    el=$(((w + 1) * ${#BATCHES[@]} / WORKERS))
    slice=("${BATCHES[@]:$sl:$((el - sl))}")
    [ ${#slice[@]} -gt 0 ] || continue
    run_worker "$w" "$port_w" "${slice[@]}" &
    pids+=($!)
  done
  for p in "${pids[@]}"; do wait "$p"; done
  for port_w in "${PORTS[@]}"; do
    "$SERVER" stop "$port_w" > /dev/null 2>&1
  done
  # Post-series integrity: the tools must be unchanged since the start.
  if ! sha256sum --check --quiet "$LOGDIR/series-$INV-shas.txt" 2>/dev/null; then
    echo "WARNING: tool scripts changed during the series (concurrent edit) — re-verify affected rungs"
  fi
fi
echo "summary: $SUM"
cat "$SUM"
