// B5 regression: the fold-built value domains (OLD) and the map-built
// replacements now in inductive-proof.qnt (NEW) are element-wise equal.
//
// A fold-built set compiles to ApaFoldSet, whose membership Apalache's
// inductive check decides unsoundly (fork issue #2). B5 rebuilt the seven
// finite value-domain sets with `.map`/`.flatten` over ranges so the
// compiled form is an expandable UNION of comprehensions. This test pins
// that the rebuild changed no elements. Run with:
//   quint test utils/quint/scripts/b5-set-equality.qnt
//   (or `just quint b5-equality`)
module b5_set_equality {
  import pipeline_merged(
    PATHS = Set("p1", "p2", "p3"),
    HASHES = 0.to(1),
    SMALL = 0.to(2),
    SECOND_ROOT_PATHS = Set("p3"),
    SUBTREE_PAIRS = [{ src: "p1", dst: "p3" }],
  ).* from "../inductive/inductive-core"

  pure val G = 7

  // ---- OLD (fold) ----
  pure val ITEMSIZE_VALUES_OLD: Set[int] =
    1.to(PATHS.size()).fold(Set(0), (acc, _) =>
      acc.union(acc.fold(Set(), (acc2, s) => SMALL.map(x => s + x).union(acc2))))
  pure val ALBUM_OLD: Set[MetadataRecord] =
    0.to(PATHS.size() + 1).fold(Set(), (accC, ic) =>
      accC.union(ITEMSIZE_VALUES_OLD.fold(Set(), (accS, isz) =>
        Set(true, false).fold(accS, (accB, hs) =>
          HASHES.fold(accB, (accH, ah) =>
            SMALL.fold(accH, (accM, md) =>
              SMALL.fold(accM, (accL, fs) =>
                SMALL.map(sc => { kind: "album", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
                  converged: true, itemCount: ic, itemSize: isz, hasShareList: hs }).union(accL))))))))
  pure val MEDIA_OLD: Set[MetadataRecord] =
    HASHES.fold(Set(), (accH, ah) =>
      SMALL.fold(accH, (accM, md) =>
        SMALL.fold(accM, (accL, fs) =>
          SMALL.map(sc => { kind: "media", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
            converged: true, itemCount: 0, itemSize: 0, hasShareList: false }).union(accL))))
  pure val FILE_OLD: Set[FileState] =
    Set({ present: false, assetHash: 0, mtime: 0, len: 0, sidecar: 0 }).union(
      HASHES.fold(Set(), (accH, ah) =>
        SMALL.fold(accH, (accM, mt) =>
          SMALL.fold(accM, (accL, ln) =>
            accL.union(SMALL.map(sc => { present: true, assetHash: ah, mtime: mt, len: ln, sidecar: sc }))))))

