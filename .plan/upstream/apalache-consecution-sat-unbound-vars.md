# Consecution returns SAT with unbound transition variables for a frame-only transition under a large-invariant pre-state

\n**Filed as: https://github.com/apalache-mc/apalache/issues/3509**

Reproducers: https://github.com/codesam88/picasu/tree/quint/upstream-repro (the model and rung config; see Repro below)

## Summary

In an inductive-invariant check (`--inductive-invariant`), the consecution
query for one specific transition of a 370-disjunct step returns
_satisfiable_ with a counterexample model in which the transition's own
variable assignments are absent: the set-typed variable it re-assigns is
unbound, and several variables it frames (`x' = x`) take arbitrary
out-of-invariant values. The query is unsatisfiable by construction: the
transition is `RotateFinish("p2")`, whose body assigns all 15 state
variables, including `leasedPaths' = leasedPaths.exclude(Set("p2"))` under a
guard `leasedPaths.contains("p2")` with the pre-state constraint
`leasedPaths.in(PATHS.powerset())` — the post-state value is a subset of
PATHS by construction, so the domain conjunct on it cannot be violated.
The reported counterexample therefore indicates that the transition's
constraint block is lost (or partially lost) in the SMT encoding when the
pre-state is large.

The same transition's consecution over a _minimal_ pre-state (single
variable, or a three-variable slice with set-exclude + set-frame + map-frame
variables) completes and holds — the loss is context-dependent and needs the
full 15-variable pre-state, which contains a powerset-domain conjunct over a
~600-element record universe (the same pre-state term implicated in
apalache#3508's unbounded growth).

## Repro

Model: `inductive-proof.qnt` on the branch above (15 variables; `Domains`
constrains each variable by a `setOfMaps`/`powerset` membership; the intake
set variable's universe is 600 record shapes). The step has 370 disjuncts;
checker transition #72 is `RotateFinish("p2")` (brace-matched enumeration of
the `any` body).

```sh
echo '{"checker":{"smt-encoding":"arrays"}}' > cfg-server.json
apalache-mc --config-file=cfg-server.json server --port=PORT
cat > cfg-t72.json <<'EOF'
{"checker": {"no-deadlock": true, "tuning": {
  "search.invariantFilter": "1->state(9)",
  "search.transitionFilter": "(0->.*|1->(72))" }}}
EOF
quint verify inductive-proof.qnt --main inductive_proof \
  --init initCompletion --step stepCompletion \
  --invariant TypeOK --inductive-invariant TypeOK --max-steps 2 \
  --backend apalache --server-endpoint localhost:PORT --apalache-config cfg-t72.json
```

Actual (Apalache 0.62.4, arrays and oopsla19, 16 GB and 28 GB heaps):

```
State 1: state invariant 9 violated.
```

with a one-line counterexample trace (`[State 0] {...}` and no `[State 1]`
block): the model binds neither `leasedPaths` nor `leasedPaths'`, and the
framed variables take values violating their own conjuncts. The transition's
assignments are absent from the model.

## Isolation chain (all rungs on the committed model)

| step transition filter                     | outcome                                         |
| ------------------------------------------ | ----------------------------------------------- |
| `1->(0..99)` (100 transitions)             | violated (12 m 26 s)                            |
| `1->(50..74)` (25)                         | violated (16 m 31 s)                            |
| `1->(70..74)` (5)                          | violated (9 m 56 s)                             |
| `1->(72)` (1)                              | **violated (9 m 56 s)** — the pinned transition |
| `1->(70)`, `1->(71)`, `1->(73)`, `1->(74)` | hold                                            |

Neighbouring transitions that assign the same variables hold (RotateFinish
`p1`, `p3`, `p4`; RotateWriteSidecar `p5` at #70, which writes
`leasedPaths' = leasedPaths.union(...)`).

## What rules out a model bug

- Every assignment to `leasedPaths'` in the model is enumerated: two guarded
  additions (`union(Set(p))` under `p.in(PATHS)`), two guarded removals
  (`.exclude`/`.filter` of held members), frames, and `Set()` initializations.
  No transition can produce a value outside `PATHS.powerset()`.
- The counterexample model binds neither `leasedPaths` nor `leasedPaths'`
  while showing _arbitrary_ values for framed variables — impossible if the
  transition's assignment constraints were present in the query.
- Minimal repros do not reproduce: a single-set-variable spec with
  `s' = s.exclude(...)` holds; a three-variable slice (set exclude + set
  frame + map frame, `setOfMaps` + `powerset` conjuncts) holds with both the
  exclude and the filter spelling of the assignment. The trigger requires the
  full 15-variable pre-state.
- A behavior-preservation differential (2000 paired traces) passes with
  either spelling of the assignment, so the semantics are not in question —
  only the checker's encoding of this transition under this pre-state.

## Expected

The consecution query for a transition that assigns all variables, on a
pre-state that satisfies the invariant, either returns unsat (the query is
unsatisfiable by construction here) or a counterexample whose model binds
the transition's assigned variables. A model with the transition's
assignments missing indicates constraint loss.

## Suggested directions

1. Check the transition-constraint translation for dropping assignments when
   the pre-state context is large (interaction with the powerset-domain
   pre-state term; see apalache#3508).
2. A soundness self-check: after solving, verify the counterexample model
   satisfies the transition's own assignment constraints, or report an
   encoding error instead of a counterexample.
3. The unfiltered rung (all 15 invariants, same transition) cannot be used
   as a workaround: it exceeds memory (connection dropped after the init
   check) — the same pre-state scaling as apalache#3508.

## Environment

- Apalache 0.62.4 server mode, Linux x86_64, JRE 21; quint 0.33.1 client
- encodings `arrays` and `oopsla19` (both reproduce); heaps `-Xmx16g`, `-Xmx28g`
- `--inductive-invariant TypeOK --max-steps 2`, invariantFilter `1->state(9)`

## Related

apalache#3508 (unbounded consecution growth; the same pre-state term),
`apalache-verdict-masking-and-filter-semantics.md` (the same campaign's
verdict-channel findings).
