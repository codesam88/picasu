# Consecution check for one `setOfMaps` conjunct grows without bound and kills the checker JVM

**Filed as: https://github.com/apalache-mc/apalache/issues/3508**

## Summary

A 15-conjunct inductive invariant over 15 variables with a no-op step finishes
14 consecution checks and diverges for one:
`assetByPath.in(PATHS.setOfMaps(IDS))`. The pre-state, whose cost is dominated
by `intake.in(INTAKE_UNIVERSE.powerset())`, encodes fine (314 s / 10.5 GB
before a universe reduction, 71 s / 3.0 GB for this repro); the check query for
the `setOfMaps` conjunct then grows monotonically with no plateau until the
server process disappears — `Connection dropped` / `RST_STREAM` on the client,
no `OutOfMemoryError`, no `hs_err_pid*.log`. Reproduced with both SMT
encodings, two intake item shapes, and 16 GB and 28 GB heaps. Removing the
powerset conjunct makes the same target complete in 14 ms / 2.3 GB, and the
same `setOfMaps` expression over a one-variable pre-state takes 26 ms: the
divergence is an interaction between a powerset-shaped pre-state and a negated
`setOfMaps` membership.

## Minimal repro

`repro-unbounded.qnt` is self-contained (no imports): 15 total-map variables,
15 domain conjuncts, a no-op frame step; conjunct 3 is the `setOfMaps`
membership. `repro-completes.qnt` is the same file without the intake conjunct
(14 VCs), for the control.

