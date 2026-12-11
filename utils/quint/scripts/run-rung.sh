#!/usr/bin/env bash
# run-rung.sh — run exactly one checker rung deterministically, end to end.
#
# A rung is one Apalache check of one invariant VC (invariantFilter
# 1->state(VC)) over one transition batch (transitionFilter), on a fresh
# stock Apalache server. The runner owns the whole lifecycle: single-solver
# preflight, deterministic config generation + validation, fresh server
# start/stop, one `quint verify` invocation, immediate ITF preservation,
# strict verdict classification, and exactly one ledger row.
#
# Usage:
#   run-rung.sh <VC> <BATCH start:end> [extra quint verify args...]
#
# Model selection (env; defaults are the Round-2 campaign values):
#   RUNG_SPEC=../inductive/inductive-proof.qnt
#   RUNG_MAIN=inductive_proof   RUNG_INIT=initCompletion
#   RUNG_STEP=stepCompletion    RUNG_INVARIANT=Round2
#   RUNG_IND_INVARIANT=$RUNG_INVARIANT   RUNG_MAX_STEPS=2
# Runtime:
#   RUNG_HEAP=8g  RUNG_TIMEOUT=<seconds>  RUNG_PORT=<free>
#   RUNG_ID=<derived from spec/VC/batch>  RUNG_LEDGER=scripts/runs.tsv
#   RUN_RUNG_FORCE=1   # bypass the single-solver preflight (testing only)
#
# Verdict classes and their exact defining strings are documented in
# PIPELINE.md; do not add classes here without updating that file.
set -u

HERE=$(cd "$(dirname "$0")" && pwd)
LANE_DIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}
LOGDIR=$LANE_DIR/logs
PROBE=$LANE_DIR/probe
DISK_TMP=$LANE_DIR/tmp
CHECKF=$HERE/check-filter.sh
APALACHE_MC=${APALACHE_MC:-$HOME/.quint/apalache-dist-0.62.4/apalache/bin/apalache-mc}
APALACHE_DIST=${APALACHE_DIST:-0.62.4}
JRE_BIN=$HOME/.quint/jre/bin

SPEC=${RUNG_SPEC:-$HERE/../inductive/inductive-proof.qnt}
MAIN=${RUNG_MAIN:-inductive_proof}
INIT=${RUNG_INIT:-initCompletion}
STEP=${RUNG_STEP:-stepCompletion}
INV=${RUNG_INVARIANT:-Round2}
IND=${RUNG_IND_INVARIANT:-$INV}
MAX_STEPS=${RUNG_MAX_STEPS:-2}
HEAP=${RUNG_HEAP:-8g}
RUN_TIMEOUT=${RUNG_TIMEOUT:-3600}
LEDGER=${RUNG_LEDGER:-$HERE/runs.tsv}

usage() {
  sed -n '2,25p' "$0" | sed 's/^# \{0,1\}//'
  exit 2
}

[ $# -ge 2 ] || usage
VC=$1
BATCH=$2
shift 2
EXTRA_ARGS=("$@")

case "$VC" in
  ''|*[!0-9]*) echo "run-rung: VC must be a non-negative integer, got '$VC'" >&2; exit 2 ;;
esac
case "$BATCH" in
  *:*)
    B_START=${BATCH%%:*}
    B_END=${BATCH#*:}
    ;;
  *)
    echo "run-rung: BATCH must be '<start>:<end>', got '$BATCH'" >&2; exit 2
    ;;
esac
case "$B_START" in ''|*[!0-9]*) echo "run-rung: bad batch start '$B_START'" >&2; exit 2 ;; esac
case "$B_END" in ''|*[!0-9]*) echo "run-rung: bad batch end '$B_END'" >&2; exit 2 ;; esac
if [ "$B_START" -gt "$B_END" ]; then
  echo "run-rung: batch start $B_START > end $B_END" >&2; exit 2
fi

