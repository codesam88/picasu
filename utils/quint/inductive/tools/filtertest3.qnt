// Invariant-index mapping probe: pins which conjunct the invariantFilter's
// `1->state(k)` word selects.
//
// init: x = 0. step: t0 = (x < 4 => x' = x + 2), t1 = (x >= 4 => x' = x).
// inv2 = x < 100 /\ x.in(0.to(4)): conjunct 0 is trivially true for all
// transitions; conjunct 1 is violated by consecution from x = 3 via t0.
// If state(0) targets conjunct 0 -> must pass ([ok]); if state(1)
// targets conjunct 1 -> must report a violation.
module filtertest3 {
  var x: int

  // x.in(...) must come first: the consecution pre-state needs the
  // assignment before any other use of x (assign-before-use rule).
  val inv2 = x.in(0.to(4)) and x < 100

  action init: bool = x' = 0

  action step: bool = any {
    all { x < 4, x' = x + 2 },
    x' = x,
  }
}
