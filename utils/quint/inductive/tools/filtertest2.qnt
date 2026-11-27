// Consecution-semantics probe: separates the inductive (consecution)
// check from plain reachability checking.
//
// init: x = 0. step: t0 = (x < 4 => x' = x + 2), t1 = (x >= 4 => x' = x).
// inv4: x in 0..4 (assigns x, as the consecution pre-state is constrained
// by the invariant alone).
//
// Reachable executions: 0 -> 2 -> 4 -> 4 -> ... — safe at any depth, so a
// plain --invariant check passes. But the INVARIANT-SATISFYING state
// x = 3 is not reachable (only evens are), and t0 from x = 3 gives
// x' = 5, violating inv4 — only a CONSECUTION check can find this.
//
//   E1  --inductive-invariant, no filter      -> must report a violation
//   E2  plain --invariant, no filter          -> must report no violation
//   E3  --inductive-invariant, TF (0->.*|1->(0))  (t0 at step 1)
//        -> consecution via t0 from x = 3 must be found if the check is
//           consecution-based; the filter's step-1 word governs it
//   E4  --inductive-invariant, TF (0->.*|1->(1))  (t1 only: Skip)
//        -> t1 disabled on x in 0..3, preserves on x = 4 -> no violation;
//           whether TooShort appears shows how the search treats steps
module filtertest2 {
  var x: int

  val inv4 = x.in(0.to(4))

  action init: bool = x' = 0

  action step: bool = any {
    all { x < 4, x' = x + 2 },
    x' = x,
  }
}
