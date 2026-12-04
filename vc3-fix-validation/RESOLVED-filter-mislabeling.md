# RESOLVED (2026-12-04): filtered-check mislabeling on multi-break states (H-A)

The "spurious SAT / constraint loss" classification in the original
report is **withdrawn**. Discrimination experiments pinned the actual
behavior:

## What actually happens

With `search.invariantFilter = 1->state(20)` on a 25-fragment
invariant, the checker reports `State 1: state invariant 20 violated`
with a counterexample trace whose decoded state:

- **satisfies fragment 20** (`DupeCompleteRowAll` — verified by direct
  evaluation on all five instances and on the discriminator trace), and
- **genuinely violates other fragments**: the mp-domain membership
  (fragment 0) and/or IdBudget (fragment 19) — an allocator step
  created record id 5 outside IDS from a pre-state satisfying all 25
  fragments (verified element-wise, second-implementation decoder).

All five observed instances decompose identically: a **real violation
of a different conjunct**, reported under the state(20) label.
Indices 0 and 19 attribute correctly under the same filter mechanism
(three attributed violations); only multi-break states mislabel.

## Discriminator (this directory)

`state20-postclamp-discriminator.itf.json` — state(20)-filtered rung
on the *post-clamp* model (fresh stock 0.62.4 server, oopsla19,
runner-managed): violation under the state(20) label; decoded post
satisfies Dupe, breaks domains + IdBudget. Same signature as every
prior instance. `f1-probe.qnt` — the minimal probe spec (two-line
invariant, one-state, no heavy encoding) whose own misbehaviors
prompted the discrimination chain (probe experiment errors on our
side are documented in the campaign record; the probe itself is
committed as the reproduction scaffold).

## Suspected defect site (source read, stock 0.62.4)

`FilteredTransitionExecutor.mayChangeAssertion`:

```scala
val prevExcluded = (stepNo > 0) && invFilter.nonEmpty && !invRe.pattern.matcher(prevWord).matches
val thisExcluded = invFilter.nonEmpty && !invRe.pattern.matcher(thisWord).matches
!thisExcluded && (prevExcluded || mayChangeAssertion)
```

and `SeqModelChecker.checkInvariants`, which iterates
`notInvs.zipWithIndex` and checks/labels by that index.

Suspects, in order:

1. The `prevExcluded ||` clause: a transition excluded by the filter
   *this step* still gets the invariant checked if it was included
   last step — deliberate-looking, but it means the checked set per
   transition is not exactly the filter's word, and the interplay
   with `numbersToCheck` (computed via `mayChangeAssertion` per
   transition over all invariants) may assert a different `notInv`
   than the label claims on multi-break states.
2. Index bookkeeping between `numbersToCheck` (a set) and the
   zipWithIndex label: if the checked `notInv` is selected by a
   different path than the reported `invNo`, a multi-break state
   yields a real counterexample labeled with the wrong index.

No fix is proposed here (the campaign cannot afford the day-scale
diagnosis right now); the reproducer, the decoded evidence, and the
suspected sites are recorded for whoever picks it up. Campaign-side
mitigation: decode-first attribution for every filtered violation
verdict (holds are unaffected — genuine UNSATs throughout).

## Corrected classification

- NOT spurious SAT / constraint loss (original hypothesis — withdrawn).
- NOT encoding-specific (oopsla19 + arrays identical).
- NOT lane-specific (stock + fix branch identical).
- NOT a Quint translation issue (compiled TLA+ verified faithful on
  fixtures and the Round-2 body).
- IS: check/label misalignment under `invariantFilter` on states that
  break multiple verification conditions.
