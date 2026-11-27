#!/usr/bin/env bash
# Protocol self-test for the partitioned-checker configuration.
# Runs a dedicated Apalache server so the server log is selftest-scoped,
# then proves, in seconds, that the current filter configuration
# actually checks (not the vacuous ExecutionsTooShort green):
#   1. detecting control:  step-0 admitted + the violating transition
#      at step 1  -> the checker MUST report a violation
#   2. passing control:    step-0 admitted + the non-violating
#      transition only -> the checker MUST report no violation
#   3. classifier check:   the broken shape (no step-0) MUST be
#      classified VACUOUS (server outcome ExecutionsTooShort)
# Verdicts are classified from the dedicated server log's last
# "The outcome is:" line plus the client log's counterexample lines.
# Exit 0 iff all three hold.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
export HERE
LANE_DIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}
LOGDIR=$LANE_DIR/logs
PORT=${1:-8836}
SERVER=$HERE/apalache-server.sh
SPEC=$HERE/filtertest.qnt

mkdir -p "$LOGDIR"
export JRE_BIN="$HOME/.quint/jre/bin"
export PATH="$JRE_BIN:$PATH"
export TMPDIR="$LANE_DIR/tmp"; mkdir -p "$TMPDIR"
export JAVA_TOOL_OPTIONS="-Djava.io.tmpdir=$TMPDIR"
export ALLOW_CONCURRENT=1
export MIN_FREE_GB=10

fail=0
cleanup() { "$SERVER" stop "$PORT" > /dev/null 2>&1; }
trap cleanup EXIT

"$SERVER" start "$PORT" 12g > /dev/null || { echo "selftest: server start failed"; exit 1; }

check() { # name, filter-expr, expect (VIOLATION|OK|VACUOUS)
  local name=$1 expr=$2 expect=$3
  local cfg="$LOGDIR/selftest-$name.json"
  local f="$LOGDIR/selftest-$name.log"
  printf '{\n  "checker": {\n    "no-deadlock": true,\n    "tuning": {\n      "search.transitionFilter": "%s"\n    }\n  }\n}\n' "$expr" > "$cfg"
  "$SERVER" run "selftest-$name" "$SPEC" "$PORT" \
    --main filtertest --init init --step step \
    --invariant inv_lt2 --backend apalache --max-steps 1 \
    --apalache-config "$cfg"
  local v
  local outcome
  outcome=$(grep -oE 'The outcome is: [A-Za-z]+' "$LOGDIR/server-$PORT.log" | tail -1)
  if [ "$outcome" = "The outcome is: ExecutionsTooShort" ]; then
    v=VACUOUS
  elif grep -q 'Found an issue' "$f"; then
    v=VIOLATION
  elif [ "$outcome" = "The outcome is: NoError" ] && grep -q 'No violation found' "$f"; then
    v=OK
  elif grep -qE 'Connection dropped|RST_STREAM|out of heap' "$f"; then
    v=DIED
  else
    v=NO-VERDICT
  fi
  if [ "$v" = "$expect" ]; then
    echo "selftest $name: PASS ($v)"
  else
    echo "selftest $name: FAIL (got $v, expected $expect)"
    fail=1
  fi
}

# 1. detecting control: step-0 + the +2 transition (x reaches 2)
check detect '(0->.*|1->(1))' VIOLATION

# 2. passing control: step-0 + the +1 transition only (x reaches 1)
check pass '(0->.*|1->(0))' OK

# 3. classifier check: the broken shape (no step-0) must be VACUOUS
check vacuous '1->(1)' VACUOUS

[ $fail -eq 0 ] && echo "SELFTEST GREEN" || echo "SELFTEST RED"
exit $fail