```quint
  pure val HASHES: Set[int] = 0.to(1)
  pure val SMALL: Set[int] = 0.to(2)
  pure val ROOTS: Set[str] = Set("r1", "r2")
  pure val G = 7
  pure val IDS = 0.to(PATHS.size() + 1)
  // Option encoding for the intake identity fields (mtime, len).
  pure val ABSENT = -1

  type FileState = { present: bool, assetHash: int, mtime: int, len: int, sidecar: int }
  type AssetRecord = { assetId: int, kind: str, path: str, contentHash: int, albumId: int, isTrashed: bool }
  type MetadataRecord = { kind: str, assetHash: int, modified: int, fileSize: int, sidecar: int, converged: bool, itemCount: int, itemSize: int, hasShareList: bool }
  type IntakeItem = { path: str, generation: int, kind: str, mtime: int, len: int }

  var files: str -> FileState
  var generations: str -> int
  var intake: Set[IntakeItem]
  var assetById: int -> AssetRecord
  var assetByPath: str -> int
  var dupeIndex: int -> Set[int]
  var metadataPayload: int -> MetadataRecord
  var thumbPresent: int -> bool
  var sweepPending: str -> bool
  var sweepBatch: str -> int
  var leasedPaths: Set[str]
  var unprocessable: Set[str]
  var phase: int
  var scannedRoots: Set[str]
  var faults: int

  pure def initialId(p: str): int = if (p == "p1") 1 else (if (p == "p2") 2 else 3)
  pure def initialFile(p: str): FileState =
    { present: true, assetHash: 0, mtime: 0, len: 0, sidecar: 0 }
  pure def initialAssetRecord(p: str): AssetRecord =
    { assetId: initialId(p), kind: "media", path: p, contentHash: 0, albumId: 0, isTrashed: false }
  pure def initialMetadataRecord(p: str): MetadataRecord =
    { kind: "media", assetHash: 0, modified: 0, fileSize: 0, sidecar: 0, converged: true,
      itemCount: 0, itemSize: 0, hasShareList: false }
  pure def initialAlbumAssetRecord: AssetRecord =
    { assetId: 0, kind: "album", path: "", contentHash: -1, albumId: -1, isTrashed: false }
  pure def absentAssetRecord: AssetRecord =
    { assetId: 0, kind: "absent", path: "", contentHash: -1, albumId: -1, isTrashed: false }
  pure def initialAlbumMetadataRecord: MetadataRecord =
    { kind: "album", assetHash: 0, modified: 0, fileSize: 0, sidecar: 0, converged: true,
      itemCount: PATHS.size(), itemSize: 0, hasShareList: false }
  pure def absentMetadataRecord: MetadataRecord =
    { kind: "absent", assetHash: 0, modified: 0, fileSize: 0, sidecar: 0, converged: false,
      itemCount: 0, itemSize: 0, hasShareList: false }

  pure val ITEMSIZE_VALUES: Set[int] =
    1.to(PATHS.size()).fold(Set(0), (acc, _) =>
      acc.union(acc.fold(Set(), (acc2, s) => SMALL.map(x => s + x).union(acc2))))

  pure val FILESTATES: Set[FileState] =
    Set({ present: false, assetHash: 0, mtime: 0, len: 0, sidecar: 0 }).union(
      HASHES.fold(Set(), (accH, ah) =>
        SMALL.fold(accH, (accM, mt) =>
          SMALL.fold(accM, (accL, ln) =>
            accL.union(SMALL.map(sc => { present: true, assetHash: ah, mtime: mt, len: ln, sidecar: sc }))))))

  pure val MEDIA_ASSETRECORDS: Set[AssetRecord] =
    1.to(PATHS.size() + 1).fold(Set(), (accId, aid) =>
      PATHS.fold(accId, (accP, path) =>
        HASHES.fold(accP, (accH, ch) =>
          Set(true, false).map(tr =>
            { assetId: aid, kind: "media", path: path, contentHash: ch, albumId: 0, isTrashed: tr }).union(accH))))

  pure val IDRECORDS: Set[AssetRecord] =
    Set(absentAssetRecord, initialAlbumAssetRecord).union(MEDIA_ASSETRECORDS)

  pure val ALBUM_METARECORDS: Set[MetadataRecord] =
    0.to(PATHS.size()).fold(Set(), (accC, ic) =>
      accC.union(ITEMSIZE_VALUES.fold(Set(), (accS, isz) =>
        Set(true, false).map(hs =>
          { kind: "album", assetHash: 0, modified: 0, fileSize: 0, sidecar: 0, converged: true,
            itemCount: ic, itemSize: isz, hasShareList: hs }).union(accS))))

  pure val MEDIA_METARECORDS: Set[MetadataRecord] =
    HASHES.fold(Set(), (accH, ah) =>
      SMALL.fold(accH, (accM, md) =>
        SMALL.fold(accM, (accL, fs) =>
          SMALL.map(sc => { kind: "media", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
                            converged: true, itemCount: 0, itemSize: 0, hasShareList: false }).union(accL))))

  pure val METARECORDS: Set[MetadataRecord] =
    Set(absentMetadataRecord).union(ALBUM_METARECORDS).union(MEDIA_METARECORDS)

  // Real intake item shape: watcher/scan items carry len and may carry no
  // mtime; remove items carry no identity. |INTAKE_UNIVERSE| = 600.
  pure val INTAKE_UNIVERSE: Set[IntakeItem] =
    PATHS.fold(Set(), (accP, path) =>
      0.to(G).fold(accP, (accG, gen) =>
        accG.union(
          Set({ path: path, generation: gen, kind: "remove", mtime: ABSENT, len: ABSENT }).union(
            Set("watcher", "scan").fold(Set(), (accK, kind) =>
              Set(ABSENT).union(SMALL).fold(accK, (accM, mt) =>
                SMALL.map(ln => { path: path, generation: gen, kind: kind, mtime: mt, len: ln }).union(accM)))))))

  val Domains: bool =
    metadataPayload.in(IDS.setOfMaps(METARECORDS)) and
    files.in(PATHS.setOfMaps(FILESTATES)) and
    generations.in(PATHS.setOfMaps(0.to(G))) and
    assetByPath.in(PATHS.setOfMaps(IDS)) and
    assetById.in(IDS.setOfMaps(IDRECORDS)) and
    dupeIndex.in(HASHES.setOfMaps(IDS.powerset())) and
    thumbPresent.in(HASHES.setOfMaps(Set(true, false))) and
    sweepPending.in(ROOTS.setOfMaps(Set(true, false))) and
    sweepBatch.in(PATHS.setOfMaps(Set(-1).union(0.to(G)))) and
    leasedPaths.in(PATHS.powerset()) and
    unprocessable.in(PATHS.powerset()) and
    intake.in(INTAKE_UNIVERSE.powerset()) and
    phase.in(0.to(2)) and
    scannedRoots.in(ROOTS.powerset()) and
    faults.in(0.to(1))

  action init: bool = all {
    files' = PATHS.mapBy(p => initialFile(p)),
    generations' = PATHS.mapBy(_ => 0),
    intake' = Set(),
    assetById' = PATHS.fold(0.to(PATHS.size() + 1).mapBy(id => if (id == 0) initialAlbumAssetRecord else absentAssetRecord), (acc, p) => acc.put(initialId(p), initialAssetRecord(p))),
    assetByPath' = PATHS.mapBy(p => initialId(p)),
    dupeIndex' = HASHES.mapBy(h => PATHS.filter(p => initialFile(p).assetHash == h).map(p => initialId(p))),
    metadataPayload' = PATHS.fold(0.to(PATHS.size() + 1).mapBy(id => if (id == 0) initialAlbumMetadataRecord else absentMetadataRecord), (acc, p) => acc.put(initialId(p), initialMetadataRecord(p))),
    thumbPresent' = HASHES.mapBy(h => h == 0),
    sweepPending' = ROOTS.mapBy(_ => false),
    sweepBatch' = PATHS.mapBy(p => -1),
    leasedPaths' = Set(),
    unprocessable' = Set(),
    phase' = 0,
    scannedRoots' = Set(),
    faults' = 0,
  }

  action still: bool = all {
    files' = files, generations' = generations, intake' = intake,
    assetById' = assetById, assetByPath' = assetByPath, dupeIndex' = dupeIndex,
    metadataPayload' = metadataPayload, thumbPresent' = thumbPresent,
    sweepPending' = sweepPending, sweepBatch' = sweepBatch,
    leasedPaths' = leasedPaths, unprocessable' = unprocessable,
    phase' = phase, scannedRoots' = scannedRoots, faults' = faults,
  }
}
```

