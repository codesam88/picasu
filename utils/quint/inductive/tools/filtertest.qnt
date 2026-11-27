// Protocol self-test fixture: a minimal spec whose violation is detected
// only when the checker's transition filter admits the step-0 (Init)
// transition. Used by the partitioned runner's control rung to prove the
// filter configuration is real before any model rung is trusted.
//
// Init sets x = 0. Step: x' = x + 1 or x' = x + 2. Inv: x < 2.
// - transitionFilter admitting step 0 and the +2 transition at step 1:
//   x reaches 2, Inv violated -> the checker MUST report a violation.
// - admitting step 0 and the +1 transition only: x reaches 1, Inv holds
//   -> the checker MUST report no violation.
// - admitting only 1-> transitions (no step 0): no execution starts,
//   Apalache reports ExecutionsTooShort and quint prints [ok] — the
//   vacuous-green signature the control exists to catch.
module filtertest {
  var x: int

  val inv_lt2 = x < 2

  // Bounding invariant for inductive-preservation probes: assigns x (the
  // preservation check's abstract pre-state is constrained by the
  // invariant alone, so it must assign every variable), and is violated
  // by the step from a satisfying state (x = 3 -> x' = 4).
  val inv_bounded = x.in(0.to(3))

  action init: bool = all { x' = 0 }

  action step: bool = any { x' = x + 1, x' = x + 2 }
}
