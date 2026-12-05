---------------------------- MODULE counterexample ----------------------------

EXTENDS inductive_proof

(* Constant initialization state *)
ConstInit == TRUE

(* Initial state [_transition(0)] *)
State0 ==
  inductive_proof_pipeline_merged_assetById
      = SetAsFun({ <<
          0, [albumId |-> -1,
            assetId |-> 0,
            contentHash |-> -1,
            isTrashed |-> FALSE,
            kind |-> "album",
            path |-> ""]
        >>,
        <<
          1, [albumId |-> 0,
            assetId |-> 1,
            contentHash |-> 1,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p1"]
        >>,
        <<
          2, [albumId |-> 0,
            assetId |-> 2,
            contentHash |-> 1,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p2"]
        >>,
        <<
          3, [albumId |-> 0,
            assetId |-> 3,
            contentHash |-> 0,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p1"]
        >>,
        <<
          4, [albumId |-> 0,
            assetId |-> 4,
            contentHash |-> 0,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p1"]
        >> })
    /\ inductive_proof_pipeline_merged_assetByPath
      = SetAsFun({ <<"p1", 4>>, <<"p2", 2>>, <<"p3", 0>> })
    /\ inductive_proof_pipeline_merged_dupeIndex
      = SetAsFun({ <<0, { 0, 4 }>>, <<1, { 0, 1, 2, 3 }>> })
    /\ inductive_proof_pipeline_merged_faults = 0
    /\ inductive_proof_pipeline_merged_files
      = SetAsFun({ <<
          "p1", [assetHash |-> 0,
            len |-> 0,
            mtime |-> 0,
            present |-> FALSE,
            sidecar |-> 0]
        >>,
        <<
          "p2", [assetHash |-> 1,
            len |-> 0,
            mtime |-> 2,
            present |-> TRUE,
            sidecar |-> 2]
        >>,
        <<
          "p3", [assetHash |-> 0,
            len |-> 0,
            mtime |-> 0,
            present |-> FALSE,
            sidecar |-> 0]
        >> })
    /\ inductive_proof_pipeline_merged_generations
      = SetAsFun({ <<"p1", 4>>, <<"p2", 7>>, <<"p3", 7>> })
    /\ inductive_proof_pipeline_merged_intake = {}
    /\ inductive_proof_pipeline_merged_leasedPaths = { "p1", "p2" }
    /\ inductive_proof_pipeline_merged_metadataPayload
      = SetAsFun({ <<
          0, [assetHash |-> 0,
            converged |-> TRUE,
            fileSize |-> 0,
            hasShareList |-> TRUE,
            itemCount |-> 0,
            itemSize |-> 5,
            kind |-> "album",
            modified |-> 0,
            sidecar |-> 0]
        >>,
        <<
          1, [assetHash |-> 0,
            converged |-> TRUE,
            fileSize |-> 1,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 0,
            sidecar |-> 1]
        >>,
        <<
          2, [assetHash |-> 0,
            converged |-> TRUE,
            fileSize |-> 2,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 0,
            sidecar |-> 1]
        >>,
        <<
          3, [assetHash |-> 1,
            converged |-> TRUE,
            fileSize |-> 1,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 2,
            sidecar |-> 1]
        >>,
        <<
          4, [assetHash |-> 1,
            converged |-> TRUE,
            fileSize |-> 1,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 2,
            sidecar |-> 0]
        >> })
    /\ inductive_proof_pipeline_merged_phase = 0
    /\ inductive_proof_pipeline_merged_scannedRoots = {}
    /\ inductive_proof_pipeline_merged_sweepBatch
      = SetAsFun({ <<"p1", 2>>, <<"p2", 7>>, <<"p3", 0>> })
    /\ inductive_proof_pipeline_merged_sweepPending
      = SetAsFun({ <<"r1", FALSE>>, <<"r2", FALSE>> })
    /\ inductive_proof_pipeline_merged_thumbPresent
      = SetAsFun({ <<0, FALSE>>, <<1, TRUE>> })
    /\ inductive_proof_pipeline_merged_unprocessable = {}

(* State1 [_transition(202)] *)
State1 ==
  inductive_proof_pipeline_merged_assetById
      = SetAsFun({ <<
          0, [albumId |-> -1,
            assetId |-> 0,
            contentHash |-> -1,
            isTrashed |-> FALSE,
            kind |-> "album",
            path |-> ""]
        >>,
        <<
          1, [albumId |-> 0,
            assetId |-> 1,
            contentHash |-> 1,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p1"]
        >>,
        <<
          2, [albumId |-> -1,
            assetId |-> 0,
            contentHash |-> -1,
            isTrashed |-> FALSE,
            kind |-> "absent",
            path |-> ""]
        >>,
        <<
          3, [albumId |-> 0,
            assetId |-> 3,
            contentHash |-> 0,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p1"]
        >>,
        <<
          4, [albumId |-> 0,
            assetId |-> 4,
            contentHash |-> 0,
            isTrashed |-> FALSE,
            kind |-> "media",
            path |-> "p2"]
        >> })
    /\ inductive_proof_pipeline_merged_assetByPath
      = SetAsFun({ <<"p1", 0>>, <<"p2", 4>>, <<"p3", 0>> })
    /\ inductive_proof_pipeline_merged_dupeIndex
      = SetAsFun({ <<0, { 0, 4 }>>, <<1, { 0, 1, 3 }>> })
    /\ inductive_proof_pipeline_merged_faults = 0
    /\ inductive_proof_pipeline_merged_files
      = SetAsFun({ <<
          "p1", [assetHash |-> 0,
            len |-> 0,
            mtime |-> 0,
            present |-> FALSE,
            sidecar |-> 0]
        >>,
        <<
          "p2", [assetHash |-> 1,
            len |-> 0,
            mtime |-> 2,
            present |-> TRUE,
            sidecar |-> 2]
        >>,
        <<
          "p3", [assetHash |-> 0,
            len |-> 0,
            mtime |-> 0,
            present |-> FALSE,
            sidecar |-> 0]
        >> })
    /\ inductive_proof_pipeline_merged_generations
      = SetAsFun({ <<"p1", 4>>, <<"p2", 7>>, <<"p3", 7>> })
    /\ inductive_proof_pipeline_merged_intake = {}
    /\ inductive_proof_pipeline_merged_leasedPaths = {}
    /\ inductive_proof_pipeline_merged_metadataPayload
      = SetAsFun({ <<
          0, [assetHash |-> 0,
            converged |-> TRUE,
            fileSize |-> 0,
            hasShareList |-> TRUE,
            itemCount |-> 0,
            itemSize |-> 3,
            kind |-> "album",
            modified |-> 0,
            sidecar |-> 0]
        >>,
        <<
          1, [assetHash |-> 0,
            converged |-> TRUE,
            fileSize |-> 1,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 0,
            sidecar |-> 1]
        >>,
        <<
          2, [assetHash |-> 0,
            converged |-> FALSE,
            fileSize |-> 0,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "absent",
            modified |-> 0,
            sidecar |-> 0]
        >>,
        <<
          3, [assetHash |-> 1,
            converged |-> TRUE,
            fileSize |-> 1,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 2,
            sidecar |-> 1]
        >>,
        <<
          4, [assetHash |-> 1,
            converged |-> TRUE,
            fileSize |-> 1,
            hasShareList |-> FALSE,
            itemCount |-> 0,
            itemSize |-> 0,
            kind |-> "media",
            modified |-> 2,
            sidecar |-> 0]
        >> })
    /\ inductive_proof_pipeline_merged_phase = 0
    /\ inductive_proof_pipeline_merged_scannedRoots = {}
    /\ inductive_proof_pipeline_merged_sweepBatch
      = SetAsFun({ <<"p1", 2>>, <<"p2", 7>>, <<"p3", 0>> })
    /\ inductive_proof_pipeline_merged_sweepPending
      = SetAsFun({ <<"r1", FALSE>>, <<"r2", FALSE>> })
    /\ inductive_proof_pipeline_merged_thumbPresent
      = SetAsFun({ <<0, FALSE>>, <<1, TRUE>> })
    /\ inductive_proof_pipeline_merged_unprocessable = {}

(* The following formula holds true in the last state and violates the invariant *)
InvariantViolation ==
  ~(DOMAIN inductive_proof_pipeline_merged_metadataPayload = 0 .. 4
    /\ (\A t_6m_1 \in 0 .. 4:
      inductive_proof_pipeline_merged_metadataPayload[t_6m_1]
        \in ({[kind |-> "absent",
          assetHash |-> 0,
          modified |-> 0,
          fileSize |-> 0,
          sidecar |-> 0,
          converged |-> FALSE,
          itemCount |-> 0,
          itemSize |-> 0,
          hasShareList |-> FALSE]}
          \union (LET __QUINT_LAMBDA20_si_3(accC_222_si_3, ic_222_si_3) ==
            accC_222_3
              \union (LET __QUINT_LAMBDA19_si_3(accS_219_si_3, isz_219_si_3) ==
                (LET __QUINT_LAMBDA18_si_3(accB_217_si_3, hs_217_si_3) ==
                  {
                    ([kind |-> "album",
                      assetHash |-> 0,
                      modified |-> 0,
                      fileSize |-> 0,
                      sidecar |-> 0,
                      converged |-> TRUE,
                      itemCount |-> ic_222_3,
                      itemSize |-> isz_219_3,
                      hasShareList |-> hs_215_3]):
                      hs_215_3 \in { TRUE, FALSE }
                  }
                IN
                ApaFoldSet(__QUINT_LAMBDA18_3, accS_219_3, { TRUE, FALSE }))
              IN
              ApaFoldSet(__QUINT_LAMBDA19_3, {}, ((LET __QUINT_LAMBDA16_si_3(acc_61_si_3,
              id__61_si_3) ==
                acc_61_3
                  \union (LET __QUINT_LAMBDA15_si_3(acc2_58_si_3, s_58_si_3) ==
                    { (s_58_3 + x_54_3): x_54_3 \in 0 .. 2 } \union acc2_58_3
                  IN
                  ApaFoldSet(__QUINT_LAMBDA15_3, {}, acc_61_3))
              IN
              ApaFoldSet(__QUINT_LAMBDA16_3, {0}, (1 .. 3))))))
          IN
          ApaFoldSet(__QUINT_LAMBDA20_3, {}, (0 .. 4))))
          \union (LET __QUINT_LAMBDA10_si_3(accH_268_si_3, ah_268_si_3) ==
            (LET __QUINT_LAMBDA9_si_3(accM_266_si_3, md_266_si_3) ==
              (LET __QUINT_LAMBDA8_si_3(accL_264_si_3, fs_264_si_3) ==
                {
                  ([kind |-> "media",
                    assetHash |-> ah_268_3,
                    modified |-> md_266_3,
                    fileSize |-> fs_264_3,
                    sidecar |-> sc_260_3,
                    converged |-> TRUE,
                    itemCount |-> 0,
                    itemSize |-> 0,
                    hasShareList |-> FALSE]):
                    sc_260_3 \in 0 .. 2
                }
                  \union accL_264_3
              IN
              ApaFoldSet(__QUINT_LAMBDA8_3, accM_266_3, (0 .. 2)))
            IN
            ApaFoldSet(__QUINT_LAMBDA9_3, accH_268_3, (0 .. 2)))
          IN
          ApaFoldSet(__QUINT_LAMBDA10_3, {}, (0 .. 1)))))

================================================================================
(* Created by Apalache on Sat Dec 05 19:54:42 UTC 2026 *)
(* https://github.com/apalache-mc/apalache *)
