// Mapping probe AB: binding domain conjunct first, then the two checked
// conjuncts in declaration order.
// The assignment analysis requires x to be assigned before any other use,
// so `x.in(0.to(10))` must be the first conjunct; it occupies VC 0. The
// probes are therefore VC 1 (cVio: VIOLATES, x reaches 5) and VC 2
// (cHold: HOLDS, x >= 0 always). If state(k) indexes VCGen order, the
// probe verdicts follow source order, not alphabetical order.
module filtermap_ab {
  var x: int
  val cVio: bool = x < 5
  val cHold: bool = x >= 0
  val invAB: bool = x.in(0.to(10)) and cVio and cHold
  action init: bool = all { x' = 0 }
  action step: bool = any { x' = x + 1 }
}
