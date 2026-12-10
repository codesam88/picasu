#!/usr/bin/env bash
# Partitioned inductive-invariant check — thin driver over run-rung.sh.
#
# The protocol composes the same verification conditions as one full check:
#   - "no-deadlock": true (consecution quantifies over arbitrary
#     I-states; deadlock detection is meaningless there),
#   - VC batches, expanded to one VC per rung,
#   - transition partitions covering every transition index,
#   - the composed verdict = every VC holds over every partition.
# run-rung.sh owns config generation and validation, a fresh server, one
# client invocation, strict verdict classification and one ledger row.
# This script only chooses the VC/partition grid.
#
# Usage: partitioned-typeok.sh [invariant]   # default TypeOK
# The old port and worker arguments are retired: the runner picks a free
# port and enforces one solver at a time.
set -u

HERE=$(cd "$(dirname "$0")" && pwd)
INV=${1:-TypeOK}
if [ $# -gt 1 ]; then
  echo "partitioned-typeok: port argument is obsolete; the runner picks a free port" >&2
fi
WORKERS=${3:-${WORKERS:-1}}
case "$WORKERS" in
  ''|*[!0-9]*) echo "partitioned-typeok: WORKERS must be a non-negative integer" >&2; exit 2 ;;
esac
if [ "$WORKERS" -gt 1 ]; then
  echo "partitioned-typeok: WORKERS>1 is unsupported — run-rung.sh enforces a single solver" >&2
  exit 2
fi
LEDGER=${RUNG_LEDGER:-$HERE/runs.tsv}
export RUNG_LEDGER="$LEDGER"

# VC batches in the invariant's flattened top-level conjunct order
# (VCGen distributes nested vals and forall bodies). ALWAYS verify the
# count against the server log's "VCGen produced N" before extending.
BATCHES=("0|1" "2" "3" "4|5" "6|7" "8|9" "10|11" "12|13" "14")
case "$INV" in
  TypeOK) ;;
  Round1) BATCHES+=("15|16" "17|18" "19") ;;
  Round2) BATCHES+=("15|16" "17|18" "19" "20|21" "22|23" "24") ;;
  Round3) BATCHES+=("15|16" "17|18" "19" "20|21" "22|23" "24" "25" "26" "27") ;;
  Round4) BATCHES+=("15|16" "17|18" "19" "20|21" "22|23" "24" "25" "26" "27"
                    "28" "29" "30" "31" "32" "33" "34") ;;
  *) echo "unknown invariant '$INV': extend BATCHES to cover its top-level conjuncts" >&2; exit 2 ;;
esac

# Transition partitions, generated as batch ranges by the runner and
# validated by check-filter.sh on every rung (whole-word match, no gaps).
PARTITIONS=("0:185" "186:371")

STAMP=$(date -u +%Y%m%dT%H%M%SZ)
for b in "${BATCHES[@]}"; do
  IFS='|' read -ra vcs <<< "$b"
  for part in "${PARTITIONS[@]}"; do
    for vc in "${vcs[@]}"; do
      echo "RUN $INV vc=$vc t=$part"
      RUNG_INVARIANT="$INV" RUNG_IND_INVARIANT="$INV" \
        RUNG_ID="partitioned-$INV-vc$vc-t${part/:/-}-$STAMP" \
        bash "$HERE/run-rung.sh" "$vc" "$part" || true
    done
  done
done
echo "partitioned-typeok: verdicts recorded in $LEDGER"
