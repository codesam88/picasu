> **RETRACTION (2026-12-09).** The defect described in this file is
> **withdrawn**: a systematic re-investigation found no Apalache
> soundness bug. Membership over fold-built sets is sound (exhaustive
> ladder + controls); the reproduced "spurious" verdicts are fold-value
> or model gaps, and `FoldSetOverFoldSet` exercises a non-commutative
> fold whose arbitrary order is documented
> (`docs/src/apalache/principles/folds.md:43-57,72-73`). Keep this file
> for provenance only. See `UPDATE-retraction-2026-12-09.md`.

# UPDATE 2026-12-06: formula-level evidence — the compiled formula is faithful, the violating state satisfies it

The fold-skolem reproducer (UPDATE-fold-skolem-reproducer.md) is now
backed by formula-level evidence. This closes the "usage vs. tool"
question: **it is a tool defect**, located in the solver's decision on
membership against `ApaFoldSet`-constructed sets.

## The three pieces (all in this directory)

1. **`mp-domain-fragment-extract.tla`** — the compiled mp-domain
   conjunct, extracted verbatim from `04_OutInlinePass.tla`
   (`--write-intermediate=true`, stock 0.62.4 CLI). This is the exact
   module text Apalache feeds to VCGen. Verified faithful to the Quint
   source: the fold nest compiles to nested `ApaFoldSet` applications
   with the ranges as written, and the `ITEMSIZE_VALUES` closure
   (`{0..6}`, via the double fold L16/L15 over `1..PATHS` iterations)
   is computed correctly by the compiled structure.

2. **`state0-round2b.itf.json`** — the counterexample trace (stock
   0.62.4 server + oopsla19, fresh, runner-managed): a state one step
   after init whose `metadataPayload` is
   `{0: album(ic=0, isz=3, identity 0s, conv=T, hsl=T),
     1: media(ah=0, md=0, fs=1, sc=1),
     2: absent,
     3: media(ah=1, md=2, fs=1, sc=1),
     4: media(ah=1, md=2, fs=1, sc=0)}`
   with DOMAIN exactly `{0..4}`.

3. **`state0-round2b-fold-skolem.tla`** — Apalache's own
   counterexample printout, whose `InvariantViolation` (the negated
   mp-domain conjunct) contains skolem constants `ic_222_3` /
   `isz_219_3` — the fold-built album set's membership witness.

## The field-wise evaluation (the decisive step)

Every row of the counterexample state, checked against the compiled
formula's set pieces:

| row | branch test | verdict |
| --- | --- | --- |
| id 0 (album, ic=0, isz=3, identity 0s, conv=T, hsl=T) | ALBUM_SET: ic 0 ∈ 0..3 (compiled ic range), isz 3 ∈ {0..6} (compiled closure), identity 0s, hs any | **IN** |
| id 1 (media, ah=0, md=0, fs=1, sc=1, conv=T, ic=0, isz=0, hsl=F) | MEDIA_SET: all fields in SMALL/HASHES ranges | **IN** |
| id 2 (absent, all 0s, conv=F) | ABSENT_RECORD | **IN** |
| id 3 (media, ah=1, md=2, fs=1, sc=1) | MEDIA_SET | **IN** |
| id 4 (media, ah=1, md=2, fs=1, sc=0) | MEDIA_SET | **IN** |
| DOMAIN | keys {0,1,2,3,4} = `0..4` | **EXACT** |

The negated conjunct (`DOMAIN ≠ 0..4 ∨ ∃t: mp[t] ∉ METARECORDS`) is
**FALSE** in this state. Apalache asserted it TRUE with this state as
the witness.

## Scope of the defect

- Formula translation: **faithful** (verified at the compiled-text
  level; no Quint-compiler divergence).
- Instance size: **not a factor** — fires on the 3-path reduced
  instance; the 2-path instance OOMs in the JSON intermediate writer
  (ujson in-memory tree overflow: array length 2³¹−1 — a separate
  scalability defect in the intermediate JSON writer, also documented
  here) before VCGen.
- Encoding: **not a factor** (oopsla19 and arrays identical on the
  heavy-model instances).
- Suspected site: the SMT encoding/decision of membership against
  `ApaFoldSet`-constructed sets — the skolemized membership witness in
  the printed formula suggests the fold-built set is represented as an
  uninterpreted predicate/constraint whose decision is incomplete at
  this nesting depth, rather than being expanded to the decidable
  element enumeration.

## Interim workaround for spec authors

Avoid fold-built sets as `setOfMaps` value domains. Define record
universes as static comprehensions the Keramelizer can fully expand
(e.g. by writing the set with explicit ranges that don't require
runtime fold execution), or bound the fold depth. The defect fires
when a membership test against the fold-built set is checked under
`--inductive-invariant` (initiation or consecution) — simple holds of
the same membership appeared to decide correctly in earlier campaign
rungs, so the trigger may be the *negation* of the fold-membership
under the inductive check.

## UPDATE 2026-12-06 (post-B4): defect survives the kind-split encoding