  // ---- NEW (map), mirrored from inductive-proof.qnt ----
  pure val ITEMSIZE_VALUES_NEW: Set[int] = 0.to(PATHS.size() * 2)
  pure def albumMetaRow(ic: int, isz: int, ah: int, md: int, fs: int, sc: int, hs: bool): MetadataRecord =
    { kind: "album", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
      converged: true, itemCount: ic, itemSize: isz, hasShareList: hs }
  pure def aHs(ic: int, isz: int, ah: int, md: int, fs: int, sc: int): Set[MetadataRecord] =
    Set(true, false).map(hs => albumMetaRow(ic, isz, ah, md, fs, sc, hs))
  pure def aSc(ic: int, isz: int, ah: int, md: int, fs: int): Set[MetadataRecord] =
    SMALL.map(sc => aHs(ic, isz, ah, md, fs, sc)).flatten()
  pure def aFs(ic: int, isz: int, ah: int, md: int): Set[MetadataRecord] =
    SMALL.map(fs => aSc(ic, isz, ah, md, fs)).flatten()
  pure def aMd(ic: int, isz: int, ah: int): Set[MetadataRecord] =
    SMALL.map(md => aFs(ic, isz, ah, md)).flatten()
  pure def aAh(ic: int, isz: int): Set[MetadataRecord] =
    HASHES.map(ah => aMd(ic, isz, ah)).flatten()
  pure def aIsz(ic: int): Set[MetadataRecord] =
    ITEMSIZE_VALUES_NEW.map(isz => aAh(ic, isz)).flatten()
  pure val ALBUM_NEW: Set[MetadataRecord] =
    0.to(PATHS.size() + 1).map(ic => aIsz(ic)).flatten()
  pure def mediaMetaRow(ah: int, md: int, fs: int, sc: int): MetadataRecord =
    { kind: "media", assetHash: ah, modified: md, fileSize: fs, sidecar: sc,
      converged: true, itemCount: 0, itemSize: 0, hasShareList: false }
  pure def mSc(ah: int, md: int, fs: int): Set[MetadataRecord] = SMALL.map(sc => mediaMetaRow(ah, md, fs, sc))
  pure def mFs(ah: int, md: int): Set[MetadataRecord] = SMALL.map(fs => mSc(ah, md, fs)).flatten()
  pure def mMd(ah: int): Set[MetadataRecord] = SMALL.map(md => mFs(ah, md)).flatten()
  pure val MEDIA_NEW: Set[MetadataRecord] = HASHES.map(ah => mMd(ah)).flatten()
  pure def fileStateRow(ah: int, mt: int, ln: int, sc: int): FileState =
    { present: true, assetHash: ah, mtime: mt, len: ln, sidecar: sc }
  pure def fSc(ah: int, mt: int, ln: int): Set[FileState] = SMALL.map(sc => fileStateRow(ah, mt, ln, sc))
  pure def fLn(ah: int, mt: int): Set[FileState] = SMALL.map(ln => fSc(ah, mt, ln)).flatten()
  pure def fMt(ah: int): Set[FileState] = SMALL.map(mt => fLn(ah, mt)).flatten()
  pure val FILE_NEW: Set[FileState] =
    Set({ present: false, assetHash: 0, mtime: 0, len: 0, sidecar: 0 })
      .union(HASHES.map(ah => fMt(ah)).flatten())

  // ---- INTAKE_UNIVERSE old vs new ----
  pure val INTAKE_OLD: Set[IntakeItem] =
    PATHS.fold(Set(), (accP, path) =>
      0.to(G).fold(accP, (accG, gen) =>
        accG.union(
          Set({ path: path, generation: gen, kind: "remove", mtime: ABSENT, len: ABSENT })
            .union(
              Set("watcher", "scan").fold(Set(), (accK, kind) =>
                Set(ABSENT).union(SMALL).fold(accK, (accM, mt) =>
                  SMALL.map(ln => { path: path, generation: gen, kind: kind, mtime: mt, len: ln }).union(accM)))))))
  pure def iRow(path: str, gen: int, kind: str, mt: int, ln: int): IntakeItem =
    { path: path, generation: gen, kind: kind, mtime: mt, len: ln }
  pure def iLn(path: str, gen: int, kind: str, mt: int): Set[IntakeItem] =
    SMALL.map(ln => iRow(path, gen, kind, mt, ln))
  pure def iMt(path: str, gen: int, kind: str): Set[IntakeItem] =
    Set(ABSENT).union(SMALL).map(mt => iLn(path, gen, kind, mt)).flatten()
  pure def iKind(path: str, gen: int): Set[IntakeItem] =
    Set("watcher", "scan").map(kind => iMt(path, gen, kind)).flatten()
  pure def iGen(path: str): Set[IntakeItem] =
    0.to(G).map(gen => iKind(path, gen)).flatten()
  pure def iRem(path: str): Set[IntakeItem] =
    0.to(G).map(gen => iRow(path, gen, "remove", ABSENT, ABSENT))
  pure val INTAKE_NEW: Set[IntakeItem] =
    PATHS.map(path => iGen(path)).flatten().union(PATHS.map(path => iRem(path)).flatten())

  run testIntake = {
    INTAKE_OLD == INTAKE_NEW and INTAKE_NEW.size() == 600
  }

  run testEquality = {
    ALBUM_OLD == ALBUM_NEW and
    MEDIA_OLD == MEDIA_NEW and
    FILE_OLD == FILE_NEW and
    ITEMSIZE_VALUES_OLD == ITEMSIZE_VALUES_NEW
  }
  run testSizes = {
    ALBUM_NEW.size() == 3780 and
    MEDIA_NEW.size() == 54 and
    FILE_NEW.size() == 55 and
    ITEMSIZE_VALUES_NEW.size() == 7
  }
}
