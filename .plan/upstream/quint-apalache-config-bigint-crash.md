# quint verify crashes with `TypeError: Do not know how to serialize a BigInt` when `--apalache-config` points at a missing file

**Filed as: https://github.com/quint-co/quint/issues/2100**

## Summary

`quint verify --backend apalache` with a non-existent `--apalache-config` path
does not report a file-not-found error. The config-loading helper returns an
error value where the verifier expects a config object; the verifier spreads
that value into the RPC command; `JSON.stringify` then hits a BigInt
(parser ids carried in the error payload) and Node aborts with a raw stack
trace. The user sees a crash after the first progress line, not an error
message. The same `TypeError` was reported for a `--verbosity=3` invocation
(campaign record; not reproduced here, see "Unverified").

## Repro 1 — missing config file (reproducible)

```sh
quint verify mask.qnt --main mask --init init --step step \
  --invariant inv --inductive-invariant inv --max-steps 2 \
  --backend apalache --server-endpoint localhost:PORT \
  --apalache-config /nonexistent/cfg.json
```

where `mask.qnt` is any type-correct spec, e.g.

```quint
module mask {
  var x: int
  val inv = x.in(0.to(1))
  action init: bool = x' = 0
  action step: bool = x' = x + 2
}
```

Actual (quint 0.33.1):

```
> [1/3] Checking whether the inductive invariant 'inv' holds in the initial state(s) defined by 'init'...
/node_modules/@informalsystems/quint/dist/src/apalache.js:185
        return cmdExecutor.run({ cmd: 'CHECK', config: JSON.stringify(c) }).then(handleResponse, handleRpcError);
                                                            ^

TypeError: Do not know how to serialize a BigInt
    at JSON.stringify (<anonymous>)
    at Object.check (.../dist/src/apalache.js:185:61)
    at .../dist/src/verify.js:88:53
    at EitherConstructor.asyncChain (.../@sweet-monads/either/cjs/index.js:125:16)
    at verifyWithApalache (.../dist/src/verify.js:88:29)
    at process.processTicksAndRejections (node:internal/process/task_queues:104:5)
```

Root cause in the distributed sources:

```js
// cliHelpers.js
function loadApalacheConfig(stage, apalacheConfig) {
  try {
    if (apalacheConfig) return JSON.parse(readFileSync(apalacheConfig, 'utf-8'));
    else return {};
  } catch (err) {
    return cliErr(`failed to read Apalache config: ${err.message}`, { ...stage, errors: [], sourceCode: new Map() });
  }
}
// apalache.js
function createConfig(loadedConfig, parsedSpec, args, inv, init, next) {
  return { ...loadedConfig, source: {...}, checker: { ...(loadedConfig.checker ?? {}), ... } };
}
// apalache.js
const check = async (c) => cmdExecutor.run({ cmd: 'CHECK', config: JSON.stringify(c) })
```

On failure `loadApalacheConfig` returns an Either-left (the `cliErr` value),
not a config; `createConfig` spreads it into the command; the spread includes
the parser stage (`...stage`) whose ids are BigInts, and `JSON.stringify`
throws. The "failed to read Apalache config" message is never printed.

## Repro 2 — `--verbosity=3` (unverified)

The campaign record states that `quint verify --verbosity=3 --backend
apalache` crashes with the same `TypeError: Do not know how to serialize a
BigInt`. It was NOT reproduced on quint 0.33.1 with the minimal spec above,
under any of: verbosity 3 alone; with a valid `--apalache-config`; with a
spawned local server; with `--server-endpoint`. All completed normally. The
BigInt payload is the same code path (`apalache.js:185`), so a second trigger
is plausible, but the exact conditions are not established here.

## Repro 3 — checker option acceptance is inconsistent

Same spec and server; only `--apalache-config` differs:

| config file content                         | result                                                             |
| ------------------------------------------- | ------------------------------------------------------------------ |
| `{"checker":{"smt-encoding":"arrays"}}`     | accepted; run completes (`[violation] Found an issue`)             |
| `{"checker":{"smtEncoding":"arrays"}}`      | `error: $.checker.smtEncoding: Unknown configuration key.`         |
| `{"checker":{"timeoutSmtSeconds":"300"}}`   | `error: $.checker.timeoutSmtSeconds: Unknown configuration key.`   |
| `{"checker":{"timeout-smt-seconds":"300"}}` | `error: $.checker.timeout-smt-seconds: Unknown configuration key.` |

`apalache-mc --config-file` accepts the kebab-case form of both keys, so
`smt-encoding` is reachable through quint while the SMT timeout is not: there
is no documented or discoverable escape hatch to pass a checker option that
quint's schema does not know. (The campaign note that quint rejects
`smt-encoding` could not be reproduced; the key is accepted.)

## Expected

- A clean, actionable error for an unreadable/missing `--apalache-config`
  path (e.g. `error: failed to read Apalache config: ENOENT: no such file or
directory, open '/nonexistent/cfg.json'`), and no crash — `loadApalacheConfig`
  should not return an Either where a config is expected.
- A defined way to pass through checker options unsupported by quint's schema
  (or a schema that mirrors Apalache's), and a single accepted spelling per
  option.

## Environment

- quint 0.33.1, Node.js v24.17.0, Linux x86_64
- Apalache 0.62.4 (server mode, separate process), `arrays` encoding
- The crash happens client-side, before any request reaches the server
  (the progress line for check 1 is printed by the client)

## Related

- `apalache-verdict-masking-and-filter-semantics.md` — client-visible state
  diverging from the server's.
- `quint-set-assignment-analysis-limits.md` — another quint-side diagnostic
  gap in the same inductive flow.
