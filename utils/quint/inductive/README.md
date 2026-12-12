# Inductive proof artifacts

Machine-checked inductive invariant implying `CompletionInvariant`. Entries at
PATHS=3 and PATHS=4, conditional on ASS-3/6/7 and SCOPE-2/6/13/17/18. The
claim is instance-bounded, quiescent safety, model-not-backend.

See [RUNBOOK.md](RUNBOOK.md) and [FINDINGS.md](FINDINGS.md).

Re-verification: `just quint verify-inductive` (partitioned Apalache run) plus
the runner (`utils/quint/scripts/run-rung.sh`).
