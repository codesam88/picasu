# Checker-rung pipeline

One rung is one Apalache check of one invariant VC (`invariantFilter
1->state(VC)`) over one transition batch (`transitionFilter`). `run-rung.sh`
owns the whole lifecycle: single-solver preflight, deterministic config
generation and validation, a fresh stock server, one `quint verify`, ITF
preservation, strict verdict classification, and one ledger row. No
per-conjunct campaign verdict is recorded except through this runner or an
explicitly logged equivalent (a full command line plus the same verdict
strings in the same ledger format). Lane is pinned: the runner refuses
to start unless `probe/cfg-server.json` declares `oopsla19`, passes
that file as the server config, and records `smt=oopsla19` in the
ledger server field. `arrays` evidence stays provisional — twinned
rungs go through the same runner and the ledger distinguishes them.

## Running a rung

```sh
scripts/run-rung.sh <VC> <BATCH start:end> [extra quint verify args...]
```

Defaults select the Round-2 campaign model:

```sh
utils/quint/scripts/run-rung.sh 20 100:199
```

For another module (fixtures, probes) set the model selection in the
environment; the inductive-invariant defaults to the invariant:

```sh
RUNG_SPEC=$PWD/utils/quint/scripts/filtertest-mapab.qnt \
RUNG_MAIN=filtermap_ab RUNG_INIT=init RUNG_STEP=step \
RUNG_INVARIANT=invAB \
  utils/quint/scripts/run-rung.sh 1 0:0
```

Runtime knobs: `RUNG_HEAP` (default `8g`), `RUNG_TIMEOUT` (seconds, default
`3600`), `RUNG_PORT` (default: a free port), `RUNG_ID` (default
`<spec>-vc<VC>-t<start>-<end>`), `RUNG_LEDGER` (default `scripts/runs.tsv`).
`RUN_RUNG_FORCE=1` bypasses only the single-solver preflight; use it only for
an explicitly logged isolated test, never alongside a campaign run.

The runner refuses to start when any `apalache.jar` process or `quint
verify` client is already running. It starts the stock 0.62.4 server at
`$HOME/.quint/apalache-dist-0.62.4/apalache/bin/apalache-mc`, waits for
readiness, runs exactly one client invocation, then stops the server it
started (the existing servers are never touched).

### Drivers

`scripts/partitioned-typeok.sh [invariant]` is the campaign driver (the
`just quint verify-inductive` recipe). It loops over the runner: one rung per
VC in the invariant's batch table and each of the two transition partitions
(`0:185`, `186:371`). The runner generates and validates each filter,
classifies the verdict and appends the ledger row; the driver adds no verdict
record of its own. It runs sequentially because the runner enforces one solver
at a time. The runner owns server start/stop; no separate server lifecycle
tool is part of the lane.

`census-typeok.sh`, `series-typeok.sh`, `series-report.sh`,
`proof-dashboard.py` and `protocol-selftest.sh` are superseded and removed.
Their VC/batch grids are expressible as runner invocations, filter coverage is
checked by `check-filter.sh` on every rung, and vacuous greens are rejected by
the verdict taxonomy. The fixture rungs below remain the dynamic control: run
them through the runner and read their verdicts from `runs.tsv`.

### Transition-batch coverage

The `transitionFilter` matches `${stepNo}->${transitionNo}` (Apalache
`FilteredTransitionExecutor`). The reduced model's `stepCompletion` has
**366 transitions** (every rung server log carries `> Found 366
transitions`); a batch `a:b` selects `1->a .. 1->b` and `0->.*` covers the
initializing transition. The four batches `0:99`, `100:199`, `200:299`,
`300:365` partition the index space `0..365`, so the union covers every
transition regardless of what each index denotes.

The index -> branch map is `scripts/transition-map.tsv` (regenerate with
`scripts/transition-map.py`; see the docstring for the patched-jar step). The
index is the position of a `Next$` declaration in Apalache's
`TransitionFinderPass` output, sorted by internal expression id. **It is not
the source order of the `any { ... }` branches** — e.g. source branch 0
(`ExternalModify("p1")`) is transition 67, and source branch 5
(`ExternalDelete("p1")`) is transition 0. Do not describe a batch as a
source-order group.

