---
status: done
type: chore
priority: high
area: backend
---

## Goal

Eliminate every Rust `unsafe_code` site in the workspace, drop the direct
`libc` dependency, and extend `#![deny(unsafe_code)]` to the binary. The four
dylint `#[unsafe(no_mangle)]` entry points are the one inherent exception: an
unsafe *attribute* required by the dylint ABI, not `unsafe_code`.

## Inventory (verified 2026-12-10)

- `main.rs:72,80,88` — 3× `unsafe { std::env::set_var(...) }` for
  `--trivial-passwords`, `--bootstrap-admin`, `--observer-stats`.
- `init.rs:164,173` — `pid_is_alive` uses `libc::kill(pid, 0)`.
- `tasks/runtime.rs:79,85,89` — `lower_this_thread_priority` uses
  `libc::syscall(SYS_gettid)` + `libc::setpriority`.
- `auth/user_store.rs:1,1034` — module-level `allow(unsafe_code)` plus a
  test-only `libc::kill(pid, SIGKILL)`.
- `lib.rs:1` — `#![deny(unsafe_code)]` (lib only; bins uncovered).
- `utils/dylint-lints/*/src/lib.rs` — `#[unsafe(no_mangle)]` (inherent).

`rustix` 1.1.6 is already in the tree (via `tempfile`/`rocket`/`snapfab`) and
has safe equivalents: `process::test_kill_process`, `process::kill_process`,
`thread::gettid`, `process::setpriority_process`, `io::Errno::PERM`/`SRCH`,
`Pid::from_raw`. No `libc` use exists outside `backend/src`.

## Steps

1. [x] rustix swap: replace the libc calls in `init.rs`, `tasks/runtime.rs`,
       and the `user_store` test with safe rustix APIs; add `rustix` with
       features `process` + `thread`; remove the `#[allow(unsafe_code)]`
       attributes; drop the direct `libc` dependency. Verify
       `just backend-check` and the affected backend tests.
2. [x] `set_var` removal: thread CLI overrides through `run` → `initialize` →
       `AppConfig::init` → `apply_env_overrides_with`; use the flag for
       observer stats; preserve flag > env > config precedence; cover with
       tests. (`backend/tests/*.rs` still carry their own `set_var` calls —
       separate follow-up.)
3. [x] deny parity: the shipped crates deny `unsafe_code`, now via
       `[workspace.lints.rust] unsafe_code = "deny"` with crate opt-in
       (`[lints] workspace = true`); verify no unsafe remains outside the
       dylint entry points.
4. [x] Final validation: `just backend-check` + `just backend-test` green
       (1203 passed); shipped crates have no `unsafe_code`, and the only
       `#[unsafe(...)]` left in the workspace is the dylint `no_mangle` ABI.
5. [x] Test-crate unsafe, option A (hermetic seam):
   - 5a. Add a process-wide `PICASU_*` override seam (`env_override::lookup`,
     map first then real env) and route every `PICASU_*` read in `backend/src`
     through it.
   - 5b. Convert `backend/tests/*.rs` from `set_var`/`remove_var` to
     `set_override`/`clear_overrides`. The seam is sound under the mandated
     nextest runner (one process per test); plain `cargo test` shares a
     process, which the current `set_var` already assumes against. Result: no
     `unsafe` and no `set_var`/`remove_var` remain in `backend/tests`; the
     only `#[unsafe(...)]` in the workspace is the dylint `no_mangle` ABI.
     (`just backend-test` still has the pre-existing `op_sequences_converge`
     full-suite flake; see `.plan/perf-investigation.md`.)

## Out of scope

- The dylint `#[unsafe(no_mangle)]` attributes.
- The `devops-cleanup` recipe taxonomy and checker-layer items.
- Any change to `utils/quint`.