After splitting the payload table into two maps over disjoint static key
sets (album slot {0} → 3,781-shape album set; media slots → 55-shape media
set — a ~4.8× value-set reduction), the defect still fires:

- Rung: state(0) initiation, t200-299 transitions, oopsla19, stock 0.62.4,
  40 GB heap. Produced a verdict in ~8 minutes. (Attribution note: the
  same cell/config also produced a violation pre-split on 2026-12-05
  19:54 at head e4de0d65, so the split is NOT established as the change
  that made this cell feasible; the earlier OOMs were at head 555a59ba.)
- Verdict: `State 1: state invariant 0 violated` — but the counterexample
  state satisfies every conjunct of the inductive invariant (decoded
  field-wise against the model's compiled universe; the album row
  ic=4/isz=6 is inside the widened fold ranges). The only earlier
  discrepancy was in our own trace decoder (hardcoded pre-widening bound),
  fixed and re-verified: all conjuncts HOLD in both states.
- Implication: splitting the map by key domain does NOT dodge the defect.
  Caveat on scope: the split changed the key domains and the media
  membership domain (125 -> 55 shapes), but `ALBUM_METARECORDS` is the
  same fold, essentially unchanged (~71 shapes), and the observed
  violation is on the album domain. So fold-set-size independence is
  NOT established — only that map/key-domain splitting is not a
  workaround. The trigger is the membership test against a fold-built
  (`ApaFoldSet`) value domain under the inductive check itself.

Note for fix prioritization: the same pattern (field-wise-bounded record
sets built by nested folds, used as `setOfMaps` value domains) is what the
Quint compiler generates for any record-universe definition — this is not
an exotic usage.

## UPDATE 2026-12-06 (formula-level pass on the split encoding)

The same formula-level pass done for the 12-05 state is now done for the
post-split (B4) encoding, with the exact inlined text.

- `split-vc0-fragment.tla` -- the compiled `q_inv`, VC-0, extracted
  verbatim from `04_OutInlinePass.tla` (`--write-intermediate`, stock
  0.62.4, 3-path narrow instance). This is the exact module text Apalache
  feeds to VCGen. Read: `albumPayload \in [{0} -> (absent \union
  ALBUM_METARECORDS)]` with the ic fold over `0..Cardinality({p1,p2,p3})+1`
  (=0..4) and the isz double fold computing `{0..6}`; identity fields 0,
  converged TRUE, hasShareList in {TRUE,FALSE}.
- The formula is a faithful translation of the Quint source (the inlined
  fold structure matches the source nest; ranges as written).
- The 2026-12-06 counterexample state's album row (ic=4, isz=6, identity 0s,
  conv=TRUE, hsl=TRUE) and all media rows (ah in 0..1, md/fs/sc in 0..2,
  conv TRUE, ic/isz 0, hsl FALSE) SATISFY the conjunct. Apalache asserted
  the negation holds with this state as the witness.

Net: the defect is confirmed at the formula level for BOTH the single-map
and the kind-split encodings, with the exact checked text as evidence in
each case. Also re-confirmed: the InlinePass JSON writer OOMs (ujson
array-length overflow 2^31-1) after the .tla lands -- a separate writer
scalability defect, independent of the fold issue.

## UPDATE 2026-12-06 (B5): encoding-level workaround confirmed; defect was masking a real bug

Rewriting the value-domain sets with `.map`/`.flatten` over ranges
instead of `.fold` removes every `ApaFoldSet` from the checked formula
(verified: 0 folds in all seven domain defs; sets element-wise equal,
sizes 3780/54/55/7/600). Consequences:

- The spurious verdicts stop. The same cell that produced a spurious
  `state invariant 0 violated` under the fold encoding now either holds
  or produces a decodable verdict.
- The defect was NOT merely noise: under the fold encoding its spurious
  verdicts pre-empted the solver's search and HID a genuine
  non-inductiveness. With the map-built encoding the checker found a
  real conformance gap (an album aggregate reaching a value outside its
  declared universe). So spurious `ApaFoldSet` verdicts can mask real
  bugs, not just waste time.

Practical guidance for spec authors (updated): the reliable workaround
is to build record-universe sets with `.map`/`.flatten` over ranges (or
field-wise predicates), NOT `.fold`. A `.fold`-built set compiles to
`ApaFoldSet`, whose membership the inductive check decides unsoundly.
This is a workaround, not a fix -- the checker should decide
`ApaFoldSet` membership correctly.

## Closing note (2026-12-07): the workaround carried a full proof

Using the map-built (ApalacheFoldSet-free) encoding, the campaign
completed the reduced-instance convergence proof: Round2b, Round3 and
Round4 are each inductive over all four transition batches, and
`Round4 => CompletionInvariant` holds. The fold-skolem defect did not
just produce noise -- under the fold encoding its spurious verdicts
pre-empted the search and hid two real gaps (the album aggregate
universe bound, and a negated goal conjunct). So the defect actively
delayed the proof. The workaround is sound for this spec, but the
underlying checker fault remains: `ApaFoldSet` membership under the
inductive check is decided unsoundly, and any spec that relies on it can
get false violations that mask real ones.