The executor only _picks_ the enabled transitions: the four batches picked
58/48/52/40 = 198. The remaining 168 are exactly the branches whose guard is
constant-false at `PATHS = {p1,p2,p3}` — every branch carrying a literal
`"p4"`/`"p5"` path argument (42/52/48/26 per batch). This was checked against
the rung server logs: for each batch, the set of `Transition #N is disabled`
lines equals the map's constant-false set exactly (zero missing, zero extra).
A batch that selects only disabled transitions reports a vacuous HOLD — check
the server log's `picking a transition out of N transition(s)` line (N=0/N=1
means nothing was exercised) before banking a batch.

The allocator action `WorkerApplySuccess` (the SCOPE-17' guard site,
`inductive-core.qnt`) is transitions **144** (phase 0, batch `100:199`),
**253** (phase 1, batch `200:299`) and **316** (phase 2, batch `300:365`) —
one per phase, each in a verified batch.

## Verdict taxonomy (binding; first match wins)

Every class is defined by an exact string in the client or server log. Nothing
is inferred from a client success message alone.

| class             | defining evidence (first match wins)                                                                                                                                                                       |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `TIMEOUT-ASSUMED` | server log contains exactly `=> TIMEOUT. Assuming it holds true`                                                                                                                                           |
| `OOM`             | server or client log contains `Ran out of heap memory`, `OutOfMemoryError`, or `out of heap`                                                                                                               |
| `VIOLATION`       | client log starts a line with `[violation]` or contains `Found an issue`, or the server log contains `State <n>: state invariant <VC> violated.`; the `violation1.itf.json` is copied to a rung-named file |
| `EXEC-TOO-SHORT`  | client log contains `[ok] No violation found` AND (server log contains `The outcome is: ExecutionsTooShort` OR has no `Step 1: picking a transition out of <n>`, n > 0)                                    |
| `HOLD`            | client log contains `[ok] No violation found` AND server log contains `State <n>: state invariant <VC> holds.` (the genuine string; the timeout string is a different class)                               |
| `CONN-DROPPED`    | client or server log contains `Connection dropped`, `Connection lost`, or `UNAVAILABLE`                                                                                                                    |
| `ERROR`           | anything else                                                                                                                                                                                              |

A connection drop, a timeout (real or SMT-timeout-assumed), an OOM, or a
missing genuine-holds line is never a hold. A timeout-assumed is never a hold
even when the client prints `[ok]`. Exit status is 0 only for `HOLD`, 1 for
every other verdict (including inconclusive ones — check the ledger row, not
the exit code, to distinguish failure from inconclusive). Known limitation: a
bare `The outcome is: SmtTimeout` without the
`=> TIMEOUT. Assuming it holds true` string classifies as `ERROR`; treat it as
inconclusive on review.

## Ledger

`scripts/runs.tsv`, one row per executed rung, columns:

```
timestamp  rung_id  model  config_sha  server  client_cmd  verdict
client_log  server_log_match  itf_path  notes
```

`model` is `<path>@blob:<git-hash>@head:<sha>@tracked|untracked`; `server`
is `quint=<ver>;stock=<dist>;build=<hash>;heap=<heap>;port=<port>`;
`server_log_match` is `<server log path> :: <the line that decided the
verdict>`; `notes` carries `rc=…;outcome=…;step1=…;client_ok=…;mem=<file>`.

The committed rows come from this lane machine (8-core Intel NUC i9, 64 GB
RAM). `model`, `client_cmd` and the log paths are absolute and
machine-specific; rerun the runner on the machine you are checking rather than
comparing paths.

