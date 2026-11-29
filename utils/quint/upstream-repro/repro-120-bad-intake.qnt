// Self-contained repro: Apalache consecution check grows without bound.
//
// The inductive invariant is 15 independent domain conjuncts over 15 state
// variables. Conjunct 3 (0-based) is `assetByPath.in(PATHS.setOfMaps(IDS))`.
// The step is a no-op frame over every variable, so each consecution query is
// a congruence tautology a solver refutes instantly -- except conjunct 3,
// whose check grows monotonically until the Apalache JVM dies silently.
//
// cfg.json (server):
//   {"checker": {"smt-encoding": "arrays"}}
// cfg-vc3.json (client --apalache-config):
//   {"checker": {"no-deadlock": true, "tuning": {
//     "search.invariantFilter": "1->state(3)",
//     "search.transitionFilter": "(0->.*|1->(0))"}}}
// run:
//   apalache-mc --config-file=cfg.json server --port=PORT
//   quint verify repro-unbounded.qnt --main repro_unbounded \
//     --init init --step still --invariant Domains --inductive-invariant Domains \
//     --max-steps 2 --backend apalache --server-endpoint localhost:PORT \
//     --apalache-config cfg-vc3.json
//
// `repro-completes.qnt` is the same spec without the intake conjunct (14 VCs).
module repro_unbounded {
  pure val PATHS: Set[str] = Set("p1", "p2", "p3")
  pure val HASHES: Set[int] = 0.to(1)
  pure val SMALL: Set[int] = 0.to(0)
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
    intake' = Set({ path: "p1", generation: 0, kind: "remove", mtime: 99, len: 0 }),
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
