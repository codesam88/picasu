#!/usr/bin/env bash
# Validate an Apalache transition filter against the transition range it
# is meant to admit. Catches the "syntactically plausible filter that
# silently rejects every word" defect class (round-4 P1/P2, the
# space-joined gen_filter) BEFORE a rung burns an hour producing a
# filtered-vacuous green.
#
# Apalache's FilteredTransitionExecutor keeps a transition only if the
# word "$stepNo->$transitionNo" is matched WHOLE by the filter regex
# (java Pattern.matches()). Step 0 = Init/CONSTANTS, steps >= 1 = Next.
#
# Usage:
#   check-filter.sh <filter> <start> <end>   # validate; exit 1 on any gap
#   check-filter.sh <filter> --word <w>      # test a single word
#
# Prints one line per failing word (up to 10) and a summary. Exit 0 iff
# every intended word matches.
set -u

filter=$1; shift

if [ "${1:-}" = "--word" ]; then
  w=$2
  if [[ "$w" =~ $filter ]]; then echo "MATCH   $w"; else echo "NO-MATCH $w"; exit 1; fi
  exit 0
fi

start=$1; end=$2
fail=0
shown=0
for t in $(seq "$start" "$end"); do
  w="1->$t"
  if [[ "$w" =~ $filter ]]; then continue; fi
  if [ "$shown" -lt 10 ]; then echo "NO-MATCH $w"; shown=$((shown + 1)); fi
  fail=1
done
# step 0: only when the range starts at 0 is the Init word required
if [ "$start" -eq 0 ]; then
  if [[ "0->0" =~ $filter ]]; then :; else
    echo "NO-MATCH 0->0 (step 0 / Init)"
    fail=1
  fi
fi
n=$((end - start + 1))
if [ "$fail" -eq 0 ]; then
  echo "FILTER-OK: all $n transition words (1->$start..1->$end) match"
else
  echo "FILTER-INVALID: some of the $n transition words (1->$start..1->$end) do not match"
fi
exit $fail