The runner starts `monitor-loop.sh <server_pid> <port> <run_log> <out_file>
<server_log>`, which samples the server's RSS every 5 s into
`$LANE/logs/mem-<rung>.log` (path recorded in the ledger's `mem=` note) and
emits a `MARKER:` line whenever the server log's execution phase changes
(VCGen, per-invariant holds/violated, outcome). The server log is passed
explicitly: the client log lives in `probe/` and the server log in `logs/`, so
it cannot be inferred from the run log's directory.

## VC -> conjunct mapping (VERIFIED 2026-12-01)

The mapping below is source order, verified twice independently: (1) the stock
CLI's `04_OutInlinePass.tla` (`--write-intermediate=true`) shows the inlined
`q_inv` body in exact source order (VCGen `splitInv` preserves it); (2) eight
live fixture rungs on stock 0.62.4 (both `filtertest-mapab` and reversed
`filtertest-mapba`, VC 1 and 2 each) follow declaration order. `state(k)`
selects the k-th VCGen fragment.

The kind-split landed after that verification: the metadata Domains conjunct
is now two per-slot conjuncts (`albumPayload`, `mediaPayload`), so the index
column below re-derives from the same source-order premise. It has not been
re-run against a live fixture since the split.

| VC  | conjunct                            | group        |
| --- | ----------------------------------- | ------------ |
| 0   | `Domains.albumPayload`              | Domains      |
| 1   | `Domains.mediaPayload`              | Domains      |
| 2   | `Domains.files`                     | Domains      |
| 3   | `Domains.generations`               | Domains      |
| 4   | `Domains.assetByPath`               | Domains      |
| 5   | `Domains.assetById`                 | Domains      |
| 6   | `Domains.dupeIndex`                 | Domains      |
| 7   | `Domains.thumbPresent`              | Domains      |
| 8   | `Domains.sweepPending`              | Domains      |
| 9   | `Domains.sweepBatch`                | Domains      |
| 10  | `Domains.leasedPaths`               | Domains      |
| 11  | `Domains.unprocessable`             | Domains      |
| 12  | `Domains.intake`                    | Domains      |
| 13  | `Domains.phase`                     | Domains      |
| 14  | `Domains.scannedRoots`              | Domains      |
| 15  | `Domains.faults`                    | Domains      |
| 16  | `WithinBoundsCore`                  | KeyCoherent  |
| 17  | `AssetIdKeyCoherentCore`            | KeyCoherent  |
| 18  | `MetadataKeyCoherent.album_key`     | KeyCoherent  |
| 19  | `MetadataKeyCoherent.id0_not_media` | KeyCoherent  |
| 20  | `IdBudget`                          | KeyCoherent  |
| 21  | `DupeCompleteRowAll`                | Reachability |
| 22  | `MetadataCompleteRowAll`            | Reachability |
| 23  | `PathConsistentRowAll`              | Reachability |
| 24  | `ConvergedFlagSetRowAll`            | Reachability |
| 25  | `AlbumRowCoherent`                  | Reachability |

## Decoding a counterexample

```sh
python3 scripts/decode-itf.py <trace.itf.json> <CONJUNCT-NAME> [--itemsize=LO..HI]
```

Evaluates every Round-2 conjunct for states 0 and 1, prints a HOLDS / VIOLATED
table with the expected VC index, and marks the named target.
`<CONJUNCT-NAME>` accepts a table name or a group (`Domains`, `KeyCoherent`,
`Reachability`, `Round2`). Variable keys are matched in both ITF spellings:
`mod::sub::name` (traces produced by `quint verify`) and `mod_sub_name`
(traces from a direct `apalache check` on the compiled TLA+). A row reads
`ERROR` when a variable is missing or a check raises — treat ERROR as "not
decoded", never as a hold.

The album `itemSize` domain cannot be recovered from a trace. The decoder
defaults to the current model's closure `0..(PATHS+1)*max(SMALL)` and prints
the domain in force above the table; pass `--itemsize=LO..HI` for a trace
produced by any other spec (pre-widening, fold-built, narrow-universe). A
silent default is what produced the retracted "spurious violation" readings
(2026-12-09): a trace from a spec whose album fold dropped its accumulator was
decoded against the corrected range and read as satisfied.

## Self-test

`filtertest-mapab.qnt` and `filtertest-mapba.qnt` are the runner's mapping
probes. The assignment analysis requires the binding conjunct `x.in(0.to(10))`
to come first, so it occupies VC 0; the two probe conjuncts are VC 1 and VC 2.
Expected ledger verdicts:

| fixture            | VC  | conjunct           | expected    |
| ------------------ | --- | ------------------ | ----------- |
| `filtertest-mapab` | 1   | `cVio` (`x < 5`)   | `VIOLATION` |
| `filtertest-mapab` | 2   | `cHold` (`x >= 0`) | `HOLD`      |
| `filtertest-mapba` | 1   | `cHold` (`x >= 0`) | `HOLD`      |
| `filtertest-mapba` | 2   | `cVio` (`x < 5`)   | `VIOLATION` |

The mirror is the point: the same conjuncts in reversed declaration order
produce reversed verdicts at the same indices, so `state(k)` follows source
order rather than sorting.
