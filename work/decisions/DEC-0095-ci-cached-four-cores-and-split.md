+++
id = "DEC-0095"
title = "CI: a cached build on a 4-vCPU Blacksmith runner, the tests split into parallel jobs, and dependencies built with optimisation in the dev and test profiles"
status = "superseded"
superseded_by = "DEC-0099"
kind = "architecture"
+++

## Context

CI is one job, `check`, on `blacksmith-2vcpu-ubuntu-2404`, with no cache. Run `8e16688` (2026-12-02) took 12.2 minutes:

| Step | Seconds |
| --- | --- |
| Toolchain and setup | 12 |
| Clippy | 43 |
| Model tests | 14 |
| Store tests | 102 |
| Binary unit tests | 91 |
| CLI end-to-end tests | 424 |
| Windows check | 18 |

Compilation is 131 s of it, done from nothing on every run. The median of 36 successful runs is 9.0 minutes; it grows with the test count.

Blacksmith serves the official `actions/cache` (and the actions built on it, such as `Swatinem/rust-cache`) from a cache next to the runner, with no change to the workflow beyond the cache step. Its own `useblacksmith/rust-cache` fork is archived; the upstream action is the one to use. Blacksmith also offers sticky disks (`useblacksmith/stickydisk`), persistent volumes mounted by key.

Measured on the 4-core container, with no other build running:

| Suite | Default profile | Dependencies at `opt-level = 2` |
| --- | --- | --- |
| Store tests | 52 s | 47 s |
| Binary unit tests | 102 s | 78 s |
| CLI end-to-end, without the two 130-second tests | 182 s | 169 s |

The CLI end-to-end binary took 285 s of wall time on 4 cores against 424 s on the 2-vCPU runner.

## Choice

1. **Cache.** `Swatinem/rust-cache@v2` after the toolchain step, in every job that compiles. `core`, `cli-a` and `cli-b` compile the same test build and share one cache key (`shared-key`), saved by one of them; `lint` keeps its own (clippy and the Windows target). No sticky disk for now: the cache action brings the compile to 17 to 48 s per job. A sticky disk is reconsidered for a job whose cached compile stays above 60 s.
2. **Runner.** `blacksmith-4vcpu-ubuntu-2404` for every job (measured to get a runner on 2026-12-02).
3. **Jobs in parallel.**
   - `lint`: fmt, clippy, the Windows check.
   - `core`: the model, the store and the binary's unit tests.
   - `cli-a` and `cli-b`: the CLI end-to-end binary split by test module into two groups of similar measured time. `cli-a` runs its modules by filters ending in `::`; `cli-b` runs the rest of the binary with `--skip <module>::` for each module of `cli-a`, since a libtest filter is a substring (`sessions::` also matches `run_sessions::`). Each family of modules whose names contain one another (`sessions` and `run_sessions`; `questions` and `run_questions`; `view`, `overview` and `review`) stays in one group. A guard step lists the binary's tests and fails when a test is run by neither group or by both, or when a filter of `cli-a` catches a module outside `cli-a`; helper modules without tests (`common`) are in no group.
   The workflow's per-step `timeout` wrappers stay.
4. **Profile.** `[profile.dev.package."*"] opt-level = 2` in the workspace `Cargo.toml`: dependencies (gix, its hashing and compression) are built with optimisation in the dev and test profiles; the workspace's own crates stay at the default.
5. `concurrency` with `cancel-in-progress` stays.

## Consequences

- MIS-0110 changes `.github/workflows/ci.yml` and `Cargo.toml`. It is merged after MIS-0106, which removes about 270 s from the `run`, `run_push` and `run_sessions` modules; the groups are balanced on the times measured after MIS-0106.
- Measured by a throwaway CI run on 2026-12-02 (`work/spikes/2026-12-02/SPK-CI.md`): wall time 921 s for the single job, 302 s with a cold cache, 205 to 213 s with a warm one. Billed at 4-vCPU price, a warm run costs about 1.25 to 1.3 times today's and a cold run about 1.9 times. Every test ran once: 985 passed and 1 ignored across `cli-a` and `cli-b`.
- After MIS-0106 the slowest job is expected to be `core` (store then binary units, about 120 s of tests), not a CLI group.
- `opt-level = 2` on dependencies (`work/spikes/2026-12-02/SPK-DEC-0095.md`): tests 397 s to 341 s locally, a cold build 55 s to 111 s, an incremental rebuild after one edit unchanged (about 3 s).
- Debugging a dependency in a debugger is less precise with optimisation on; accepted, the project debugs its own crates.