Invocation (separate Apalache server, arrays encoding):

```sh
echo '{"checker":{"smt-encoding":"arrays"}}' > cfg-server.json
apalache-mc --config-file=cfg-server.json server --port=PORT
echo '{"checker":{"no-deadlock":true,"tuning":{"search.invariantFilter":"1->state(3)","search.transitionFilter":"(0->.*|1->(0))"}}}' > cfg-vc3.json
quint verify repro-unbounded.qnt --main repro_unbounded --init init --step still \
  --invariant Domains --inductive-invariant Domains --max-steps 2 \
  --backend apalache --server-endpoint localhost:PORT --apalache-config cfg-vc3.json
```

## Scaling (same target, same no-op step)

| universe                    | check-start RSS | check window | outcome                                     |
| --------------------------- | --------------- | ------------ | ------------------------------------------- |
| 2 616 shapes (7-field item) | 10.5 GB         | > 350 s      | diverges; gone at 18.0–19.0 GB (16 GB heap) |
| 600 shapes (this repro)     | 2.9 GB          | 11 m 00 s    | diverges; gone at 27.3 GiB (28 GB heap)     |
| 456 shapes                  | 1.4 GB          | 10 m 39 s    | diverges; gone at 19.4 GB (28 GB heap)      |
| 312 shapes                  | ~2 GB           | 11 m 00 s    | gone at 18.1 GB (16 GB heap)                |
| 120 shapes                  | 2.9 GB          | 6 m 37 s     | **holds**; peak 15.1 GB (16 GB heap)        |
| intake conjunct removed     | 0.8 GB          | **14 ms**    | holds; peak 2.3 GB                          |

Transition translation is linear in the universe: 314 s at 2 616, 51 s at 456,
71 s at 600. The check is not: a ~22x reduction is needed to fit 16 GB.

## Interaction

Same full pre-state and step, target = files conjunct: 14.7 s, peak 11.5 GB,
holds. Two-variable spec (intake powerset + assetByPath), target assetByPath:
568 s, peak 11.1 GB; same spec, target intake: gone at 17.8 GB. One-variable
spec (the same `setOfMaps` expression alone): 26 ms. The cost is a product of a
powerset-shaped pre-state conjunct and a negated `setOfMaps` membership.

## Actual outcome

Last progress line logged by the server:

```
2026-11-28T21:12:49,209 [io] DEBUG a.f.a.t.b.SeqModelChecker - State 1: Checking state invariant 3
```

