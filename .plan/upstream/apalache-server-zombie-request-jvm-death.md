# Checker server keeps solving after the client disconnects; a later request finds the JVM dead with no error trace

## Summary

The Apalache checker server does not cancel a request when its client goes
away. A client that is killed (timeout, Ctrl-C, dropped connection) leaves the
solver running. The evidence is that the server's RSS keeps growing and the
run directory's `detailed.log` keeps advancing after the client is gone. The
abandoned work then competes with the next request in the same JVM. In two
observed campaigns, the next request ended with the process gone: the client
reports `Connection dropped` / `Received RST_STREAM with code 0`, the server
log stops mid-pass, and there is no `OutOfMemoryError`, no stack trace, and no
`hs_err_pid*.log`.

## Repro

1. Start a checker server with a bounded heap:

   ```sh
   apalache-mc --config-file=cfg.json server --port=PORT   # {"checker":{"smt-encoding":"arrays"}}
   ```

2. Issue a request known to run for a long time and kill the client while it
   runs (here: a 600 s client cap):

   ```sh
   timeout 600 quint verify spec.qnt --main M --init init --step step \
     --invariant Inv --inductive-invariant Inv --max-steps 2 \
     --backend apalache --server-endpoint localhost:PORT \
     --apalache-config cfg.json
   ```

3. Sample the server process RSS while nothing is connected.

Observed: the client exits with `exit:124` at 600 s; the server process
continues. RSS reported by `ps`: 16.9 GB at the last sample before the client
cap, 19.0 GB about 110 s later, process still alive. Only an explicit `kill`
stopped it. The server's run directory kept receiving log entries.

4. Start a second request against the same server.

Observed once in a campaign record (a client-capped request was still holding
the solver when the next request arrived, and the JVM died at check 2), and
consistent with the abandoned-work measurements above: the second request ends
with

```
error: Connection dropped
```

or

```
error: Received RST_STREAM with code 0 (Call ended without gRPC status)
```

and the server process is gone (`port dead`). The server log's last line is a
mid-pass INFO line (e.g. `State 1: Checking 1 state invariants`), with no
exception, no `OutOfMemoryError: Java heap space`, and no `hs_err_pid` file in
the working directory.

The same pattern was recorded when the abandoned request was capped by the
harness rather than a timeout: a client-capped request was still holding the
solver when the next request arrived, and the JVM died at check 2 (the port
was dead afterwards).

## Why it matters

- A run that "died silently" cannot be distinguished from an infrastructure
  kill, and the abandoned request's memory is not attributable to any live
  client — it invalidates any memory measurement taken on a reused server.
- It also makes a single long request able to take down subsequent, unrelated
  requests in the same JVM.
- A campaign cannot tell whether a dead process was OOM-killed by the OS or
  lost to an internal failure, because no trace is produced.

## Expected

- Server-side cancellation when the client's channel closes (or an explicit
  `Cancel` RPC honoured by the solver), so that RSS returns to baseline.
- Per-request isolation: a failing or abandoned request should not be able to
  kill the server for later requests.
- On a resource failure, a structured error (`OOM`/`ResourceExhausted`) in the
  response and a log record, instead of a silent process death.

## Environment

- quint 0.33.1, Apalache 0.62.4 (server mode), Linux x86_64, JRE 21
- `-Xmx16g` and `-Xmx28g` servers; `arrays` encoding
  (`{"checker":{"smt-encoding":"arrays"}}`)

## Related

- `apalache-unbounded-consecution-growth.md` — the queries whose abandoned
  work produces the zombie requests measured here.
- `apalache-verdict-masking-and-filter-semantics.md` — the other case where
  the client-visible state does not reflect the server's.
