# utils/quint

Checkable models of subsystem protocols and the tooling that keeps them
honest. Models live in `pipeline/` and `inductive/`; `scripts/` holds the
checker-rung lane; `coverage/` is the TypeScript checker behind
`just quint check`. The modeling flow is described in
`docs/quint-modeling.md`.

## Layout

- `pipeline/` — the canonical index-pipeline model (`merged.qnt`), its entry
  points, the JSON premise catalogs, and the operations/annotation registry.
  See `pipeline/README.md`.
- `inductive/` — the inductive convergence proof: core model, PATHS=3 and
  PATHS=4 entries, the runbook, the findings record, and the small-model
  argument. See `inductive/README.md` and `inductive/RUNBOOK.md`.
- `scripts/` — the verification lane: `run-rung.sh` and the partitioned
  driver, the counterexample decoder, the transition map, the standing audit
  and forward-simulation differential, the ledger, and witnesses.
- `coverage/` — the TypeScript validators (`bin/check.ts`): closed-world tag
  audit, step branch coverage, catalog/schema validation, operations
  annotation checks, generated traceability and the generated review doc.
- `quint-annotate/` — the validating proc-macro crate for backend
  operation/event markers (package name stays `quint`).
- `tests/` — checker self-tests.

## Running

- `just quint lint` — prettier/typecheck gates over the layer.
- `just quint check` — tag audit, catalog/schema validation, operations
  checks, step branch coverage, generated-doc drift.
- `just quint test` — `quint test` on the canonical pipeline entry.
- `just quint b5-equality` — B5 fold-vs-map regression on the core.
- `just quint selftest` — negative fixtures for the checker gates.
- `just quint inductive-partitioned Round4` — advisory partitioned inductive
  check; each rung appends a verdict row to `scripts/runs.tsv`. Not a merge
  gate.
- `python3 scripts/audit.py` — standing audit of the redesigned core.
- `python3 scripts/differential.py` — paired forward-simulation differential
  between `pipeline/merged.qnt` and the inductive core.

Exploratory simulation is `quint run` and never gates.

## Assumption rules

Assumptions record what a model takes as given: operating conditions it relies
on, non-goals it excludes, and properties met by components out of scope.

- Assumptions are expensive and require human review.
- If the assumption can be reasonably expressed as a requirement onto the
  implementation, it is a requirement, not an assumption.
- If the assumption has no formal representation in the model, it is likely
  vacuous or redundant. Consider consolidating.

Conventions for new subsystems: keep bounds tiny (2–3 of each entity), state
enabling conditions explicitly, and record every derived contract where its
enforcement lives. Simulator counterexamples become regression tests or
documented transients — never silent.
