// ============================================================"
// The compiled mp-domain fragment, extracted verbatim from
// 04_OutInlinePass.tla (the exact module text Apalache feeds to VCGen).
// Stock 0.62.4 CLI, --write-intermediate=true, PATHS=2 instance was OOM-blocked;
// this is the PATHS=3 instance (the same structure, ranges 0..3).
//
// Read: mp \in [(0..4) -> (ABSENT_RECORD \union ALBUM_SET \union MEDIA_SET)]
// where ALBUM_SET = ApaFoldSet(L18, {}, ApaFoldSet-built ic range 0..3),
// the isz closure = ApaFoldSet(L16/L15, {0}, 1..3) computing {0..6} correctly.
// The formula is a faithful translation of the Quint source (verified).
//
// The 2026-12-05 counterexample state SATISFIES this formula field-wise
// (see state0-round2b.itf.json / UPDATE-fold-skolem-reproducer.md), yet
// Apalache asserted the negation holds in that state. Skolem constants
// ic_222_3 / isz_219_3 appear in Apalache's printed InvariantViolation —
// the fold-built set's membership witness, mismatched with the actual row.
// ============================================================

q_inv ==
  (((((((((((((((((((inductive_proof_pipeline_merged_metadataPayload
                                            \in [(0
                                              .. Cardinality({ "p1", "p2", "p3" })
                                                + 1)
                                              -> (({[kind |-> "absent",
                                                assetHash |-> 0,
                                                modified |-> 0,
                                                fileSize |-> 0,
                                                sidecar |-> 0,
                                                converged |-> FALSE,
                                                itemCount |-> 0,
                                                itemSize |-> 0,
                                                hasShareList |-> FALSE]}
                                                \union (LET (*
                                                  @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                *)
                                                __QUINT_LAMBDA18_si_9(accC_214_si_9,
                                                ic_214_si_9) ==
                                                  accC_214_9
                                                    \union (LET (*
                                                      @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                    *)
                                                    __QUINT_LAMBDA17_si_10(accS_211_si_10,
                                                    isz_211_si_10) ==
                                                      {
                                                        ([kind |-> "album",
                                                          assetHash |-> 0,
                                                          modified |-> 0,
                                                          fileSize |-> 0,
                                                          sidecar |-> 0,
                                                          converged |-> TRUE,
                                                          itemCount |-> ic_214_9,
                                                          itemSize |->
                                                            isz_211_10,
                                                          hasShareList |->
                                                            hs_207_11]):
                                                          hs_207_11 \in
                                                            { TRUE, FALSE }
                                                      }
                                                        \union accS_211_10
                                                    IN
                                                    ApaFoldSet(__QUINT_LAMBDA17_10,
                                                    {}, ((LET (*
                                                      @type: ((Set(Int), Int) => Set(Int));
                                                    *)
                                                    __QUINT_LAMBDA16_si_11(acc_61_si_11,
                                                    id__61_si_11) ==
                                                      acc_61_11
                                                        \union (LET (*
                                                          @type: ((Set(Int), Int) => Set(Int));
                                                        *)
                                                        __QUINT_LAMBDA15_si_12(acc2_58_si_12,
                                                        s_58_si_12) ==
                                                          {
                                                            (s_58_12 + x_54_13):
                                                              x_54_13 \in 0 .. 2
                                                          }
                                                            \union acc2_58_12
                                                        IN
                                                        ApaFoldSet(__QUINT_LAMBDA15_12,
                                                        {}, acc_61_11))
                                                    IN
                                                    ApaFoldSet(__QUINT_LAMBDA16_11,
                                                    {0}, (1
                                                      .. Cardinality({ "p1",
                                                        "p2",
                                                        "p3" })))))))
                                                IN
                                                ApaFoldSet(__QUINT_LAMBDA18_9, {},
                                                (0
                                                  .. Cardinality({ "p1",
                                                    "p2",
                                                    "p3" })))))
                                                \union (LET (*
                                                  @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                *)
                                                __QUINT_LAMBDA10_si_9(accH_260_si_9,
                                                ah_260_si_9) ==
                                                  (LET (*
                                                    @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                  *)
                                                  __QUINT_LAMBDA9_si_10(accM_258_si_10,
                                                  md_258_si_10) ==
                                                    (LET (*
                                                      @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                    *)
                                                    __QUINT_LAMBDA8_si_11(accL_256_si_11,
                                                    fs_256_si_11) ==
                                                      {
                                                        ([kind |-> "media",
                                                          assetHash |-> ah_260_9,
                                                          modified |-> md_258_10,
                                                          fileSize |-> fs_256_11,
                                                          sidecar |-> sc_252_12,
                                                          converged |-> TRUE,
                                                          itemCount |-> 0,
                                                          itemSize |-> 0,
                                                          hasShareList |-> FALSE]):
                                                          sc_252_12 \in 0 .. 2
                                                      }
                                                        \union accL_256_11
                                                    IN
                                                    ApaFoldSet(__QUINT_LAMBDA8_11,
                                                    accM_258_10, (0 .. 2)))
                                                  IN
                                                  ApaFoldSet(__QUINT_LAMBDA9_10,
                                                  accH_260_9, (0 .. 2)))
                                                IN
                                                ApaFoldSet(__QUINT_LAMBDA10_9, {},
                                                (0 .. 1))))]
                                          /\ inductive_proof_pipeline_merged_files
                                            \in [{ "p1", "p2", "p3" }
                                              -> ({[present |-> FALSE,
                                                assetHash |-> 0,
                                                mtime |-> 0,
                                                len |-> 0,
                                                sidecar |-> 0]}
                                                \union (LET (*
                                                  @type: ((Set({ assetHash: Int, len: Int, mtime: Int, present: Bool, sidecar: Int }), Int) => Set({ assetHash: Int, len: Int, mtime: Int, present: Bool, sidecar: Int }));