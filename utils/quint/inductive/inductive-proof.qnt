// Inductive proof entry at the reduced instance: Domains-only TypeOK.
module inductive_proof {
  import pipeline_merged(
    PATHS = Set("p1", "p2", "p3"),
    HASHES = 0.to(1),
    SMALL = 0.to(2),
    SECOND_ROOT_PATHS = Set("p3"),
    SUBTREE_PAIRS = [{ src: "p1", dst: "p3" }],
  ).* from "./inductive-core"

  pure val IDS = 0.to(PATHS.size() + 1)
  pure val G = 7 // working value from the A6 lower bound (see plan §2.3); raise rule applies

  // Possible album itemSize aggregates: sums of up to PATHS.size() member
  // file sizes, each in SMALL (member deltas add/subtract fileSize over at
  // most PATHS.size() members). Built as a set instead of the numeric range
  // `0.to(PATHS.size() * max(SMALL))`: Apalache's constant-range analysis
  // rejects a range whose bound is a fold expression.
  // Closure of adding SMALL, PATHS.size() times, from {0}: {0 .. 2*PATHS.size()}
  // (SMALL = 0..2). Written as the range, not the fold: Apalache's inductive
  // rewriter needs the value domain expandable, and a fold-built set compiles
  // to ApaFoldSet, whose membership the checker decides unsoundly (fork #2).
  pure val ITEMSIZE_VALUES: Set[int] =
    0.to((PATHS.size() + 1) * 2)

  // ---------- finite value domains for the record-valued total maps ----------
  // Apalache's inductive rewriter needs each map in setOfMaps(KEYS, VALUES)
  // form with a finite value set. A totality-only conjunct (keys() == KEYS)
  // leaves the value type unbounded and fails the assignment analysis.

  // Every reachable FileState: a present file over HASHES x SMALL^3, or the
  // absent shape (ExternalDelete/rename zero every field). Writers: init (0s),
  // ExternalModify/ForceModify (HASHES x SMALL), ExternalDelete (0s),
  // rename/copy sites (carry source), AppSidecarEdit (sidecar 1),
  // RotateWriteSidecar (sidecar flips 1<->2), RestoreIndexed (from the
  // metadata row).
  pure def fileStateRow(ah: int, mt: int, ln: int, sc: int): FileState =
    { present: true, assetHash: ah, mtime: mt, len: ln, sidecar: sc }

  pure def fileStatesForSc(ah: int, mt: int, ln: int): Set[FileState] =
    SMALL.map(sc => fileStateRow(ah, mt, ln, sc))

  pure def fileStatesForLn(ah: int, mt: int): Set[FileState] =
    SMALL.map(ln => fileStatesForSc(ah, mt, ln)).flatten()

  pure def fileStatesForMt(ah: int): Set[FileState] =
    SMALL.map(mt => fileStatesForLn(ah, mt)).flatten()

  pure val FILESTATES: Set[FileState] =
    Set({ present: false, assetHash: 0, mtime: 0, len: 0, sidecar: 0 })
      .union(HASHES.map(ah => fileStatesForMt(ah)).flatten())

  // Reachable media AssetRecord shapes. Writers: init (initialAssetRecord),
  // WorkerApplySuccess (assetId/path/contentHash from the intake item, resets
  // albumId to 0), MoveRowRewrite/ExternalRename (path rewrite), TrashToggle
  // (isTrashed flip). A media record is keyed by assetId (smallest-free id in
  // 1..PATHS.size()+1), path is always in PATHS, contentHash in HASHES, and
  // albumId is always 0.
  pure def mediaAssetRow(aid: int, path: str, ch: int, tr: bool): AssetRecord =
    { assetId: aid, kind: "media", path: path, contentHash: ch, albumId: 0, isTrashed: tr }

  pure def mediaAssetsForTr(aid: int, path: str, ch: int): Set[AssetRecord] =
    Set(true, false).map(tr => mediaAssetRow(aid, path, ch, tr))

  pure def mediaAssetsForCh(aid: int, path: str): Set[AssetRecord] =
    HASHES.map(ch => mediaAssetsForTr(aid, path, ch)).flatten()

  pure def mediaAssetsForPath(aid: int): Set[AssetRecord] =
    PATHS.map(path => mediaAssetsForCh(aid, path)).flatten()

  pure val MEDIA_ASSETRECORDS: Set[AssetRecord] =
    1.to(PATHS.size() + 1).map(aid => mediaAssetsForPath(aid)).flatten()

