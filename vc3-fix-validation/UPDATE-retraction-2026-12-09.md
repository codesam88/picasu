# RETRACTION (2026-12-09): no Apalache soundness defect; #2 closed

This bundle's earlier notes (`UPDATE-fold-skolem-reproducer.md`,
`UPDATE-formula-evidence.md`, `UPDATE-masked-gaps.md`) claimed a checker
soundness defect: spurious `state invariant N violated` verdicts with
counterexamples that satisfy the conjunct, attributed to `ApaFoldSet`
membership. **That claim is withdrawn.** A systematic re-investigation
found no Apalache soundness bug; every reproduced verdict is consistent
with its own specification.

## What was done

- **Isolation ladder** (small TLA specs, stock/fork builds): membership
  over fold-built record sets, from a shallow fold to a campaign-sized
  4860-shape domain and a 3-level nested fold, with fold-free and
  negative controls. Result: membership is decided correctly in every
  positive case; every violation was a genuine negative control. The
  bloated symbolic `has` (up to 64 `SmtExprElemPtr` members for a
  7-element set) is present but does not break membership.
- **M1/M2 discrimination**: the campaign's verdicts trace to the fold
  VALUE, not membership. With the campaign's exact fold form the built
  album domain contains one `itemSize` (`PADOM != PADOMC`); removing
  either ingredient (fold-built `ITEMSIZE_VALUES`, or the
  accumulator-ignoring operator) makes it correct.
- **Spec reconstruction**: the `fold-narrow` reproducer's album fold
  drops its accumulator, so its verdict matches the spec as written; the
  pinned pre-widening entry's violation is genuine (album `itemCount =
  -1`, predating the F2 clamp); the corrected F4-widened/identity-fixed/
  accumulating scratch gives a genuine `itemSize = 7` outside `0..6` (a
  true 4-member aggregate).
- **Contract check**: `FoldSetOverFoldSet.tla`'s operator ignores its
  accumulator, so it is a non-commutative fold. Apalache documents that
  the set-fold iteration order is arbitrary and the result is unique
  only for operators that are associative **and** commutative
  (`docs/src/apalache/principles/folds.md:43-57,72-73`). The divergence
  it demonstrates is documented behaviour.
- **F1 probe**: the "spurious SAT" was an invariant-semantics mis-read;
  re-run, the counterexample has the probe predicate FALSE, so the
  violation is correct.

## What remains genuine (not Apalache soundness)

Model/tooling gaps in the campaign spec, all fixed or tracked there:
the F2 floor clamp, F3 delta-source, F5 trash gate, the album `itemSize`
universe bound (widened to `0..2*(PATHS+1)`), and the reduced-instance
`ForceModify("p4"/"p5")` simulator hazard. One genuine non-soundness
Apalache issue remains open as a performance/canonicalisation item: the
fold-built set's `has` is bloated (padded/interleaved candidates), so
folds iterate far more candidates than the set has elements.

## Consequence for issue #2

Issue #2 is closed as "not reproducible / not a defect". The reproducers
in this bundle (`spec/fold-narrow-inductive-proof.qnt`,
`spec/map-prewiden-inductive-proof.qnt`, `FoldSetOverFoldSet.tla`) remain
for provenance; they do not demonstrate a defect. The minimal
fold-semantics example (`FoldSetOverFoldSet.tla`) is a useful
illustration of the documented arbitrary-order contract, not a bug
report.
