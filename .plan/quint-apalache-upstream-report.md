---
status: open
type: meta
priority: medium
area: testing
---

# Quint / Apalache toolchain findings (2026-11-27 inductive campaign)

Five toolchain issues observed while verifying an inductive invariant with
`quint verify --backend apalache --inductive-invariant` against an Apalache
0.62.4 checker server (utils/quint/inductive/tools/apalache-server.sh, quint
0.33.1). Severities reflect the risk to verification correctness or campaign
operations. Every claim is backed by a quoted log line or file/commit reference;
unbacked claims are listed under "Unverified" instead of asserted. Evidence:
`/home/codesam/.cache/apalache-lane/logs/`, `/home/codesam/.cache/apalache-lane/probe/`,
campaign notes `.plan/quint-inductive-proof.md` (2026-11-27 entries).

## 1. `quint verify --verbosity=3` crashes with `TypeError: Do not know how to serialize a BigInt`

**Severity:** medium — deterministic client crash (exit 1) inside the apalache
backend while building the CHECK request; it removes the documented remedy for
sparse output ("Use --verbosity to produce more (or less) output.",
logs/real-vc3-step0-t20.log:6).

**Evidence** (`/home/codesam/.cache/apalache-lane/logs/20261127-vacuous-v3.log`,
mtime 2026-11-27 14:51; campaign note `.plan/quint-inductive-proof.md:596-599`
records "`quint verify --verbosity=3` crashes with a BigInt serialization error
(upstream-report candidate)" — the command line itself is not stored in the log):

```
TypeError: Do not know how to serialize a BigInt
    at JSON.stringify (<anonymous>)
    at Object.check (…/@informalsystems/quint/dist/src/apalache.js:185:61)
    at (…)/@informalsystems/quint/dist/src/verify.js:88:53
    at verifyWithApalache (…/@informalsystems/quint/dist/src/verify.js:88:29)
Node.js v24.17.0
exit:1
```

apalache.js:185 is `cmdExecutor.run({ cmd: 'CHECK', config: JSON.stringify(c) })`,
verify.js:88 is `conn.check(config)` — the config itself holds the BigInt.

**Suggested upstream action:** serialize the CHECK/TLA config with a BigInt-safe
encoder (quint already vendors json-bigint, dist/src/jsonHelper.js), report the
offending field path in the error, and add a regression test that stringifies
the config on both verify paths (plain and `--inductive-invariant`).

## 2. Verdict masking: `ExecutionsTooShort` reaches the client as `[ok] No violation found`

**Severity:** high — an empty search (no transition prepared at a step) is
indistinguishable from a real pass at default verbosity: a run whose
preservation check ended in `ExecutionsTooShort` printed `[ok] No violation
found` with exit 0. The campaign recorded it as the same defect class as round
4, "third instance" (plan 709-711; t20 entry plan 608-620).

**Evidence:**

- Client, logs/real-vc3-step0-t20.log (409 bytes): `[ok] No violation found
(1172064ms).` … `exit:0`. The t20 config used `search.transitionFilter:
"0->(0|[1-9]|1[0-9])"` — a step-0-only word, so executions could not extend
  past the initial state (plan 608-620).
- Monitor, logs/mem-real-vc3-step0-t20.log: `15:09:57 … MARKER: The outcome is:
NoError` (check 1), `15:18:14 … MARKER: Step 0: picking a transition out of 1`
  and `15:18:19 … MARKER: The outcome is: ExecutionsTooShort` (check 2),
  `15:26:31 … MARKER: The outcome is: NoError` (check 3). The outcome appears
  only in server-side monitor markers; the client log carries no outcome string.
- Meaning is source-pinned: `ExecutionsTooShort` fires exactly when no
  transition is prepared at a step (Apalache 0.62.4 SeqModelChecker /
  FilteredTransitionExecutor, sources fetched to /tmp/opencode/; plan 664-698),
  i.e. "empty search", not "checked and safe".

**Suggested upstream action:** surface Apalache's outcome string in the client
result at default verbosity, and report `ExecutionsTooShort` distinctly from
`NoError` (non-zero exit or a warning naming the check), so an empty search
cannot read as a pass.

## 3. Client-disconnect does not cancel the server request; server later dies mid-request

**Severity:** high — a killed client leaks in-progress solver work in the shared
server JVM, a subsequent request runs alongside it, and the observed run ended
with the JVM dying mid-request.

**Timeline** (`/home/codesam/.cache/apalache-lane/logs/server-31149.log`,
Apalache 0.62.4, `Starting checker server on port 31149... I@16:14:06.748`):

- Probe M1's client (probe/out-M1.log, last write 16:44) printed `[1/3]` and
  `[2/3]`, then nothing — no verdict, no error, no exit line.
- Its preservation request entered the server at `PASS #0: SanyParser
I@16:44:44.107`, `Set the initialization predicate to q::inductiveInv
I@16:47:35.788`, `VCGen produced 15 verification condition(s) I@16:47:37.340`,
  `PASS #13: BoundedChecker I@16:47:44.577`, `Step 0: picking a transition out of
1 transition(s) I@16:53:02.132` — and never a `The outcome is:` line for that
  request, ever (the next outcome in the log is `The outcome is: NoError
I@17:01:05.719`).
- A later client request is accepted while that request is unresolved: `PASS #0:
SanyParser I@16:57:45.905` (probe M2, probe/out-M2.log, mtime 17:06) — i.e. the
  earlier request was not observed to be cancelled when its client disappeared.
- M2's run then hit its second check: `Set the initialization predicate to
q::inductiveInv I@17:04:17.126`, `PASS #13: BoundedChecker I@17:04:26.574` —
  the last line of the log; no outcome, no shutdown sequence. out-M2.log records
  `error: Connection dropped`.
- Campaign note (plan 660-662): "a client-killed request keeps solving
  server-side (zombie) — M1's capped request was still holding the solver when
  M2's request arrived and the JVM died at check 2 (port 31149 dead, 17:04)."

**Suggested upstream action:** tie the in-flight check to the RPC stream so
client cancellation aborts the solver (gRPC cancellation), expose a cancel
operation, and document that killing `quint verify` does not stop the
server-side request.

## 4. `--inductive-invariant` + `search.transitionFilter`: semantics not documented

**Severity:** medium — documentation gap; wrong-but-plausible filter words
silently empty the search (feeding issue 2), and two behaviors remain
under-specified.

**Pinned semantics** (fixture probes; plan 2026-11-27 "the inductive-check
semantics are pinned by fixture probes" entry; fixture
`utils/quint/inductive/tools/filtertest2.qnt`, committed at `4bddfed0`):

- `search.transitionFilter` words are `step->transition`; the step-0 (Init) word
  must be admitted or no execution starts: "every `1->…`-only filter yields
  ExecutionsTooShort; only `(0->.*|1->…)` detects" (plan 563-568, control table).
- For the preservation (consecution) check the `1->(i)` word "governs WHICH
  transitions are consecuted (violation found with `1->(0)`, none with
  `1->(1)`=Skip)" (plan 631-633).
- Check 2 is a depth-2 search: "step 0 = the invariant as the abstract init
  ("picking a transition out of 1"), step 1 = the step action filtered by the
  `1->` word; a passing fixture consecution ends NoError at depth 2" (plan 633-637).
- Observed failure shape: the step-0-only t20 filter gave check-2
  `ExecutionsTooShort` at 15:18:19 while the client printed `[ok]` (issue 2).

**Worth documenting upstream:**

- What the filter does at steps >= 2 of the consecution search when only `1->`
  words exist — no documented behavior was found. Apalache's internal
  FilteredTransitionExecutor doc comment states step 0 = Init/CONSTANTS and
  steps >= 1 = Next (plan 668-670), but user-facing docs do not say how that
  maps onto the three `--inductive-invariant` checks.
- Whether `ExecutionsTooShort` on the preservation check is a defined outcome
  there, and how it is reported: the campaign's check-2 TooShort classification
  was still open at writing (plan 642-659; plan 723-724 "M3/M4b … verdicts
  pending").
- The word-matching rule: whole-word `matcher.matches()`, so alternatives joined
  by spaces instead of `|` silently match nothing — the same defect class three
  times (plan 700-717).

**Suggested upstream action:** document the transitionFilter word grammar and
step/transition indexing used by each `--inductive-invariant` check, the search
depth of the preservation check, and the meaning and client visibility of
`ExecutionsTooShort`.

## 5. Invariants that do not assign every variable fail translation with a generic assignment error

**Severity:** medium — the consecution pre-state is constrained by the invariant
alone, so a partial predicate fails at check 2 with a message that does not say
this; contained in practice (plan 637-640: "the model's TypeOK assigns
everything, so this is fixture-only").

**Repro/evidence:** probe A (`cfg-A.json` sets only `checker.no-deadlock`, no
filter) runs `utils/quint/inductive/tools/filtertest.qnt` with `inv_lt2` (line
17: `val inv_lt2 = x < 2`, assigns nothing) as `--inductive-invariant`;
`/home/codesam/.cache/apalache-lane/probe/out-A.log` (mtime 16:35):

```
> [1/3] Checking whether the inductive invariant 'inv_lt2' holds in the initial state(s) defined by 'init'...
> [2/3] Checking whether 'step' preserves the inductive invariant 'inv_lt2'...
error: x is used before it is assigned. You need to have either `x == <expr>` or `x.in(<set>)` before doing anything else with `x` in your predicate.
```

The run reached check 2 (so check 1 returned success) and failed in translation,
because the invariant alone defines the consecution pre-state (plan 637-640;
fixture comment, filtertest.qnt:19-22). The message is quint's reformat of
Apalache's `Assignment error: … 'x' is used before it is assigned`
(dist/src/apalache.js, quint 0.33.1) and does not mention the inductive context.

**Suggested upstream action:** when `--inductive-invariant` is active, extend
the error to name the failing check and the cause — e.g. "the inductive
invariant does not constrain x; the preservation check uses the invariant as
the sole pre-state constraint — conjoin a TypeOK-style predicate".

## Unverified

- Issue 1: the exact command line (the log has no command line; only the
  campaign note attributes it to `--verbosity=3`), whether verbosity is the
  actual trigger (no `[1/3]` line appears, so the flag set cannot be
  reconstructed), and which config field carries the BigInt: static reading of
  quint 0.33.1's `createConfig` inputs (dist/src/apalache.js:98-120: a
  JSON-loaded config, the spec string, scalar args) shows no BigInt source.
- Issue 3: the death cause of the 17:04 JVM — `server-31149.log` has no
  OutOfMemoryError/heap line and no RSS monitor covers 17:01-17:06. Heap
  exhaustion is plausible (two overlapping 15-VC checks in a JVM started with
  the runner's 12g heap default, apalache-server.sh) but not recorded; for
  contrast Apalache reported heap exhaustion to a client elsewhere: `error: Ran
out of heap memory: Java heap space` (logs/probe2-step.log:2, 11:42). M1's
  client kill time is unrecorded (its log's last write is the 16:44 `[2/3]` line).
- Issue 4: the steps >= 2 filter behavior and whether check-2
  `ExecutionsTooShort` is a defined outcome are open questions, not findings;
  fixture E4's client log (probe/out-E4.log) shows only `[ok] No violation found
(206ms)`, and the campaign's M3/M4b consecution rungs were pending at writing.