  // The absent sentinel and the fixed album row complete the domain.
  pure val IDRECORDS: Set[AssetRecord] =
    Set(absentAssetRecord, initialAlbumAssetRecord).union(MEDIA_ASSETRECORDS)

  // Album MetadataRecord shapes. Only id 0 carries kind "album"; every write
  // to id 0 preserves assetHash/modified/fileSize/sidecar/converged from
  // initialAlbumMetadataRecord (0,0,0,0,true) and moves only the aggregates
  // (itemCount 0..PATHS.size(), itemSize in ITEMSIZE_VALUES) and hasShareList.
  // The itemSize lower bound 0 is the coherent range, so a domain state that
  // subtracts below it is a genuine consecution failure.
  // ALBUM rows receive the file's identity fields on every rotate/finish
  // write (RotateFinish copies files.get(p).{assetHash, mtime, len, sidecar}
  // into the row while preserving the aggregates), so the universe must vary
  // them exactly like the media branch. The fixed-zero form under-modeled the
  // writes and produced a spurious vc=0 violation (an album row with
  // sidecar != 0 was outside the album value domain).
  pure def albumMetaRow(ic: int, isz: int, ah: int, md: int, fs: int, sc: int, hs: bool): MetadataRecord =
    { kind: "album", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
      converged: true, itemCount: ic, itemSize: isz, hasShareList: hs }

  // Built by `.map`/`.flatten` over ranges, not `.fold`: the compiled form is
  // an expandable UNION of comprehensions, not an ApaFoldSet (fork #2). The
  // product is a chain of single-step defs because the parser rejects ~6
  // nested `.map(x =>` lambdas in one expression.
  pure def albumRowsForHs(ic: int, isz: int, ah: int, md: int, fs: int, sc: int): Set[MetadataRecord] =
    Set(true, false).map(hs => albumMetaRow(ic, isz, ah, md, fs, sc, hs))

  pure def albumRowsForSc(ic: int, isz: int, ah: int, md: int, fs: int): Set[MetadataRecord] =
    SMALL.map(sc => albumRowsForHs(ic, isz, ah, md, fs, sc)).flatten()

  pure def albumRowsForFs(ic: int, isz: int, ah: int, md: int): Set[MetadataRecord] =
    SMALL.map(fs => albumRowsForSc(ic, isz, ah, md, fs)).flatten()

  pure def albumRowsForMd(ic: int, isz: int, ah: int): Set[MetadataRecord] =
    SMALL.map(md => albumRowsForFs(ic, isz, ah, md)).flatten()

  pure def albumRowsForAh(ic: int, isz: int): Set[MetadataRecord] =
    HASHES.map(ah => albumRowsForMd(ic, isz, ah)).flatten()

  pure def albumRowsForIsz(ic: int): Set[MetadataRecord] =
    ITEMSIZE_VALUES.map(isz => albumRowsForAh(ic, isz)).flatten()

  pure val ALBUM_METARECORDS: Set[MetadataRecord] =
    0.to(PATHS.size() + 1).map(ic => albumRowsForIsz(ic)).flatten()

  // Media MetadataRecord shapes. Writers: init (0s) and WorkerApplySuccess
  // (assetHash/modified/fileSize/sidecar from the intake item); converged is
  // always true, media itemCount/itemSize stay 0, hasShareList stays false.
  pure def mediaMetaRow(ah: int, md: int, fs: int, sc: int): MetadataRecord =
    { kind: "media", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
      converged: true, itemCount: 0, itemSize: 0, hasShareList: false }

  pure def mediaRowsForSc(ah: int, md: int, fs: int): Set[MetadataRecord] =
    SMALL.map(sc => mediaMetaRow(ah, md, fs, sc))

  pure def mediaRowsForFs(ah: int, md: int): Set[MetadataRecord] =
    SMALL.map(fs => mediaRowsForSc(ah, md, fs)).flatten()

  pure def mediaRowsForMd(ah: int): Set[MetadataRecord] =
    SMALL.map(md => mediaRowsForFs(ah, md)).flatten()

  pure val MEDIA_METARECORDS: Set[MetadataRecord] =
    HASHES.map(ah => mediaRowsForMd(ah)).flatten()

  // Per-slot value domains for the split metadata table. The album slot (id 0)
  // can only hold the absent sentinel or an album shape, the media slots
  // (MEDIA_IDS) the absent sentinel or a media shape. Splitting the value
  // domain per slot keeps each map's set small instead of multiplying the
  // union over every id.
  pure val ALBUM_PAYLOAD_DOMAIN: Set[MetadataRecord] =
    Set(absentMetadataRecord).union(ALBUM_METARECORDS)

