# quint: a set-typed variable in an inductive pre-state accepts only `x.in(<set>)` or `x == <expr>`; per-element forms are rejected before SMT

## Summary

With `--inductive-invariant`, quint uses the invariant as the pre-state of the
consecution check. For every variable the invariant must assign a value before
any other use. For a **set-typed** variable the only accepted forms are
`x.in(<set of sets>)` and `x == <expr that does not read x>`; any per-element
formulation of the same domain (`x.forall(...)`, `x.filter(...).size() == 0`,
`x.exclude(...).size() == 0`, `x.size().in(...)`) is rejected at translation
with an assignment error, before any SMT is attempted. There is no
`Set.isSubset` / `Set.isSubsetOf` operator in quint 0.33.1 (`QNT404`), so a
user cannot phrase a subset domain without naming the full set of sets — which
is exactly the expression that can be prohibitively expensive for a symbolic
checker when the universe is a set of records (see the sibling Apalache
ticket on powerset-domain cost).

## Minimal repro

```quint
module subset_assign {
  type Item = { a: int, b: int }

  pure val U: Set[Item] = Set({ a: 0, b: 0 }, { a: 1, b: 1 })

  var intake: Set[Item]
  var n: int

  // Rejected: per-element domain, no `intake.in(...)` before the use.
  val invForall =
    intake.forall(i => i.a.in(0.to(1)) and i.b.in(0.to(1))) and
    n.in(0.to(1))

  action init: bool = all { intake' = Set(), n' = 0 }
  action step: bool = all { intake' = intake, n' = n }
}
```

```sh
quint verify subset_assign.qnt --main subset_assign \
  --init init --step step \
  --invariant invForall --inductive-invariant invForall \
  --max-steps 2 --backend apalache
```

Variant `invExclude` (`intake.exclude(U).size() == 0 and n.in(0.to(1))`) fails
identically. `quint typecheck` passes for both; the failure is in the
inductive translation.

## Actual

```
> [1/3] Checking whether the inductive invariant 'invForall' holds in the initial state(s) defined by 'init'...
> [2/3] Checking whether 'step' preserves the inductive invariant 'invForall'...
error: intake is used before it is assigned. You need to have either `intake == <expr>` or `intake.in(<set>)` before doing anything else with `intake` in your predicate.
```

The error is raised under check 2 — i.e. against the **invariant val used as
the consecution pre-state** — not against the init action, which correctly
assigns `intake'. A user reading the message naturally looks at the init.

`intake.isSubset(U)` and `intake.isSubsetOf(U)` both fail to parse:

```
 Error [QNT404]: Name 'isSubset' not found
 Error [QNT404]: Name 'isSubsetOf' not found
```

## Expected

Either:

1. an assignment analysis that recognises a per-element membership domain as an
   assignment for a set variable (only the _universe_ has to be named for the
   analysis; the per-element constraints then narrow it), or
2. a `Set.isSubset` operator that the assignment analysis accepts, or
3. at minimum, an error that states (a) the accepted forms, (b) that the rule
   binds invariant vals used as consecution pre-states, and (c) which check is
   failing.

## Why it matters

The workaround is to write the domain as `x.in(UNIVERSE.powerset())`, which
materialises the powerset membership in the checker. For a queue of records
whose reachable shapes number in the hundreds, that expression dominates the
consecution pre-state and can make an otherwise trivial query diverge
(measured: 10.5 GB pre-check RSS / 314 s translation for a 2 616-element
universe vs 1.4 GB / 51 s for 456). A per-element form would let the
practitioner bound the fields directly, but quint offers no expressible,
analysis-friendly alternative.

## Environment

- quint 0.33.1 (CLI), Linux x86_64, JRE 21 (bundled `~/.quint/jre`)
- backend: Apalache 0.62.4 (reached only after the translation stage; this
  ticket is about the translation rejection, which happens first)
- `quint typecheck` on the repro: exit 0

## Related

- `apalache-unbounded-consecution-growth.md` — the downstream cost of the
  powerset-form workaround this limitation forces.
- `apalache-verdict-masking-and-filter-semantics.md` — another place where the
  observable verdict does not match the failing stage.
