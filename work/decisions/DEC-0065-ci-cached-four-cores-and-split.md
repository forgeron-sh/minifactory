+++
id = "DEC-0065"
title = "CI: a cached build on a 4-vCPU Blacksmith runner, the tests split into parallel jobs, and dependencies built with optimisation in the dev and test profiles"
status = "proposed"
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

1. **Cache.** `Swatinem/rust-cache@v2` after the toolchain step, in every job that compiles. No sticky disk for now: the cache action is enough to remove most of the 131 s, and a sticky disk is a paid volume to manage. It is reconsidered if the cached compile stays above 60 s.
2. **Runner.** `blacksmith-4vcpu-ubuntu-2404` for every job.
3. **Jobs in parallel.**
   - `lint`: fmt, clippy, the Windows check.
   - `core`: the model, the store and the binary's unit tests.
   - `cli-a` and `cli-b`: the CLI end-to-end binary split by test module into two groups of similar measured time, each group named as a list of module filters in the workflow. A step fails when a module of `tests/cli/` is in neither group or in both.
   The workflow's per-step `timeout` wrappers stay.
4. **Profile.** `[profile.dev.package."*"] opt-level = 2` in the workspace `Cargo.toml`: dependencies (gix, its hashing and compression) are built with optimisation in the dev and test profiles; the workspace's own crates stay at the default.
5. `concurrency` with `cancel-in-progress` stays.

## Consequences

- MIS-0110 changes `.github/workflows/ci.yml` and `Cargo.toml`.
- A 4-vCPU runner costs about twice the minutes of a 2-vCPU one; with four shorter jobs the billed minutes stay of the same order and the wall time falls.
- Expected wall time of CI: about 5 minutes, bounded by the slower of `cli-a` and `cli-b` plus a cached compile. Measured after the change on three runs.
- Debugging a dependency in a debugger is less precise with optimisation on; accepted, the project debugs its own crates.