  pure val MEDIA_PAYLOAD_DOMAIN: Set[MetadataRecord] =
    Set(absentMetadataRecord).union(MEDIA_METARECORDS)

  // Finite universe for the intake queue (a set of records, so `.in` is the
  // assignment-analysis form Apalache accepts; a forall/contains conjunct is
  // not recognised as a domain). Reachable shapes only: remove items carry
  // zero identity (mtime/len absent), watcher/scan items carry a file snapshot
  // with mtime absent-or-in-SMALL and len in SMALL, matching
  // tasks/queue/intake.rs:63-76 and worker.rs enqueued_identity/is_stale.
  // |INTAKE_UNIVERSE| = 3 * 8 * (1 + 2 * 4 * 3) = 600.
  pure def intakeItemRow(path: str, gen: int, kind: str, mt: int, ln: int): IntakeItem =
    { path: path, generation: gen, kind: kind, mtime: mt, len: ln }

  pure def intakeForLn(path: str, gen: int, kind: str, mt: int): Set[IntakeItem] =
    SMALL.map(ln => intakeItemRow(path, gen, kind, mt, ln))

  pure def intakeForMt(path: str, gen: int, kind: str): Set[IntakeItem] =
    Set(ABSENT).union(SMALL).map(mt => intakeForLn(path, gen, kind, mt)).flatten()

  pure def intakeForKind(path: str, gen: int): Set[IntakeItem] =
    Set("watcher", "scan").map(kind => intakeForMt(path, gen, kind)).flatten()

  pure def intakeForGen(path: str): Set[IntakeItem] =
    0.to(G).map(gen => intakeForKind(path, gen)).flatten()

  pure def intakeRemoveForGen(path: str): Set[IntakeItem] =
    0.to(G).map(gen => intakeItemRow(path, gen, "remove", ABSENT, ABSENT))

  pure val INTAKE_UNIVERSE: Set[IntakeItem] =
    PATHS.map(path => intakeForGen(path)).flatten()
      .union(PATHS.map(path => intakeRemoveForGen(path)).flatten())

  // Every state var bounded by a constant finite set. Each total map is in
  // setOfMaps form (keys x finite value set) as the inductive rewriter needs.
  // The metadata table is split by slot kind: the album row (key 0) and the
  // media rows (MEDIA_IDS) are disjoint maps with disjoint value domains, so
  // neither carries the other's record shapes.
  val Domains: bool =
    albumPayload.in(Set(0).setOfMaps(ALBUM_PAYLOAD_DOMAIN)) and
    mediaPayload.in(MEDIA_IDS.setOfMaps(MEDIA_PAYLOAD_DOMAIN)) and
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

  val TypeOK: bool = Domains

  // ---------- section: round 1 — KeyCoherent ----------
  // Plan §3.2 item 2. The source predicates live in pipeline/merged.qnt in the
  // sparse encoding (`keys()`-based); each is restated here over the total maps
  // with the `kind != "absent"` / `get(p) != 0` sentinel presence tests.

  // Port of merged.qnt:2805 WithinBounds:
  //   files.keys() == PATHS, generations.keys() == PATHS,
  //   sweepPending.keys() == ROOTS, intake.forall(i => i.path.in(PATHS)).
  // All four are absorbed by Domains: `T.in(KEYS.setOfMaps(V))` is the set of
  // total maps over exactly KEYS, and INTAKE_UNIVERSE is built over PATHS, so
  // the intake path bound holds by construction. The source predicate is
  // therefore redundant under the total encoding and contributes no conjunct
  // of its own; the binding stays as the named anchor for that assessment.
  val WithinBoundsCore: bool = true

  // Port of merged.qnt:2815 AssetIdKeyCoherent to the absent sentinel. The
  // sparse form quantifies over `assetById.keys()`, i.e. present rows only;
  // here the absent slots carry assetId 0 (absentAssetRecord), so the sentinel
  // branch is explicit. Not implied by Domains: IDRECORDS admits a media
  // record at any key, so an incoherent key is a domain state. The `Core` suffix
  // avoids the QNT101 clash with the core's sparse definition, which the `.*`
  // import already brings into scope; the sparse form cannot be reused because
  // its quantification over `keys()` (= IDS) would also demand assetId == id
  // on the absent slots.
  val AssetIdKeyCoherentCore: bool =
    IDS.forall(id =>
      assetById.get(id).kind == "absent" or assetById.get(id).assetId == id
    )