[ -f "$SPEC" ] || { echo "run-rung: spec not found: $SPEC" >&2; exit 2; }
[ -x "$APALACHE_MC" ] || { echo "run-rung: apalache-mc not executable: $APALACHE_MC" >&2; exit 2; }
[ -x "$CHECKF" ] || { echo "run-rung: missing validator: $CHECKF" >&2; exit 2; }
[ -x "$JRE_BIN/java" ] || { echo "run-rung: no JRE at $JRE_BIN" >&2; exit 2; }

mkdir -p "$LOGDIR" "$PROBE" "$DISK_TMP"

# ---------------------------------------------------------------------------
# 1. Single-solver preflight (campaign-status.sh-equivalent logic inline).
# ---------------------------------------------------------------------------
if [ "${RUN_RUNG_FORCE:-0}" != "1" ]; then
  blocked=0
  if pgrep -f "apalache.jar" >/dev/null 2>&1; then
    echo "REFUSING: another apalache solver is running:" >&2
    pgrep -af "apalache.jar" | head -5 >&2
    blocked=1
  fi
  if pgrep -f "quint verify" >/dev/null 2>&1; then
    echo "REFUSING: another quint verify client is running:" >&2
    pgrep -af "quint verify" | grep -v grep | head -5 >&2
    blocked=1
  fi
  if [ "$blocked" -eq 1 ]; then
    echo "run-rung: set RUN_RUNG_FORCE=1 only for an explicitly logged, isolated test." >&2
    exit 3
  fi
fi

# Disk-backed temp only; a tmpfs TMPDIR would move the solver working set
# into RAM (the apalache-server.sh preflight enforces the same rule).
if ! df --output=fstype "$DISK_TMP" 2>/dev/null | tail -1 | grep -qE "ext[234]|xfs|btrfs|zfs"; then
  echo "run-rung: TMPDIR $DISK_TMP is not on a disk filesystem" >&2
  exit 3
fi

choose_port() {
  local p
  for _ in $(seq 1 400); do
    p=$((20000 + RANDOM % 40000))
    if ss -tln 2>/dev/null | awk '{print $4}' | grep -qE ":$p$"; then
      continue
    fi
    # Do not clobber a historical server log for a dead port.
    [ -e "$LOGDIR/server-$p.log" ] && continue
    echo "$p"; return 0
  done
  return 1
}
if [ -n "${RUNG_PORT:-}" ]; then
  PORT=$RUNG_PORT
  if ss -tln 2>/dev/null | awk '{print $4}' | grep -qE ":$PORT$"; then
    echo "run-rung: requested port $PORT is already in use" >&2; exit 3
  fi
else
  PORT=$(choose_port) || { echo "run-rung: no free port found" >&2; exit 3; }
fi

# ---------------------------------------------------------------------------
# 2. Deterministic config generation + validation.
# ---------------------------------------------------------------------------
SPEC_BASE=$(basename "$SPEC" .qnt)
RUNG_BASE="$SPEC_BASE-vc$VC-t$B_START-$B_END"
RUNG_ID=${RUNG_ID:-$RUNG_BASE}
STAMP=$(date -u +%Y%m%dT%H%M%SZ)
STEM="$RUNG_ID-$STAMP"
CFG="$PROBE/cfg-$STEM.json"
TF="(0->.*|$(seq "$B_START" "$B_END" | sed 's/^/1->/' | paste -sd'|'))"

printf '{\n  "checker": {\n    "no-deadlock": true,\n    "tuning": {\n      "search.invariantFilter": "1->state(%s)",\n      "search.transitionFilter": "%s"\n    }\n  }\n}\n' \
  "$VC" "$TF" > "$CFG"

if ! python3 -c 'import json,sys; json.load(open(sys.argv[1]))' "$CFG" >/dev/null 2>&1; then
  echo "run-rung: generated config is not valid JSON: $CFG" >&2
  rm -f "$CFG"; exit 4
fi
if ! bash "$CHECKF" "$TF" "$B_START" "$B_END" >/dev/null; then
  echo "run-rung: FILTER-INVALID for batch $B_START:$B_END" >&2
  bash "$CHECKF" "$TF" "$B_START" "$B_END" >&2
  rm -f "$CFG"; exit 4
