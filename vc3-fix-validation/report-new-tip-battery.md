# Validation of the rebuilt fix (`baf5e414c`) — full cross-check battery

Model: 15-variable pipeline model, inductive invariant per-variable
`setOfMaps`/`powerset` membership; intake-set universe 600 record shapes.
Quint 0.33.1 client. All rungs solo, one server at a time
(three parallel 24 GB solvers over-subscribed the 62 GB box and killed a
lane — rerun sequentially after that; discipline: one solver, fresh
server per decisive rung).

## Results on the rebuilt fix

| rung | result |
| --- | --- |
| fixture detect control (`filtertest2`, must detect) | **detects** (2 s) |
| `repro-unbounded` (powerset prestate, #3508 class) | **holds** (330 s) |
| real model vc=3 t0, narrow universe | **holds, 877 s** (`state invariant 3 holds`) |
| real model narrow vc=0 t100–199 (contains the diagnosed album-universe gap) | **violates, 484 s** — decoded counterexample is exactly the known gap (post-state album row, `sidecar = 1`); detection power intact |
| real model vc=0 t100–199, widened universe | translates and runs (the v1 `__QUINT_LAMBDA15$42` type-unification failure is **gone**); dies in solving on heap — same signature as stock (below) |
| real model vc=1 t0–99, widened universe | OOM at 24 GB after 59 min solving — de-confounded (below) |
| real model vc=3 t0, widened universe, 40 GB, 5 h cap | heap OOM at the full 40 GiB max |

## De-confounding: the widened-universe cost is not the fix's

The campaign meanwhile corrected the model's album universe (album rows
carry the file's identity fields; `|U|` ~2.6k record shapes). Against the
*widened* universe, stock 0.62.4 dies identically: vc=1 t0–99 OOMs at
24 GB after 67 min (the fix: 59 min, same signature), vc=0's cells die at
16/28/40 GB on stock. Stock held vc=1 t0–99 in 29 min only against the
*narrow* universe. So the heaviness is the universe's encoding cost
(fold-built record universes through `setOfMaps` memberships), borne by
both lanes alike — not a cost of the sharing change.

## Net

The rebuilt fix resolves the divergence, translates every batch the v1
build choked on, detects the real gap with the same counterexample
shape, and matches stock resource-for-resource where the model is
checker-feasible. The remaining infeasible cells (widened vc=0, vc=3,
vc=1-heavy) are out of reach at ≤40 GB on either lane; the campaign
records them as hand-evidence class with the narrow-universe
checker-greens beside them. No action needed on the fix for any of this
— posting for the record.
