+++
id = "MIS-0110"
title = "CI: cached build on 4 vCPU, the tests in four parallel jobs, dependencies optimised in the dev profile"
status = "draft"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0065"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0065-ci-cached-four-cores-and-split.md",
  ".github/workflows/ci.yml",
  "Cargo.toml",
]
touches = [".github/workflows/ci.yml", "Cargo.toml", "Cargo.lock"]
drives = []
+++

## Objective

CI is one job on a 2-vCPU Blacksmith runner with no cache: 12.2 minutes on 2026-12-02, of which 131 s compile and 424 s the CLI end-to-end binary. After this mission, CI runs four jobs in parallel on `blacksmith-4vcpu-ubuntu-2404`, each restoring a build cache with `Swatinem/rust-cache@v2`, and the workspace builds its dependencies with `opt-level = 2` in the dev and test profiles, as DEC-0065 decides. Every check that runs today still runs once per push.

## Scope

**Out of scope.** A sticky disk (DEC-0065 defers it). cargo-nextest or any new tool. Changing a test to balance the groups. A required-check setting on GitHub (a repository setting, done by the human).

**Accepted risks.** The two groups of the CLI binary drift out of balance as tests are added: accepted, the guard step only ensures no module is missed; the balance is revisited when one group exceeds the other by half.

**Review focus.** A module of `tests/cli/` that no group runs, or that both run: milestone 2. A check of today's workflow that no job runs any more (fmt, clippy, each test binary, the Windows check, the `timeout` wrappers): milestone 1.

## Milestones

1. **Four jobs with a cache on 4 vCPU.** `lint` (fmt, clippy, Windows check), `core` (model, store, the binary's unit tests), `cli-a` and `cli-b` (the CLI end-to-end binary, one group of modules each). Every job runs on `blacksmith-4vcpu-ubuntu-2404`, installs the pinned toolchain as today, and restores `Swatinem/rust-cache@v2` before compiling. The `timeout` wrappers and step timeouts of today stay on every test step. `Cargo.toml` gains `[profile.dev.package."*"] opt-level = 2`.
2. **The groups cover every module once.** The workflow names the modules of each group as filters. A step in `cli-a` lists the modules of the binary (`--list`) and fails, naming the module, when one is in neither group or in both. The groups are chosen from the measured times in Notes so that neither exceeds the other by more than a quarter.

## Checklist

- [ ] On the pull request of this mission, the four jobs run in parallel on `blacksmith-4vcpu-ubuntu-2404` and pass, shown by the run's job list in the report.
- [ ] Every step of today's workflow has a counterpart in one of the four jobs (fmt, clippy, model, store, binary units, CLI end-to-end, Windows check), each test step under a `timeout` wrapper, shown by a table in the report mapping old step to new job and step.
- [ ] The sum of the test counts printed by `cli-a` and `cli-b` equals the count of the CLI binary in one job today (985 passed and 1 ignored at `8e16688`, or the count at the mission's base), shown by the two runs' logs.
- [ ] The guard step fails when a module is in no group: shown by a push of a scratch commit that removes one module from its group (then reverted), with the failing run linked in the report.
- [ ] The second run on an unchanged `Cargo.lock` restores the cache, and its compile is shorter than the first run's, shown by the two runs' step times in the report.
- [ ] The wall time of three consecutive runs of the final commit is written in the report, with each job's time.
- [ ] Locally, `cargo test --workspace --no-fail-fast` passes with the new profile, and the report gives the wall time of the store, the binary units and the CLI binary before and after the profile change on the same machine.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Measured sum of test times per module of the CLI binary on 2026-12-02 (4 cores; MIS-0106 removes about 280 s from `run`, `run_push` and `run_sessions` together): `run_sessions` 221 s, `run` 177 s, `run_push` 176 s, `notes` 62 s, `status` 46 s, `orchestrate` 43 s, `merge_round` 37 s, `rules` 33 s, `orchestrate_queue` 27 s, `initiatives` 26 s, `sync` 23 s, `note_import` 22 s, `merge` 22 s, `questions` 21 s; every other module under 20 s. Measure again at your base with `RUSTC_BOOTSTRAP=1 <cli binary> -Z unstable-options --report-time --format json` and say which numbers you used.
- Blacksmith serves `actions/cache` from a cache next to the runner with no other change; `useblacksmith/rust-cache` is archived, use the upstream action.
- A libtest filter matches a substring: `run` also matches `run_push`. Use `--exact` lists, or module prefixes ending in `::`, and prove the coverage with the guard step.
- Stop condition: if the `blacksmith-4vcpu-ubuntu-2404` label gets no runner, stop and say so: the label is a setting of the organisation.