fi
CFG_SHA=$(sha256sum "$CFG" | cut -d' ' -f1)

# ---------------------------------------------------------------------------
# 3. Run-record identity.
# ---------------------------------------------------------------------------
REPO=$(git -C "$HERE" rev-parse --show-toplevel 2>/dev/null || true)
if [ -n "$REPO" ]; then
  SPEC_HASH=$(git -C "$REPO" hash-object -- "$SPEC" 2>/dev/null || sha256sum "$SPEC" | cut -d' ' -f1)
  HEAD_SHA=$(git -C "$REPO" rev-parse --short HEAD 2>/dev/null || echo "?")
  if git -C "$REPO" ls-files --error-unmatch "$SPEC" >/dev/null 2>&1; then TRACKED=tracked; else TRACKED=untracked; fi
else
  SPEC_HASH=$(sha256sum "$SPEC" | cut -d' ' -f1)
  HEAD_SHA="?"
  TRACKED=unknown
fi
QUINT_VER=$(quint --version 2>/dev/null | head -1 | tr -d '\n')

# ---------------------------------------------------------------------------
# 4. Fresh stock server, one client invocation, then stop the server we made.
# ---------------------------------------------------------------------------
CLIENT_LOG="$PROBE/$STEM.log"
SERVER_LOG="$LOGDIR/server-$PORT.log"
SERVER_PID=""
SERVER_DIR=""
# shellcheck disable=SC2329  # invoked via the trap below
cleanup() {
  if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" 2>/dev/null
    for _ in $(seq 1 20); do
      kill -0 "$SERVER_PID" 2>/dev/null || break
      sleep 1
    done
    kill -0 "$SERVER_PID" 2>/dev/null && kill -9 "$SERVER_PID" 2>/dev/null
  fi
}
trap cleanup EXIT INT TERM

echo "run-rung: rung=$RUNG_ID port=$PORT heap=$HEAP spec=$SPEC vc=$VC batch=$B_START:$B_END" >&2

# Lane pin: oopsla19 only. The stock server's global default is already
# oopsla19 (probe/cfg-server.json), but assert it explicitly per rung so a
# future config change fails loudly instead of silently flipping lanes.
LANE_PIN="$PROBE/cfg-server.json"
if [ "$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("checker",{}).get("smt-encoding","?"))' "$LANE_PIN" 2>/dev/null)" != "oopsla19" ]; then
  echo "run-rung: REFUSING — lane pin broken: $LANE_PIN is not oopsla19" >&2
  exit 5
fi
ENC_LINE="smt=oopsla19"

# `exec` through apalache-mc keeps one PID (java), so $! is the process to stop.
# nice -n 10: long solver runs stay preemptible (was dropped in the
# exec-conversion; restored — all pre-runner lane servers ran niced).
( cd "$PROBE" && \
  PATH="$JRE_BIN:$PATH" TMPDIR="$DISK_TMP" JVM_ARGS="-Xmx$HEAP -Xms2g" \
  exec nice -n 10 "$APALACHE_MC" --config-file="$LANE_PIN" server --port="$PORT" ) > "$SERVER_LOG" 2>&1 &
SERVER_PID=$!

READY=0
for _ in $(seq 1 120); do
  if grep -aq "The Apalache server is running on port $PORT" "$SERVER_LOG" 2>/dev/null; then
    READY=1; break
  fi
  kill -0 "$SERVER_PID" 2>/dev/null || break
  sleep 1
done

SERVER_BUILD=$(grep -aoE 'APALACHE version: [^ ]+ \| build: [^ ]+' "$SERVER_LOG" 2>/dev/null | head -1 | sed 's/.*build: //')
SERVER_BUILD=${SERVER_BUILD:-?}
SERVER_DIR=$(grep -aoE '^Output directory: .*' "$SERVER_LOG" 2>/dev/null | head -1 | sed 's/^Output directory: //')

