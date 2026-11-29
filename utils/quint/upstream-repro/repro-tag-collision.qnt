// Minimal reproducer for the memo type-unification regression.
//
// Shape: pre-state `s ∈ SUBSET U` (U a fold-built record universe — forces
// Keramelizer `∀ a ∈ s: a ∈ U-fold` + `expandExistsOrForall` unrolling, the
// memo's active path) meeting transition-side set constructions over the
// same universe (`s.union(U.filter(...))`). A second fold over ints
// (COUNTS) uses the same `Set()`-seed + `union` accumulator idiom with a
// different element type — the suspected `typeTag`-blind memo-key
// collision: `Set()` seeds are structurally identical but differently
// typed, and case-class `==` ignores the implicit typeTag.
//
// Expected on the buggy fix build: server-side translation error like
// `Operator application argument types ((Set({...}), Int) => Set(Int))
// do not unify with ((Set(Int), Int) => Set(Int))`.
// Expected after the tag-guard fix: clean check (holds or violation on
// the merits, but never a translation error).
//
// Run (arrays encoding, inductive consecution like the vc3 rungs):
//   quint verify repro-tag-collision.qnt --main repro_tag_collision \
//     --init init --step step --invariant Domains \
//     --inductive-invariant Domains --max-steps 2 \
//     --backend apalache --server-endpoint localhost:PORT \
//     --apalache-config cfg-vc3.json
module repro_tag_collision {
  pure val PATHS: Set[str] = Set("p1", "p2")
  pure val IDS = 0.to(2)

  type Item = { path: str, generation: int, kind: str }

  // Record universe via nested fold: 2 paths x 2 gens x 3 kinds = 12.
  pure val U: Set[Item] =
    PATHS.fold(Set(), (accP, path) =>
      0.to(1).fold(accP, (accG, gen) =>
        accG.union(Set("a", "b", "c").map(kind =>
          { path: path, generation: gen, kind: kind }))))

  // Int fold, same accumulator idiom, different element type.
  pure val COUNTS: Set[int] =
    0.to(2).fold(Set(), (acc, n) => acc.union(Set(n, n + 10)))

  var s: Set[Item]
  var f: str -> int
  var n: int

  val Domains: bool =
    s.in(U.powerset()) and
    f.in(PATHS.setOfMaps(IDS)) and
    n.in(COUNTS)

  action init: bool = all {
    s' = Set(),
    f' = PATHS.mapBy(_ => 0),
    n' = 0,
  }

  action step: bool = all {
    s' = s.union(U.filter(it => it.generation == 0)),
    f' = f,
    n' = if (n < 2) n + 1 else 0,
  }
}
