# Notification draft — outcome of the fold/verdict investigation (for the quint proof direction)

Status: DRAFT. quint-co/quint is read-only for this workspace, so this is
not posted; route it through the quint proof contact or a maintainer.

## Subject

Investigation outcome: the reported "spurious `state invariant violated`
with satisfying counterexamples" is not an Apalache soundness defect;
the fold behaviour observed is documented, and the remaining verdicts
were model gaps.

## Body

We ran a partitioned Apalache 0.62.4/0.63.x inductive-invariant campaign
over a large state space and reported spurious violations on
`ApaFoldSet`-built value domains. A systematic re-investigation found:

- Membership over fold-built record sets is **sound** (exhaustive
  isolation ladder + controls).
- The observed verdicts traced to **fold values**, not membership: the
  spec's album fold dropped its accumulator, and the built domain was a
  subset. Corrected/accumulating folds remove the verdicts.
- `ApaFoldSet` over a non-commutative operator is **order-arbitrary by
  contract** (`docs/src/apalache/principles/folds.md:43-57,72-73`), so
  "same set, different construction, different fold value" is expected.
- The one remaining genuine item is a **performance/canonicalisation**
  one: a fold-built set's `has` is bloated (padded/interleaved
  candidates), so folds iterate more candidates than the set has
  elements.

Concretely, the quint-side lessons:

1. When a `quint verify` rung is filtered, prefer a construction whose
   value-domain sets are built by comprehensions (`.map`/`.flatten`) over
   nested `ApaFoldSet`, both for performance and to avoid the arbitrary
   order of non-commutative folds.
2. The `ExecutionsTooShort`-surfaces-as-`[ok]` masking
   (`apalache-verdict-masking-and-filter-semantics.md`) is the more
   consequential quint-side finding from this campaign; the fold issue
   was a red herring.

## Evidence

- apalache fork `.plan/apafoldset-membership.md` (full investigation).
- `codesam88/apalache@quint/upstream-repro`
  `vc3-fix-validation/UPDATE-retraction-2026-12-09.md`.
