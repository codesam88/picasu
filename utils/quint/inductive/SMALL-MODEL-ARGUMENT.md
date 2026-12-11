# Small-model argument for the reduced instance

Direction A (plan §5). Round4 is inductive at PATHS=3. This document gives the
argument for why that is evidence about the system rather than about one
configuration, and states exactly what it does not cover.

## What "general" would mean

G1 is stated for the system, not for a configuration. The model is
instance-parametric: `inductive-core.qnt` defines its value domains from
`PATHS`/`HASHES`/`SMALL`/`G` expressions, and `inductive-proof.qnt` fixes one
instance (PATHS = p1..p3, HASHES = 0..1, SMALL = 0..2). The same source
typechecks at PATHS=4 with only the four instance parameters changed, so the
spec is not tied to 3 paths. The proof, however, was machine-checked at 3
(and, for direction B, at 4).

## The structure the argument uses

**State.** Total maps keyed by `PATHS` (files, generations, assetByPath,
sweepBatch, leasedPaths, unprocessable) and by `IDS = 0..PATHS+1` (assetById,
albumPayload at id 0, mediaPayload at `MEDIA_IDS = 1..PATHS+1`).

**Invariant.** Every conjunct is one of:

- `PATHS.forall(p => ...)` or `IDS.forall(id => ...)` — a per-path / per-id
  predicate (Domains ranges, KeyCoherent, the four Reachability rows,
  GuardSupport, and the six goal conjuncts);
- a count or sum over the id range (`IdBudget`, `AlbumItemCountBound`,
  `AlbumItemSizeBound`);
- a key-set membership (`leasedPaths`, `unprocessable`, `scannedRoots`).

No conjunct quantifies over a set of paths or over a pair.

**Transitions.** `stepCompletion` is a disjunction of actions; each names at
most two paths (`ApiMove(p,q)`, `MoveLeaseAcquire(p,q)`,
`MoveRowRewrite(p,q)`, `ExternalRenameFile(p,q)`, `ApiMoveFsOnly(p,q)`), or is
parameterised by one, plus the album id 0 and the root-parameterised actions
(`SweepEnumerate(r)`, `CompleteScan(r)`).

## The argument

**Roles are complete at 3 paths.** The paths carry roles — root-1 member,
root-2 member (`SECOND_ROOT_PATHS`), subtree-move source and destination
(`SUBTREE_PAIRS`), duplicate-path claimant. At PATHS=3: p1 = root-1 + subtree
source, p2 = root-1, p3 = root-2 + subtree destination, and the F1 shape
exhibits three records claiming one path. So every role the model defines is
occupied; a 4th or 5th path adds another plain root-1 member, not a new role.
Likewise the ids: 0 = album, 1..PATHS+1 = media, and the allocator's
smallest-free-id behaviour is exercised (the SCOPE-17' boundary).

**Per-path conjuncts are local.** A violation of a `PATHS.forall` conjunct
names one path (and the album row). Renaming that path to a same-role path in
{ p1, p2, p3 } carries the local configuration — the row, the record, the dupe
index entry, the payload row — to the reduced instance. The other paths do not
occur in the conjunct.

**Count/sum conjuncts are self-maintaining.** `AlbumItemCountBound` compares
the stored `itemCount` with the size of the member set recomputed from
`assetById`; `AlbumItemSizeBound` compares `itemSize` with the sum of the
members' `fileSize`; `IdBudget` counts present records against `PATHS+2`. In
each the right-hand side is computed from the same state the left-hand side
summarises, so the bound tracks the members by construction rather than by a
fixed number. The member add/remove transitions are exactly the ones the
induction exercises.

## What this does not cover

- **The counts are instance-dependent.** `IdBudget <= PATHS+2` and the album
  bounds scale with PATHS; a projection that drops paths changes the member
  count, so a counterexample that turns on the _number_ of members does not
  project cleanly. This is why direction B (a second instance) is the
  load-bearing evidence, not a formality: B re-checks the album-mutating
  transitions at PATHS=4 and they hold.
- **The argument is not machine-checked.** It is a reading of the invariant's
  quantifier structure, not a proof. Nothing here rules out a size-dependent
  interaction that the 3-path and 4-path runs both miss.
- **A machine-checked general claim needs direction C or D.**

## Conclusion

The reduced instance is a _reasonable_ abstraction, not an arbitrary one: it
occupies every role the model defines, every conjunct is per-path or
self-maintaining, and the one global piece of state (the album aggregate) is
re-checked at a second instance. That is the standard small-model
justification — an argument plus multi-instance evidence — and it is what the
reduced instance buys. It is not a substitute for a parametric proof.
