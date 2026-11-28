# ExecutionsTooShort surfaces as the client verdict `[ok] No violation found`; search filter semantics are undocumented

## Summary

Two coupled defects make a filtered Apalache run report a false green:

1. When a `search.transitionFilter` admits no transition at a step, Apalache
   ends with `ExecutionsTooShort` and quint prints `[ok] No violation found`.
   The server-side outcome is visible only in the run directory's
   `detailed.log`/server log. In a model-checking campaign this silently turns
   an unexecuted rung into a passing one.
2. The filter vocabulary needed to avoid that defect is undocumented: that
   `search.transitionFilter` words are `step->transition`, that the step-0
   (Init) word must be admitted for any execution to start, and that the
   inductive check is a depth-2 search whose step 0 is the invariant used as
   the initial state. Users have to reverse-engineer this from the source.

## Repro A — verdict masking (self-contained)

```quint
// mask.qnt: the consecution pre-state is x in 0..1 and the step is x' = x + 2,
// so the invariant is violated whenever an execution starts at all.
module mask {
  var x: int
  val inv = x.in(0.to(1))
  action init: bool = x' = 0
  action step: bool = x' = x + 2
}
```

```sh
# a server is running (apalache-mc --config-file=cfg.json server --port=PORT)
quint verify mask.qnt --main mask --init init --step step \
  --invariant inv --inductive-invariant inv --max-steps 2 \
  --backend apalache --server-endpoint localhost:PORT \
  --apalache-config cfg-step0.json     # or cfg-only-step1.json
```

```json
cfg-step0.json
{"checker":{"no-deadlock":true,"tuning":{"search.invariantFilter":"1->state(0)",
                                          "search.transitionFilter":"(0->.*|1->(0))"}}}
cfg-only-step1.json
{"checker":{"no-deadlock":true,"tuning":{"search.invariantFilter":"1->state(0)",
                                          "search.transitionFilter":"(1->(0))"}}}
```

Actual, step 0 admitted:

```
> [1/3] Checking whether the inductive invariant 'inv' holds in the initial state(s) defined by 'init'...
> [2/3] Checking whether 'step' preserves the inductive invariant 'inv'...
An example execution:
[State 0] { x: 0 }
[State 1] { x: 2 }
[violation] Found an issue (2576ms).
```

Actual, step 0 **not** admitted (same spec, only the filter differs):

```
> [1/3] Checking whether the inductive invariant 'inv' holds in the initial state(s) defined by 'init'...
> [2/3] Checking whether 'step' preserves the inductive invariant 'inv'...
[ok] No violation found (445ms).
```

The server log for the second run records the real outcome:

```
All executions are shorter than the provided bound.    W@21:12:36.981
The outcome is: ExecutionsTooShort                     I@21:12:36.982
```

`(1->(0))` admits only step 1, so the step-0 (Init) transition is filtered
out; nothing is prepared at step 0; the checker returns `ExecutionsTooShort`;
the client prints `[ok]`. The same masking occurred in a partitioned
campaign series where every rung used `1->`-only filters (all reported `[ok]`,
all vacuous).

## Repro B — what `state(k)` selects (self-contained)

```quint
// ft4.qnt: four conjuncts; only conjunct 3 (w) is violated by step.
module ft4 {
  var x: int
  var y: int
  var z: int
  var w: int
  val inv = x.in(0.to(9)) and y.in(0.to(9)) and z.in(0.to(9)) and w.in(0.to(0))
  action init: bool = all { x' = 0, y' = 0, z' = 0, w' = 0 }
  action step: bool = all { x' = x, y' = y, z' = z, w' = 1 }
}
```

With `transitionFilter "(0->.*|1->(0))"`:

| `invariantFilter` | client verdict                       |
| ----------------- | ------------------------------------ |
| `1->state(2)`     | `[ok] No violation found (430ms)`    |
| `1->state(3)`     | `[violation] Found an issue (370ms)` |

So `state(k)` is the 0-based index of the flattened conjunct in textual
order. The index is not a VC number: with a 15-conjunct invariant and a
single-invariant filter, the log prints `State 1: Checking state invariant 3`.

## Actual server-side message

Under `no-deadlock: true`, the same run logs (server side, one WARN per
check):

```
All executions are shorter than the provided bound.    W@21:12:36.981
```

That message names a bound, but the condition is
`preparedTransitionNumbers.isEmpty` at some step — "no prepared transition",
not "executions were shorter than `--max-steps`". With a filtered run the
bound is irrelevant.

## Semantics that should be documented

Derived from the Apalache 0.62.4 sources
(`FilteredTransitionExecutor.scala`, `TransitionExecutorImpl.scala`,
`SeqModelChecker.scala`, `BoundedCheckerPassImpl.scala`) and pinned by the
fixtures above:

- `search.transitionFilter` is a Java regex matched **whole-word** against
  `"$stepNo->$transitionNo"`. Step 0 is Init/CONSTANTS, steps ≥ 1 are Next.
  A word that does not match removes that transition from the step.
  `prepareTransition` returns `false` ("disabled") when the translated
  transition has a partial assignment — a syntactic check, no SMT.
- `search.invariantFilter` words are `stepNo->state<idx>`, `idx` 0-based over
  the flattened invariant conjuncts.
- The inductive-invariant flow (`--inductive-invariant`) is a depth-2 bounded
  search: step 0 asserts the invariant as the initial state, step 1 applies
  the filtered transitions, and the state check at step 1 is the consecution
  query. The step-0 word therefore governs whether the pre-state is
  established at all, while the step-1 word selects which transitions are
  consecuted.
- A filtered-out transition set is _not_ an error: it yields
  `ExecutionsTooShort`.

## Expected

- A client verdict that distinguishes "verified" from "no execution was
  explored" (e.g. `[unknown]`/`[inconclusive]` with a warning that names the
  filter), or a hard error when a filter admits nothing at step 0.
- The filter vocabulary above documented in the `quint verify` help or docs.

## Environment

- quint 0.33.1, Apalache 0.62.4 (server mode), Linux x86_64, JRE 21
- encoding: `arrays` (server `--config-file` with
  `{"checker":{"smt-encoding":"arrays"}}`); the verdict masking is
  encoding-independent

## Related

- `apalache-server-zombie-request-jvm-death.md` — another case where the
  client-visible state does not reflect the server's.
- `apalache-unbounded-consecution-growth.md` — the campaign in which the
  masked greens were found and whose rungs rely on these filters.