  // Partner conjunct on the metadata table (plan §4.1, the kind/key
  // shape-copy hole). Reachable metadata kinds are pinned by slot: the album
  // slot (id 0) never carries kind "media" and the media slots never carry
  // kind "album". Every writer preserves the stored kind (AppSidecarEdit,
  // RestoreIndexed, TrashToggle, the album deltas) or wipes the row to absent
  // (ApiRemove, RemoveIdOnly, SweepRemoveBatchApply, DbLoss), so no action
  // moves "album" off id 0 or writes "media" onto it.
  // Two implications, not a biconditional: DbLoss leaves id 0 absent. The
  // conjunct matters for consecution because WorkerApplySuccess copies the
  // stored kind at the resolved media id (core:1094): an album kind on a
  // media slot would be copied onto a media row, outside
  // MEDIA_PAYLOAD_DOMAIN.
  val MetadataKeyCoherent: bool =
    albumPayload.get(0).kind != "media" and
    MEDIA_IDS.forall(id => mediaPayload.get(id).kind != "album")

  // Present-record budget: album row plus one row per path. The move-over-ghost
  // orphan source is closed (REQ-17 retraction, 96cf8827 + 9a73a5ec) and the
  // mapping-only prune is gone (sweep reconciliation, 24453be3), so no action
  // can create a present record without a path to own it. nextFreeId
  // (core:512) scans the media slots for the lowest absent record.
  // Ghost records (stale path claims, backend-faithful per the 2026-12-04
  // lockstep audit) can be re-indexed into the spare id slot, so the present
  // count can reach the full domain size (PATHS.size() + 2 = 5 at the reduced
  // instance) via individually-legal steps. The bound is therefore the full
  // domain, not "album + one per path"; the real exclusion of over-count
  // states is the row-ownership conjuncts of later rounds (this comment's
  // original plan), not a tighter count.
  val IdBudget: bool =
    IDS.fold(0, (acc, id) =>
      acc + (if (assetById.get(id).kind != "absent") 1 else 0)
    ) <= PATHS.size() + 2

  // Round-1 group; the pre-filter checks this name so a counterexample reports
  // the group, and each conjunct above is also checkable by name.
  val KeyCoherent: bool =
    WithinBoundsCore and AssetIdKeyCoherentCore and MetadataKeyCoherent and IdBudget

  // Round 1's checked invariant: the Domains floor + the KeyCoherent group
  // (plan §3.2 items 1-2). Checked with the partitioned protocol (see plan
  // §4.2 amendment): no-deadlock, VC batches via invariantFilter, transition
  // partitions via transitionFilter; the composed verdict = every VC of this
  // invariant holds over every transition.
  val Round1: bool = TypeOK and KeyCoherent

  // ---------- section: round 2 — ReachInv ----------
  // The shape track's banked reachability rows (proof.qnt:156-177 in the
  // sparse `keys()` encoding) plus the album-row co-presence fact. Each row
  // predicate is restated over the total maps with the same sentinel
  // translation as round 1:
  //   not(assetByPath.keys().contains(p))  ->  assetByPath.get(p) == 0
  //   not(assetById.keys().contains(id))   ->  assetById.get(id).kind == "absent"
  //   metadataPayload.keys().contains(id)  ->  payloadRow(id).kind != "absent"
  //   dupeIndex.keys().contains(h)         ->  h.in(HASHES)
  // The third row reads through the core's composed `payloadRow` view, which
  // selects the album slot at id 0 and the media map otherwise.
  // The last one is the slice-6 dupeIndex domain form: dupeIndex is total over
  // HASHES, so the key-membership guard is exactly hash-domain membership.
  // The absent AssetRecord sentinel carries contentHash -1, which is what the
  // source's `contentHash < 0` disjunct is for.

  // Every path row resolves to a record whose content hash is indexed back to
  // the path (or the row or record is absent).
  def DupeCompleteRow(p: str): bool =
    assetByPath.get(p) == 0 or
    assetById.get(assetByPath.get(p)).kind == "absent" or
    assetById.get(assetByPath.get(p)).contentHash < 0 or
    (assetById.get(assetByPath.get(p)).contentHash.in(HASHES) and
      dupeIndex.get(assetById.get(assetByPath.get(p)).contentHash).contains(assetByPath.get(p)))

  // Every path row's record has its metadata payload row.
  def MetadataCompleteRow(p: str): bool =
    assetByPath.get(p) == 0 or
    assetById.get(assetByPath.get(p)).kind == "absent" or
    payloadRow(assetByPath.get(p)).kind != "absent"

