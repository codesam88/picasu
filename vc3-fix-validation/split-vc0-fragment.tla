// ============================================================
// The compiled q_inv, VC-0 (album slot domain), extracted verbatim
// from 04_OutInlinePass.tla -- the exact module text Apalache feeds
// to VCGen. Split (B4) encoding, stock 0.62.4, --write-intermediate,
// 3-path narrow instance (PATHS={p1,p2,p3}, HASHES=0..1, SMALL=0..2).
//
// Read: albumPayload \\in [{0} -> (absent \\union ALBUM_METARECORDS)]
//   ic range: ApaFoldSet(L20, {}, (0 .. Cardinality({p1,p2,p3}) + 1)) = 0..4
//   isz range: ApaFoldSet(L16, {0}, (1 .. Cardinality({p1,p2,p3}))),
//              inner adds (s+x) for x in 0..2 -> closure {0..6}
//   identity fields 0, converged TRUE, hasShareList in {TRUE,FALSE}.
// The formula is a faithful translation of the Quint source.
//
// The 2026-12-06 counterexample state (album row ic=4, isz=6,
// identity 0s, conv=TRUE, hsl=TRUE; media rows within HASHES/SMALL)
// SATISFIES this conjunct. Apalache asserted the negation holds.
// The InlinePass JSON write OOMs (ujson array-length overflow) after
// this .tla lands -- a separate writer scalability defect.
// ============================================================
q_inv ==
  (((((((((((((((((((((inductive_proof_pipeline_merged_albumPayload
                                                \in [{0}
                                                  -> ({[kind |-> "absent",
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
                                                    __QUINT_LAMBDA20_si_11(accC_222_si_11,
                                                    ic_222_si_11) ==
                                                      accC_222_11
                                                        \union (LET (*
                                                          @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Int) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                        *)
                                                        __QUINT_LAMBDA19_si_12(accS_219_si_12,
                                                        isz_219_si_12) ==
                                                          (LET (*
                                                            @type: ((Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }), Bool) => Set({ assetHash: Int, converged: Bool, fileSize: Int, hasShareList: Bool, itemCount: Int, itemSize: Int, kind: Str, modified: Int, sidecar: Int }));
                                                          *)
                                                          __QUINT_LAMBDA18_si_13(accB_217_si_13,
                                                          hs_217_si_13) ==
                                                            {
                                                              ([kind |-> "album",
                                                                assetHash |-> 0,
                                                                modified |-> 0,
                                                                fileSize |-> 0,
                                                                sidecar |-> 0,
                                                                converged |->
                                                                  TRUE,
                                                                itemCount |->
                                                                  ic_222_11,
                                                                itemSize |->
                                                                  isz_219_12,
                                                                hasShareList |->
                                                                  hs_215_14]):
                                                                hs_215_14 \in
                                                                  { TRUE, FALSE }
                                                            }
                                                          IN
                                                          ApaFoldSet(__QUINT_LAMBDA18_13,
                                                          accS_219_12, { TRUE,
                                                            FALSE }))
                                                        IN
                                                        ApaFoldSet(__QUINT_LAMBDA19_12,
                                                        {}, ((LET (*
                                                          @type: ((Set(Int), Int) => Set(Int));
                                                        *)
                                                        __QUINT_LAMBDA16_si_13(acc_61_si_13,
                                                        id__61_si_13) ==
                                                          acc_61_13
                                                            \union (LET (*
                                                              @type: ((Set(Int), Int) => Set(Int));
                                                            *)
                                                            __QUINT_LAMBDA15_si_14(acc2_58_si_14,
                                                            s_58_si_14) ==
                                                              {
                                                                (s_58_14
                                                                  + x_54_15):
                                                                  x_54_15 \in
                                                                    0 .. 2
                                                              }
                                                                \union acc2_58_14
                                                            IN
                                                            ApaFoldSet(__QUINT_LAMBDA15_14,
                                                            {}, acc_61_13))
                                                        IN
                                                        ApaFoldSet(__QUINT_LAMBDA16_13,
                                                        {0}, (1
                                                          .. Cardinality({ "p1",
                                                            "p2",
                                                            "p3" })))))))
                                                    IN
                                                    ApaFoldSet(__QUINT_LAMBDA20_11,
                                                    {}, (0
                                                      .. Cardinality({ "p1",
                                                        "p2",
                                                        "p3" })
                                                        + 1))))]
                                              /\ inductive_proof_pipeline_merged_mediaPayload