RSS after that line (5 s samples, GiB; overall monotonic, with plateaus and
bursts): 2.9, 4.5, 7.9, 9.8, 12.2, 14.5, 19.4, 21.6, 22.5, 27.3, then the
process is gone (next sample reads 0). The client then reports one of

```
error: Connection dropped
error: Received RST_STREAM with code 0 (Call ended without gRPC status)
```

and the port is dead. No `java.lang.OutOfMemoryError`, no exception in the
server log, no `hs_err_pid*.log`. This run died at 27.3 GiB under `-Xmx28g`
(near the heap ceiling); an earlier 456-shape run died at ~20 GiB under the
same heap, below the limit. So heap exhaustion is consistent with the first
and not with the second, and no death leaves a trace either way.

## Expected

A verdict (the query is unsatisfiable: the pre-state fixes `assetByPath` and
the no-op step keeps it) or a resource error (`ResourceExhausted`/`OOM`).
Instead: unbounded growth and a silent death.

## Suggested directions

1. Subset encoding for `x.in(S.setOfMaps(V))` (the same query is instant with
   the intake conjunct absent).
2. Per-target slicing of the consecution pre-state (14 ms control).
3. A resource-bounded verdict/error instead of a silent kill.

## Environment

- Apalache 0.62.4 server mode, Linux x86_64, JRE 21; quint 0.33.1 client
- encodings `arrays` and `oopsla19` (both reproduce); heaps `-Xmx16g`, `-Xmx28g`
- `--inductive-invariant Domains --max-steps 2`

## Related

`apalache-verdict-masking-and-filter-semantics.md`,
`apalache-server-zombie-request-jvm-death.md`,
`quint-set-assignment-analysis-limits.md` (same event: the powerset form it forces).

## Fix exploration (2026-11-29, in progress)

The encoding rules behind the interaction are located in the v0.62.4
source (`tla-bmcmt`). Both set-membership rules for `x ∈ SUBSET U`
enumerate the left cell's element cells and build the **full
cross-product of element equalities** against the right cell's
elements:

- arrays encoding: `SetInRuleWithArrays.powSetIn` —
  `lazyEq.cacheEqConstraints(state, setElems.cross(powsetDomainElems))`
  (line 47), then `isSubset = ∧_{s ∈ setElems} (¬(s ∈ intake) ∨ ⋁_{u ∈ U} (u ∈ U ∧ u = s))`.
- oopsla19 encoding: `LazyEquality.subsetEq`, case SE-SUBSETEQ3 — the
  same structure via `cacheEqConstraints(leftElems.cross(rightElems))`
  (line 318, with a code comment noting a prior OOM on Paxos inductive
  invariants).

Hypothesis (superseded 2026-11-29 by instrumented runs — see
"Mechanism, confirmed" below): the pre-state's powerset membership
materializes
|U|² structural record-equality predicates (600² ≈ 360k for the
corrected model, each over 5 int fields) and the check then performs
congruence-closure work over that mass with no plateau — consistent
with the observed superlinear |U| scaling (120² = 14k completes,
456²/600² diverge).