  // Every path row's record names the path that points at it.
  def PathConsistentRow(p: str): bool =
    assetByPath.get(p) == 0 or
    assetById.get(assetByPath.get(p)).kind == "absent" or
    assetById.get(assetByPath.get(p)).path == p

  // Every path row with both rows present has the converged flag set.
  def ConvergedFlagSetRow(p: str): bool =
    assetByPath.get(p) == 0 or
    assetById.get(assetByPath.get(p)).kind == "absent" or
    payloadRow(assetByPath.get(p)).kind == "absent" or
    payloadRow(assetByPath.get(p)).converged

  val DupeCompleteRowAll: bool = PATHS.forall(p => DupeCompleteRow(p))
  val MetadataCompleteRowAll: bool = PATHS.forall(p => MetadataCompleteRow(p))
  val PathConsistentRowAll: bool = PATHS.forall(p => PathConsistentRow(p))
  val ConvergedFlagSetRowAll: bool = PATHS.forall(p => ConvergedFlagSetRow(p))

  // Album-row co-presence (A3 disposition: total-map encoding, no model fix).
  // The album record at id 0 and its payload are created together by init
  // (initialAlbumAssetRecord/initialAlbumMetadataRecord) and wiped together by
  // DbLoss; no other action touches assetById at id 0 (every record write is
  // keyed by a non-zero id: nextFreeId starts at 1, and the path-row writers
  // guard on assetByPath.get(p) != 0 or rows.keys().contains(p)). Every write
  // to albumPayload at id 0 preserves `kind: albumPayload.get(0).kind`
  // behind a `get(0).kind != "absent"` guard (albumPayloadAfterRetraction,
  // ApiRemove, WorkerRemoveApply, SweepRemoveBatchApply, UploadIndexed,
  // RemoveIdOnly, AlbumShareEdit, TrashToggle), so a present album row stays
  // present and an absent one is never re-created. Presence therefore moves
  // only in lockstep.
  val AlbumRowCoherent: bool =
    (assetById.get(0).kind != "absent") iff (albumPayload.get(0).kind != "absent")

  // Round 2's checked invariant: the round-1 group plus the banked
  // reachability rows and the album-row co-presence fact.
  val Round2: bool =
    Round1 and
    DupeCompleteRowAll and
    MetadataCompleteRowAll and
    PathConsistentRowAll and
    ConvergedFlagSetRowAll and
    AlbumRowCoherent

  // ---------- section: round 2b — album aggregate bound ----------
  // Promotion of the core's test-only album conjuncts (AlbumStatsNoPhantom,
  // core test section) into the proof entry. The core asserts the aggregate
  // bounds only in `run` blocks, so they are run-level evidence, not part of a
  // checked invariant; making the album-row universe bound derivable from
  // state needs them as a conjunct. Only id 0 is ever an album (round 1's
  // MetadataKeyCoherent), so the NoPhantom count and size halves are restated
  // for the single album row, with the total-map sentinel guards of the
  // neighbouring conjuncts. The member set is every present, non-trashed
  // record whose albumId is 0; in this model that is exactly the media rows
  // (every media write pins albumId 0, the absent and album sentinels carry
  // -1). The <= form comes first because it is the bound the round needs; the
  // full == form (AlbumStatsConsistent) is a later ladder item.
  def AlbumItemCountBound: bool =
    assetById.get(0).kind == "absent" or
    albumPayload.get(0).itemCount <=
      0.to(PATHS.size() + 1).filter(m =>
        assetById.get(m).albumId == 0 and
        assetById.get(m).kind != "absent" and
        not(assetById.get(m).isTrashed)
      ).size()

  def AlbumItemSizeBound: bool =
    assetById.get(0).kind == "absent" or
    albumPayload.get(0).itemSize <=
      0.to(PATHS.size() + 1).filter(m =>
        assetById.get(m).albumId == 0 and
        assetById.get(m).kind != "absent" and
        not(assetById.get(m).isTrashed)
      ).fold(0, (acc, m) =>
        acc + (if (payloadRow(m).kind != "absent") payloadRow(m).fileSize else 0)
      )

  // Group val so a counterexample names the group, not the half that broke.
  val AlbumAggregateBound: bool = AlbumItemCountBound and AlbumItemSizeBound

  // Round 2b = Round 2 + the album aggregate bound (the promotion of the
  // core's test-only conjuncts; ladder item 3.5).
  val Round2b: bool = Round2 and AlbumAggregateBound

