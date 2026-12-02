// Mapping probe BA: binding domain conjunct first, then the same two
// checked conjuncts in reversed declaration order.
// The binding `x.in(0.to(10))` occupies VC 0 (assignment analysis). The
// probes are therefore VC 1 (cHold: HOLDS) and VC 2 (cVio: VIOLATES) --
// the mirror of filtertest-mapab, which is what distinguishes VCGen
// source order from alphabetical/sorted order.
module filtermap_ba {
  var x: int
  val cHold: bool = x >= 0
  val cVio: bool = x < 5
  val invBA: bool = x.in(0.to(10)) and cHold and cVio
  action init: bool = all { x' = 0 }
  action step: bool = any { x' = x + 1 }
}