Instrumentation status: a per-call size report was added to
`SetInRuleWithArrays.powSetIn` (left/right element counts and the
pair count, flushed per line to a dedicated file — buffered stdout is
lost to the SIGKILL-class deaths). **0 hits so far, explained 2026-11-29:**
the pre-state's `SUBSET` membership never reaches bmcmt — `Keramelizer`
(`tla-pp/.../Keramelizer.scala`, `A ∈ SUBSET B → ∀ a ∈ A: a ∈ B`,
wired in `passes/.../pp/PreproPassImpl.scala:56-57` before bmcmt)
rewrites `intake ∈ SUBSET INTAKE_UNIVERSE` into
`∀ a ∈ intake: a ∈ INTAKE_UNIVERSE`. `SetMembershipSimplifier.beforeKeramelizer`
does not fire (600-element record universe is not type-defining).
Caveat: live servers checked 2026-11-29 are all the stock
`~/.quint/apalache-dist-0.62.4` jar (`APALACHE_JAR` unset), so the 0-hits
observation is confounded — the instrumented assembly
(`apalache/target/scala-2.13/apalache-pkg-0.62.4-full.jar`, built Nov 28,
contains the markers) has not yet demonstrably served a request.
Next: (a) re-run the repro against the instrumented build to confirm
`powSetIn` stays silent post-Keramelizer — DONE 2026-11-29: dedicated
instrumented server on port 39717 (startup marker
`INSTRUMENTED-APALACHE-BUILD` in `server-39717.log`), control rung
`repro-completes.qnt` VC3 (`ctrl-vc3-completes-39717.log`): 3/3 checks
`NoError`, **zero `SE-SUBSETEQ3`/`POWSET-IN` markers, no
`powset-instrument.log`** — `powSetIn` never fires, Keramelizer
explanation confirmed on the instrumented build itself. (Wall 87 s vs
the 14 ms noted earlier — machine is shared with 4 live proof-lane
servers; timing not investigated.)
(b) Instrument the actual hot path — DONE 2026-11-29, mechanism confirmed.
Dispatch probes (`QUANT-DISPATCH`/`SETIN-DISPATCH` in the two rules'
`isApplicable`, `SKOLEM-PICK`, `PICK-POWSET`, `PICK-FUNSET`) on the
instrumented server (port 39717) show the completes control consumes all of
Domains as skolem-pick bounds (`∃t ∈ <domain>: (x' := t)`, 14 vars × pre/post;
zero `FORALL-EXPAND`/`BASIC-IN`/`SETIN-DISPATCH`). The unbounded rung differs
by exactly the intake picks plus a new phase (`div-vc3-unbounded-39717.log`,
client `error: Ran out of heap memory: Java heap space`, exit 1 — a surfaced
resource error, server survived):

- `SKOLEM-PICK: t_q$1 … powset(domHas=600)` + `PICK-POWSET: baseSize=600` —
  the pre-state intake pick over the 600-record universe (one shot, fine);
- then `∀t_1j$1 ∈ intake: t_1j$1 ∈ ApaFoldSet(…)` (Keramelizer's forall over the
  picked set) with `FORALL-EXPAND: cells=600` — unrolled to 600 copies of
  `c_i ∈ <600-element universe fold>`;
- then 37× `SETIN-DISPATCH: t_1j$1 ∈ ApaFoldSet(LET …)` and OOM — each unrolled
  copy re-evaluates the universe-building fold from scratch (fresh arena cells
  per rewrite, no sharing), dying at copy ~37 of 600. `basicIn` never fires:
  death is in universe construction, not in equality constraints.

Mechanism, confirmed: per-copy re-evaluation of the ground universe fold
inside `QuantRule.expandExistsOrForall` — O(|intake| × |U|) arena growth,
matching the superlinear scaling (120² completes, 456²/600² diverge). The old
cross-product/`powSetIn` story is dead twice over (Keramelizer eliminates the
`SUBSET` membership statically; the skolem path never calls `powSetIn`).
The `∀x∈S ∀y∈f[x]` funSet-over-powerset Keramelizer case is likewise
untriggered here (`dupeIndex` goes through `skolemExistsByPick`). Build + run
infrastructure for a local 0.62.4 build is working (sbt 1.12.11, JRE 21;
`APALACHE_JAR` override + `ALLOW_CONCURRENT=1` + special port 39717; startup
marker `INSTRUMENTED-APALACHE-BUILD`; note `sbt assembly` flake: root fat jar
sometimes not re-emitted when `tla-bmcmt` recompiles — a no-change re-run
emits it).

Fix candidates under consideration (revised 2026-11-29 for the confirmed
fold-re-evaluation mechanism):
1. Evaluate the ground universe subexpression once and share the cell across
   the unrolled copies (CSE/memoization of ground rewrites, or bind the
   universe to a cell before unrolling in `expandExistsOrForall`) — cuts
   O(|intake| × |U|) arena growth to O(|U|). Suspected core fix.
2. Pre-state slicing by target dependency for filtered invariant checks
   (sound for consecution: dropping irrelevant conjuncts weakens the
   hypothesis — the 14 ms control shows the ceiling of the gain).
3. Arena-level canonicalization of structurally-equal record cells
   (removes duplicate construction mass for the whole class; complementary).