  // ---------- section: round 3 — GuardSupport ----------
  // Plan §3.2 item 4. The model-fidelity guard classes and the state fact
  // each leaves behind. Three classes carry a state conjunct; the other two
  // are recorded below the conjuncts, with the reason no conjunct remains.

  // Resolvability. The worker actions read the record table and the metadata
  // table at the same resolved id (`assetById.get(assetByPath.get(it.path))`
  // and `mediaPayload.get(assetByPath.get(it.path))`: WorkerApplySuccess,
  // UploadIndexed, WorkerSkipUnchanged). The intake-quantified form ("every
  // intake item's path has a row whose record exists") is not reachable:
  // ApiRemove drops a row and ApiUpload then queues an item for the rowless
  // path, while RemoveIdOnly leaves a row whose record is absent and
  // SubmitScan queues a fresh item on it.
  // The read pair still resolves because both tables are total (Domains) and
  // every use tests `.kind != "absent"` first; the state fact those paired
  // tests rely on is that they agree at every id: the record row and its
  // metadata row are present together or absent together. The album slot is
  // the id-0 instance (also AlbumRowCoherent, round 2); the media slots cover
  // the path-row ids, including the torn-row shape the reuse-or-heal branches
  // are written for.
  val Resolvable: bool =
    ((assetById.get(0).kind != "absent") iff (albumPayload.get(0).kind != "absent")) and
    MEDIA_IDS.forall(id =>
      (assetById.get(id).kind != "absent") iff (mediaPayload.get(id).kind != "absent")
    )

  // Identity-freshness. The worker actions partition intake by generation:
  // WorkerSkipSuperseded takes `it.generation < generations.get(it.path)`
  // (core:1053); WorkerApplySuccess (core:1013), WorkerSkipStale (core:1070)
  // and WorkerSkipUnchanged (core:1090) take `==`. Freshness is decidable
  // from state only if no queued item carries a generation ahead of its
  // path's counter. Every writer stamps the item with the value it stores in
  // generations (SubmitScan/SubmitWatcherIndex core:962-963, ApiUpload
  // core:849-850, ScanRoot core:1168-1173, ExternalRenameFile core:563-566)
  // and the counters only satSucc, except DbLoss (core:751), which also
  // clears intake, so the `==`/`<` split is exhaustive. The identity-match
  // conjunct the skip itself needs (record contentHash == item hash,
  // core:1105-1106) is an action precondition, not a state fact: a fresh
  // watcher/scan item's stored snapshot can differ from both the file and the
  // row, because the environment changes the file without bumping the counter
  // (ExternalModify core:520-536) — the state WorkerSkipStale exists for.
  val IntakeEpochBound: bool =
    intake.forall(it => it.generation <= generations.get(it.path))

  // Batch accumulation. SweepEnumerate (core:1731-1744) queues each candidate
  // at `generations.get(p)` and preserves the other root's entries, so a
  // queued entry carries the epoch it was enumerated at. The token is never
  // ahead of its path's counter: the writers after enumeration keep the entry
  // or clear it (SweepRecheck core:1760-1770, SweepRemoveBatchApply core:1834)
  // or reset all of them (ProcessCrash core:716, DbLoss core:754), and the
  // counter only satSucc. The stronger SweepRecheckBatchClean (core:2306) is
  // the recheck's precondition, not a state invariant: ExternalModify
  // (core:520-536) can make a queued path's file present again before the
  // recheck, which is the dirty case the recheck clears.
  val SweepBatchEpochBound: bool =
    PATHS.forall(p => sweepBatch.get(p) == -1 or sweepBatch.get(p) <= generations.get(p))

  // Lease-held and eager-evaluation totality contribute no conjunct:
  //   - Lease-held: leasedPaths is not stable, so "a leased endpoint has a row
  //     and a record" is not reachable. RotateWriteSidecar leases a rowed path
  //     (core:797) whose record can be absent (RemoveIdOnly core:2342);
  //     ApiRemove (core:865-878) clears a row under a held lease; and
  //     MoveLeaseAcquire (core:1846-1861) and ApiMoveFsOnly (core:1705-1720)
  //     lease a destination without requiring a row for it. The property the
  //     class names is carried by the finishers' guards, which require the
  //     lease and re-resolve the record: MoveRowRewrite (core:1874-1878),
  //     RotateFinish (core:821-825).
  //   - Eager-evaluation totality: a construction discipline over action
  //     bodies — every `.get` is total or sits behind a `.kind != "absent"`
  //     guard (core:1016-1037, 1791-1833). Its state content is the totality
  //     in Domains plus the presence agreement in Resolvable; no separate
  //     conjunct remains.
  val GuardSupport: bool =
    Resolvable and IntakeEpochBound and SweepBatchEpochBound

