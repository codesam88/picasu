# Validation of `fix/share-ground-set-constructions` against the picasu proof campaign

Model: a 15-variable pipeline model whose inductive invariant constrains every
variable by a `setOfMaps`/`powerset` membership; the intake set variable's
universe is 600 record shapes built by nested folds. Quint 0.33.1 client,
Apalache 0.62.4 production lane. Full campaign record:
https://github.com/codesam88/picasu/tree/quint/upstream-repro (`.plan/upstream/`).
Filed upstream: apalache#3508 (the unbounded growth this fix targets) and
apalache#3509 (a related SAT-with-unbound-variables artifact).

## De-confounded A/B (the regression found below is NOT in these results)

Two builds from this repository, differing only in the fix commit
(384f3978e): `base` = 78b8e72c9 (no fix), `fix` = 384f3978e. Both are
0.63.1-SNAPSHOT, built with `sbt apalacheCurrentPackage`, dedicated servers,
arrays encoding, `-Xmx24g`, identical rung configs.

| rung | base (no fix) | fix |
| --- | --- | --- |
| minimal powerset-prestate repro (upstream-repro/repro-unbounded.qnt, target state(3)) | **diverges** — monotonic growth, connection dropped, no OOME/hs_err (same signature as stock 0.62.4; 1200 s cap) | **holds** — `[ok] No violation found (325876ms)`, `state invariant 3 holds` |
| real model, the same target (initCompletion/stepCompletion, 1 transition) | not re-run (base divergence established) | **holds** — `[ok] No violation found (890600ms)`, `state invariant 3 holds` |
| real model, vc=1 t0-99 (a known-violating batch: the checker's counterexample matches a diagnosed model bug) | not re-run | **detected** — `[violation] Found an issue (1238217ms)`, same counterexample as stock |

So the fix commit itself resolves the divergence on this lineage (the 1200 s
capped base run diverged exactly like stock 0.62.4), and detection power is
intact for the tested violating batch. A 0.62.4 backport (cherry-pick of
384f3978e onto 7954daf75, builds clean) also passes the minimal repro
(`[ok] No violation found (339237ms)`).

## Regression: the fix breaks server-side translation of the pipeline transitions

The real model's `metadataPayload`-domain rung over transitions 100-199
(config: `cfg-vc0-t100-199.json` in this directory) fails **server-side
translation** on the fix build, while the base build translates the same
batch and **detects** the known counterexample (11.7 min;
`base-build-vc0-t100-199-counterexample.itf.json` in this directory):

```
error: Operator application argument types ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set(Int)) do not unify with the operator type ((Set(Int), Int) => Set(Int)) in __QUINT_LAMBDA15$42($C$134575, $C$19).
```

- Verbatim client log: `fix-build-translation-error.log` (the failing rung).
- Base build, same rung + config: `base-build-vc0-detected.log` — translates,
  runs 11.7 min, and reports the counterexample that the campaign had
  independently diagnosed (an album row with `sidecar != 0` outside the
  declared record universe — a real model-side universe gap, since fixed on
  our side).
- The failure is in the fix commit, not its 0.63.x context: the 0.62.4
  backport reproduces the same translation error on the same rung.

The failing lambda is the intake-universe fold (its element type is the
metadata record above); the batch is the first one whose transitions update
the intake set (`intake.union(...)` / `intake.filter(...)` submission and
drain writes), i.e. the first place the forall unrolling meets a
transition-side set construction after the sharing change.

## Suggested next step on the fix

The sharing appears to change the inferred type/cell structure of the
unrolled fold copies in a way the subsequent translation does not accept when
the transitions themselves construct sets over the same universe. The
campaign is blocked on this: with the fix, the powerset-prestate divergence
is gone, but the pipeline batches that the strengthening rounds need become
untranslatable. A follow-up commit that keeps the sharing but restores the
fold translation for transition-side constructions would unblock
apalache#3508's confirmation runs on our side (the two holds above are ready
to be re-verified per fix iteration).
