# MIS-0110 report

Complete: 7 of 10 checklist lines covered here, 3 await the orchestrator's CI runs; format, lint and tests pass on `7dd1726`. Checks are in `notes/checks.md`. All times below were measured on a shared machine at load average 11 to 16.

## What was built

Milestone 1: `.github/workflows/ci.yml` has four jobs, `lint`, `core`, `cli-a` and `cli-b`, all on `blacksmith-4vcpu-ubuntu-2404`, each installing the pinned toolchain and restoring `Swatinem/rust-cache@v2`. `core`, `cli-a` and `cli-b` share `shared-key: tests`, saved only by `cli-a` (`save-if`); `lint` has `key: lint`. Every test step keeps its `timeout -k 15 600` and `timeout-minutes: 12`. `Cargo.toml` gains `[profile.dev.package."*"] opt-level = 2` (the test profile inherits dev). `Cargo.lock` is unchanged.

Milestone 2: workflow `env` holds `CLI_A_MODULES` (24 modules) and `CLI_B_MODULES` (28). `cli-a` runs its modules as `<module>::` filters, `cli-b` runs `--skip <module>::` for each module of `cli-a`. The guard step in `cli-a` lists the binary three times (all, A filters, B skips) and fails naming the module when a test runs in both groups or in neither, when a module is in zero or two lists, when a listed name has no tests, or when a filter of A catches a module outside A's list. `common` has no tests and is in no list.

## Split, measured at the base 902b995

Whole `cli` binary, `--report-time`, 4 threads, load 10 to 12: 986 tests, 241.5 s. Module sums are inflated by load, so groups were balanced on sums of test times (spike proposal 396/589 tests gave sums 433 s / 528 s here, 21% apart, with `run_sessions` at 196 s). Moving `merge_round` (41 s) from B to A gives A = 410 tests, sum 474.5 s, and B = 575 tests (+1 ignored), sum 486.5 s: 2.5% apart. The simulated schedule (libtest order, 4 threads) gave 118.8 s and 122.5 s.

Measured on the final commit: group A finished in 109.84 s, group B in 122.16 s. B is 11% longer than A, within the quarter. Under no load the spike measured about 76 s each; the ratio, not the absolute time, is the point.

## Checklist

| line | evidence |
|---|---|
| Four jobs run in parallel and pass | Run 46996699708 (`a3437bc`) and run 46998602317 (`fad5e7c`): `lint`, `core`, `cli-a`, `cli-b`, all on `blacksmith-4vcpu-ubuntu-2404`, started within 1 s of each other, all `success` (orchestrator, from `gh api .../runs/<id>/jobs`) |
| Every step of today's workflow has a counterpart | table below |
| Test counts of cli-a and cli-b sum to the base count | A 410 passed + B 574 passed, 1 failed (flake, below, passes alone) + 1 ignored = 410 + 575 + 1 = 986 = base binary (985 passed + 1 ignored, plus the one flake counted as passed in the workspace run). Logs: `scratchpad/groupA.txt`, `groupB.txt`. Guard listing: all = A + B with no overlap |
| The guard fails on a module in no group and on a filter catching a module of cli-b | `guard.sh` runs the real step text extracted from the yaml. Real lists: exit 0, no output. Scratch 1 (`worktree` removed from `CLI_A_MODULES`): `module worktree is in 0 lists, expected 1`, rc 1. Scratch 2 (`view` added to A, removed from B): `a filter of cli-a catches module overview`, `a filter of cli-a catches module review`, rc 1. Scratch files were outside the repo; the real file is unchanged |
| Second run restores the shared cache, compile shorter | Run 1 compiled inside its first cargo step: `cli-a` guard 74 s, `cli-b` group B 151 s, `core` model 17 s, `lint` clippy 42 s and Windows 44 s. Run 2 restored the caches: guard 10 s, group B 71 s, model 13 s, clippy 7 s, Windows 4 s (orchestrator) |
| Neither group's test step is more than a quarter longer | A `finished in 109.84s`, B `finished in 122.16s`: B is 1.11 times A |
| Wall time of the first three CI runs | Run 1: 209 s (23:40:12 to 23:43:41), jobs `lint` 104 s, `core` 183 s, `cli-a` 163 s, `cli-b` 167 s. Run 2: 123 s (23:53:11 to 23:55:14), jobs `lint` 26 s, `core` 98 s, `cli-a` 93 s, `cli-b` 85 s. Before: 921 s for the single job (run 46917151403). A first run on `6477d65` was cancelled by the next push; a third run follows the next push (orchestrator) |
| `cargo test --workspace --no-fail-fast` passes with the new profile | passed on `7dd1726`, 491 s, counts in `notes/checks.md` |
| fmt, clippy, tests pass; code rules hold | fmt, clippy `-D warnings`, Windows check: passed; no Rust code changed |
| Report maps each line to evidence | this table |

Old step to new step:

| old step | new job and step |
|---|---|
| Format | `lint`: Format |
| Clippy | `lint`: Clippy |
| Test the model (`timeout`) | `core`: Test the model |
| Test the store (`timeout`) | `core`: Test the store |
| Test the binary's units (`timeout`) | `core`: Test the binary's units |
| Test the command line (`timeout`) | `cli-a`: group A and `cli-b`: group B, each under `timeout -k 15 600` |
| Check the Windows target | `lint`: Check the Windows target |
| Install toolchain, tool versions | each of the four jobs |

## Decisions where the mission left room

- Shared cache saved by `cli-a`, because it builds the full dev-dependency set of the `cli` test binary; `core` and `cli-b` only restore. If wrong: `core` compiles a few crates the cache lacks.
- The guard compares real `--list` output, with B's skips run through libtest, so it proves the filters as libtest applies them. It does not detect a test that is in both lists by name when the lists differ from the filters; the module-list check covers that.
- Guard is inline shell with bash features (`<<<`, `<(...)`), as GitHub's default `bash` shell supports.

## Assumptions that turned out false

Load: other agents were building, so absolute times (clippy 98 s, workspace tests 491 s) are higher than the spike's. `core` is the slowest job by the spike's estimate (store and binary units run one after the other); not changed, DEC-0095 keeps it.

## Not done

CI lines (job list, cache hit, three-run wall times): the orchestrator's. Nothing was pushed.

## Notebook candidates

- `crates/minifactory-cli/tests/cli/pipe.rs:80`, `version_into_a_closed_stdout_exits_1_without_a_panic`, at `7dd1726`: failed once in group B under load (exit 0, expected 1), passed alone six times and in the workspace run; a race, no open note names it.
- NB-0304 (`checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`) failed once in the base measuring run (load 10 to 12), passed alone on rerun (1.09 s) and in the workspace run.