  // Round 3's checked invariant: round 2 plus the guard-support group.
  // The base is Round2b, not Round2: the ladder is cumulative, and the
  // album aggregate bound is what keeps the album aggregates inside their
  // Domains universe (without it, a state with itemCount 4 / itemSize 8 and
  // zero members is a Round3 state and a further add steps outside the
  // universe — the 2026-12-06 Round3 t200-299 counterexample).
  val Round3: bool = Round2b and GuardSupport

  // ---------- section: round 4 — goal-directed quiescent agreement ----------
  // Plan §3.2 preamble: the coherence list is a starting set; the final I
  // needs goal-directed, phase-progress-aware conjuncts restated as a global
  // invariant. This round states CompletionInvariant's antecedent as a state
  // predicate and splits its consequent per path and aspect, so every VC
  // names the aspect that broke.
  //
  // The per-aspect formulas are the core's Converged (core:354) and
  // AspectAligned (core:1645) bodies translated to the total-map sentinel
  // forms. Under Domains, a media record's contentHash is in HASHES and the
  // absent sentinel's is -1, so the core's `contentHash < 0 or f(hash)` reads
  // become explicit domain-guarded reads; that keeps every thumbPresent /
  // dupeIndex read inside the map domain.
  //
  // Item 5's literal NoLostUpload (core:306) and NoPermanentStale (core:324)
  // are not state invariants: both are settled-state (ASS-6) properties. The
  // witnesses are ExternalModify/ForceModify before a submit, generation
  // bumps that queue nothing (SidecarEditPartial core:1897, MoveLeaseAcquire
  // core:1846), and ExternalDelete before the root's sweep. The core's own
  // skipStaleTest (core:1273-1277) asserts a reachable ¬NoPermanentStale
  // state. Their goal-relevant content is the antecedent-gated form below.

  // CompletionInvariant's antecedent, as a state predicate.
  def GoalGate: bool =
    phase == 2 and scannedRoots == ROOTS and Quiescent