# Memory monitor: RSS + phase markers every 5 s, so a rung's peak is
# attributable to a check phase. It terminates on the client log's "exit:"
# line, which is written after the client finishes below.
: > "$CLIENT_LOG"
MEM_LOG="$LOGDIR/mem-$RUNG_ID.log"
nohup "$HERE/monitor-loop.sh" "$SERVER_PID" "$PORT" "$CLIENT_LOG" "$MEM_LOG" "$SERVER_LOG" > /dev/null 2>&1 &
MON_PID=$!

CLIENT_CMD=(quint verify "$SPEC" \
  --main "$MAIN" --init "$INIT" --step "$STEP" \
  --invariant "$INV" --inductive-invariant "$IND" \
  --max-steps "$MAX_STEPS" --backend apalache \
  --apalache-config "$CFG" --server-endpoint "localhost:$PORT")
if [ ${#EXTRA_ARGS[@]} -gt 0 ]; then CLIENT_CMD+=("${EXTRA_ARGS[@]}"); fi
CMD_STR=$(printf '%q ' "${CLIENT_CMD[@]}")

if [ "$READY" -ne 1 ]; then
  : > "$CLIENT_LOG"
  RC=99
else
  # nice -n 10 like the server: the client drives Z3-side orchestration
  # and must not starve interactive work either.
  timeout "$RUN_TIMEOUT" nice -n 10 "${CLIENT_CMD[@]}" > "$CLIENT_LOG" 2>&1
  RC=$?
fi
echo "exit:$RC" >> "$CLIENT_LOG"
kill "$MON_PID" 2>/dev/null || true

# ---------------------------------------------------------------------------
# 5. Preserve counterexamples immediately (fresh server dir is rung-unique).
# ---------------------------------------------------------------------------
ITF_PATH=""
ITF_NOTE=""
if [ -n "$SERVER_DIR" ]; then
  for _ in $(seq 1 10); do
    [ -f "$SERVER_DIR/violation1.itf.json" ] && break
    [ "$RC" -eq 99 ] && break
    sleep 1
  done
  if [ -f "$SERVER_DIR/violation1.itf.json" ]; then
    ITF_PATH="$PROBE/$STEM-violation1.itf.json"
    cp -f "$SERVER_DIR/violation1.itf.json" "$ITF_PATH"
  fi
  if [ -f "$SERVER_DIR/violation.itf.json" ]; then
    cp -f "$SERVER_DIR/violation.itf.json" "$PROBE/$STEM-violation.itf.json"
  fi
fi

# ---------------------------------------------------------------------------
# 6. Strict verdict classification. Precedence is binding; see PIPELINE.md.
# ---------------------------------------------------------------------------
OUTCOME=$(grep -aoE 'The outcome is: [A-Za-z]+' "$SERVER_LOG" 2>/dev/null | tail -1 | sed 's/.*: //')
TIMEOUT_LINE=$(grep -aF '=> TIMEOUT. Assuming it holds true' "$SERVER_LOG" 2>/dev/null | head -1)
OOM_LINE=$(grep -aE 'Ran out of heap memory|OutOfMemoryError|out of heap' "$SERVER_LOG" "$CLIENT_LOG" 2>/dev/null | head -1)
VIOL_LINE=$(grep -aE "State [0-9]+: state invariant $VC violated\." "$SERVER_LOG" 2>/dev/null | head -1)
HOLDS_LINE=$(grep -aE "State [0-9]+: state invariant $VC holds\." "$SERVER_LOG" 2>/dev/null | head -1)
STEP1_LINE=$(grep -aE 'Step 1: picking a transition out of [1-9][0-9]*' "$SERVER_LOG" 2>/dev/null | head -1)
EXEC_LINE=$(grep -aE 'The outcome is: ExecutionsTooShort' "$SERVER_LOG" 2>/dev/null | head -1)
CONN_LINE=$(grep -aE 'Connection dropped|Connection lost|UNAVAILABLE' "$CLIENT_LOG" "$SERVER_LOG" 2>/dev/null | head -1)
CLIENT_OK=0; grep -aqE '^\[ok\] No violation found' "$CLIENT_LOG" 2>/dev/null && CLIENT_OK=1
CLIENT_VIOL=0; grep -aqE '^\[violation\]|Found an issue' "$CLIENT_LOG" 2>/dev/null && CLIENT_VIOL=1

VERDICT=""
MATCH=""
NOTES=""
if [ -n "$TIMEOUT_LINE" ]; then
  VERDICT=TIMEOUT-ASSUMED; MATCH=$TIMEOUT_LINE
elif [ -n "$OOM_LINE" ]; then
  VERDICT=OOM; MATCH=$OOM_LINE
elif [ -n "$VIOL_LINE" ] || [ "$CLIENT_VIOL" -eq 1 ]; then
  VERDICT=VIOLATION
  if [ -n "$VIOL_LINE" ]; then MATCH=$VIOL_LINE; else MATCH=$(grep -aE '\[violation\]|Found an issue' "$CLIENT_LOG" | head -1); fi
  [ -n "$ITF_PATH" ] || ITF_NOTE="no-ITF-copied"
elif [ "$CLIENT_OK" -eq 1 ] && { [ -n "$EXEC_LINE" ] || [ -z "$STEP1_LINE" ]; }; then
  VERDICT=EXEC-TOO-SHORT
  MATCH=${EXEC_LINE:-"no Step 1 prepared transition"}
elif [ "$CLIENT_OK" -eq 1 ] && [ -n "$HOLDS_LINE" ]; then
  VERDICT=HOLD; MATCH=$HOLDS_LINE
elif [ -n "$CONN_LINE" ]; then
  VERDICT=CONN-DROPPED; MATCH=$CONN_LINE
else
  VERDICT=ERROR
  MATCH=$(grep -aE 'error:|Error|The outcome is:' "$SERVER_LOG" "$CLIENT_LOG" 2>/dev/null | tail -1)
  [ -n "$MATCH" ] || MATCH="see logs"
fi
[ -n "$ITF_NOTE" ] && NOTES="$ITF_NOTE;"
NOTES="${NOTES}rc=$RC;outcome=${OUTCOME:-none};step1=$([ -n "$STEP1_LINE" ] && echo yes || echo no);client_ok=$CLIENT_OK;mem=$(basename "$MEM_LOG")"
[ "$RC" -eq 124 ] && NOTES="$NOTES;client-timeout"

# ---------------------------------------------------------------------------
# 7. One TSV row.
# ---------------------------------------------------------------------------
sanitize() { printf '%s' "$1" | tr '\t\n\r' '   '; }
TS=$(date -u +%Y-%m-%dT%H:%M:%SZ)
SERVER_FIELD="quint=$QUINT_VER;stock=$APALACHE_DIST;build=$SERVER_BUILD;heap=$HEAP;port=$PORT;$ENC_LINE"
MODEL_FIELD="$SPEC@blob:$SPEC_HASH@head:$HEAD_SHA@$TRACKED"
if [ ! -s "$LEDGER" ]; then
  printf 'timestamp\trung_id\tmodel\tconfig_sha\tserver\tclient_cmd\tverdict\tclient_log\tserver_log_match\titf_path\tnotes\n' > "$LEDGER"
fi
ROW=$(printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s' \
  "$TS" "$(sanitize "$RUNG_ID")" "$(sanitize "$MODEL_FIELD")" "$CFG_SHA" \
  "$(sanitize "$SERVER_FIELD")" "$(sanitize "$CMD_STR")" "$VERDICT" \
  "$(sanitize "$CLIENT_LOG")" "$(sanitize "$SERVER_LOG :: ${MATCH:-none}")" \
  "$(sanitize "$ITF_PATH")" "$(sanitize "$NOTES")")
printf '%s\n' "$ROW" >> "$LEDGER"
printf '%s\n' "$ROW"

if [ "$VERDICT" = "HOLD" ]; then exit 0; else exit 1; fi