  // Present file => the path has a row.
  val GoalPresencePresent: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or not(files.get(p).present) or assetByPath.get(p) != 0
      )

  // A path row => the file is present (no ghost row). Together with the
  // conjunct above this is Converged's `present == (row != 0)`.
  val GoalPresenceAbsent: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or assetByPath.get(p) == 0 or not(files.get(p).present)
      )

  // The resolved record exists, names the same path, and stores the file's
  // content hash.
  def GoalRecordHolds(p: str): bool =
    assetByPath.get(p) != 0 and
    assetById.get(assetByPath.get(p)).kind != "absent" and
    assetById.get(assetByPath.get(p)).path == p and
    assetById.get(assetByPath.get(p)).contentHash == files.get(p).assetHash

  val GoalRecord: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or not(files.get(p).present) or GoalRecordHolds(p)
      )

  // The metadata payload exists and carries the file's four-field snapshot.
  def GoalMetadataHolds(p: str): bool =
    payloadRow(assetByPath.get(p)).kind != "absent" and
    payloadRow(assetByPath.get(p)).assetHash == files.get(p).assetHash and
    payloadRow(assetByPath.get(p)).modified == files.get(p).mtime and
    payloadRow(assetByPath.get(p)).fileSize == files.get(p).len and
    payloadRow(assetByPath.get(p)).sidecar == files.get(p).sidecar

  val GoalMetadata: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or not(files.get(p).present) or GoalMetadataHolds(p)
      )

  val GoalConvergedFlag: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or not(files.get(p).present) or
        payloadRow(assetByPath.get(p)).converged
      )

  def GoalThumbHolds(p: str): bool = {
    val h = assetById.get(assetByPath.get(p)).contentHash
    h < 0 or (h.in(HASHES) and thumbPresent.get(h))
  }

  val GoalThumb: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or not(files.get(p).present) or GoalThumbHolds(p)
      )

  def GoalDupeHolds(p: str): bool = {
    val h = assetById.get(assetByPath.get(p)).contentHash
    h < 0 or (h.in(HASHES) and dupeIndex.get(h).contains(assetByPath.get(p)))
  }

  val GoalDupe: bool =
    GoalGate implies
      PATHS.forall(p =>
        p.in(unprocessable) or not(files.get(p).present) or GoalDupeHolds(p)
      )

  // Round 4's checked invariant: round 3 plus the goal-directed group.
  val Round4: bool =
    Round3 and
    GoalPresencePresent and
    GoalPresenceAbsent and
    GoalRecord and
    GoalMetadata and
    GoalConvergedFlag and
    GoalThumb and
    GoalDupe

  // ---------- section: state-property init ----------
  // initI is the nondet init for the goal-implication check:
  //   quint verify utils/quint/inductive/inductive-proof.qnt --main inductive_proof \
  //     --init initI --step Skip --invariant CompletionInvariant --backend apalache
  // Skip stutters every var, so the check is a state property: every state
  // drawn here must satisfy CompletionInvariant.
  //
  // The draw space is the product of the finite domains above. Quint actions
  // can only bind primed vars by assignment (`x' = e`), so a domain
  // constraint on a not-yet-drawn var is written as a draw from its set.
  // Each draw target is the right-hand set of the matching Domains conjunct;
  // the two must change together when a domain changes. A conjunct that
  // narrows the draw beyond a single var's domain cannot be read back from
  // the primed state inside the action; such a guard must be evaluated on
  // the local draw bindings (or folded into the checked invariant).
  action initI: bool = {
    nondet albumPayload0 = Set(0).setOfMaps(ALBUM_PAYLOAD_DOMAIN).oneOf()
    nondet mediaPayload0 = MEDIA_IDS.setOfMaps(MEDIA_PAYLOAD_DOMAIN).oneOf()
    nondet files0 = PATHS.setOfMaps(FILESTATES).oneOf()
    nondet generations0 = PATHS.setOfMaps(0.to(G)).oneOf()
    nondet assetByPath0 = PATHS.setOfMaps(IDS).oneOf()
    nondet assetById0 = IDS.setOfMaps(IDRECORDS).oneOf()
    nondet dupeIndex0 = HASHES.setOfMaps(IDS.powerset()).oneOf()
    nondet thumbPresent0 = HASHES.setOfMaps(Set(true, false)).oneOf()
    nondet sweepPending0 = ROOTS.setOfMaps(Set(true, false)).oneOf()
    nondet sweepBatch0 = PATHS.setOfMaps(Set(-1).union(0.to(G))).oneOf()
    nondet leasedPaths0 = PATHS.powerset().oneOf()
    nondet unprocessable0 = PATHS.powerset().oneOf()
    nondet intake0 = INTAKE_UNIVERSE.powerset().oneOf()
    nondet phase0 = 0.to(2).oneOf()
    nondet scannedRoots0 = ROOTS.powerset().oneOf()
    nondet faults0 = 0.to(1).oneOf()
    all {
      albumPayload' = albumPayload0,
      mediaPayload' = mediaPayload0,
      files' = files0,
      generations' = generations0,
      assetByPath' = assetByPath0,
      assetById' = assetById0,
      dupeIndex' = dupeIndex0,
      thumbPresent' = thumbPresent0,
      sweepPending' = sweepPending0,
      sweepBatch' = sweepBatch0,
      leasedPaths' = leasedPaths0,
      unprocessable' = unprocessable0,
      intake' = intake0,
      phase' = phase0,
      scannedRoots' = scannedRoots0,
      faults' = faults0,
    }
  }

  // ---------- section: saturated-comparison witness (plan §2.3) ----------
  // Eight submits on one path: the generation token saturates at G on the
  // seventh bump, so the eighth item carries token G while eight logical
  // generations have passed, and the Set collapses it onto the seventh
  // item (same path, token, kind and file snapshot). This is the aliasing
  // the polarity argument (SCOPE-18) must cover: the saturated item reads
  // fresh (== comparison), i.e. extra work that the backstop re-derives,
  // never a fresh item reading older.
  run saturatedComparisonWitness = initCompletion
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(Stay(SubmitScan("p1")))
    .then(all {
      assert(
        generations.get("p1") == G and
        intake.exists(i => i.path == "p1" and i.generation == G) and
        intake.size() == 7
      ),
      files' = files,
      generations' = generations,
      intake' = intake,
      assetById' = assetById, assetByPath' = assetByPath, dupeIndex' = dupeIndex, albumPayload' = albumPayload, mediaPayload' = mediaPayload, thumbPresent' = thumbPresent,
      sweepPending' = sweepPending,
      unprocessable' = unprocessable,
      sweepBatch' = sweepBatch,
      leasedPaths' = leasedPaths,
      phase' = phase,
      scannedRoots' = scannedRoots,
      faults' = faults,
    })
}
