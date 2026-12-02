+++
id = "MIS-0110"
title = "CI: cached build on 4 vCPU, the tests in four parallel jobs, dependencies optimised in the dev profile"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0065"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0065-ci-cached-four-cores-and-split.md",
  "work/spikes/2026-12-02/SPK-CI.md",
  "work/spikes/2026-12-02/ci-spike.yml",
  "work/spikes/2026-12-02/SPK-DEC-0065.md",
  ".github/workflows/ci.yml",
]
touches = [".github/workflows/ci.yml", "Cargo.toml", "Cargo.lock"]
drives = []
+++

## Objective

CI is one job on a 2-vCPU Blacksmith runner with no cache: 921 s on the last run measured. After this mission, CI runs four jobs in parallel on `blacksmith-4vcpu-ubuntu-2404` with `Swatinem/rust-cache@v2`, and the workspace builds its dependencies with `opt-level = 2` in the dev and test profiles, as DEC-0065 decides. Every check that runs today still runs once per push. The spike workflow of 2026-12-02 (`work/spikes/2026-12-02/ci-spike.yml`) ran in 302 s cold and 205 to 213 s warm. This mission starts after MIS-0106 is merged: the groups are balanced on the times measured after it.

## Scope

**Out of scope.** A sticky disk (DEC-0065 defers it). cargo-nextest or any new tool. Changing a test to balance the groups. A required-check setting on GitHub (a repository setting, done by the human). Moving the store tests out of `core` (DEC-0065 keeps them there).

**Accepted risks.** The groups drift out of balance as tests are added: accepted, the guard ensures no test is missed; the balance is revisited when one group's tests take half again as long as the other's.

**Review focus.** A test of the `cli` binary that no group runs, or that both run, including through a substring filter: milestone 2. A check of today's workflow that no job runs any more (fmt, clippy, each test binary, the Windows check, the `timeout` wrappers): milestone 1.

## Milestones

1. **Four jobs with a shared cache on 4 vCPU.** `lint` (fmt, clippy, Windows check), `core` (model, store, the binary's unit tests), `cli-a` and `cli-b` (the CLI end-to-end binary, one group each). Every job runs on `blacksmith-4vcpu-ubuntu-2404`, installs the pinned toolchain as today, and restores `Swatinem/rust-cache@v2` before compiling; `core`, `cli-a` and `cli-b` use one `shared-key`, saved by one of them; `lint` keeps its own key. The `timeout` wrappers and step timeouts of today stay on every test step. `Cargo.toml` gains `[profile.dev.package."*"] opt-level = 2`.
2. **The groups cover every test once.** `cli-a` runs its modules by filters ending in `::`; `cli-b` runs the binary with `--skip <module>::` for each module of `cli-a`. Families of modules whose names contain one another stay in one group (`sessions` and `run_sessions`; `questions` and `run_questions`; `view`, `overview` and `review`). A guard step in `cli-a` lists the binary's tests (`-- --list`) and fails, naming the test or module, when a test is run by neither group or by both, or when a filter of `cli-a` catches a module outside `cli-a`. `common` has no tests and is in no group. The groups are chosen from times measured at the mission's base, so that neither group's tests take more than a quarter longer than the other's.

## Checklist

- [ ] Once the orchestrator pushes the mission's head, the four jobs run in parallel on `blacksmith-4vcpu-ubuntu-2404` and pass, shown by the run's job list (added to the report by the orchestrator).
- [ ] Every step of today's workflow has a counterpart in one of the four jobs (fmt, clippy, model, store, binary units, CLI end-to-end, Windows check), each test step under a `timeout` wrapper, shown by a table in the report mapping old step to new job and step.
- [ ] The test counts printed by `cli-a` and `cli-b` sum to the count of the `cli` binary at the mission's base, passed and ignored, shown by the two jobs' logs and the base count.
- [ ] The guard fails when a module is in no group, and when a filter of `cli-a` catches a module of `cli-b`: the guard is a shell step that can run locally against the built `cli` binary; shown by running it locally on two scratch edits of the group lists (reverted), with its output in the report, and passing on the real lists.
- [ ] The second CI run on an unchanged `Cargo.lock` restores the shared cache in `core`, `cli-a` and `cli-b`, and each job's compile is shorter than on the first run, shown by the two runs' step times (added by the orchestrator).
- [ ] Neither CLI group's test step takes more than a quarter longer than the other's on the final commit, shown by their `finished in` times.
- [ ] The wall time of the first three CI runs after the push is written in the report by the orchestrator, with each job's time and the sum of job times.
- [ ] Locally, `cargo test --workspace --no-fail-fast` passes with the new profile.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Start from `work/spikes/2026-12-02/ci-spike.yml` (ran green three times) and fix what its report lists: its split was out of balance (`cli-a` 170 s of tests, `cli-b` 62 s) because it was measured before MIS-0106; its cache keys were per job.
- Measure module times at your base: `cargo test -p minifactory-cli --test cli --no-run` prints the binary; run it from `crates/minifactory-cli` with `RUSTC_BOOTSTRAP=1 <binary> -Z unstable-options --report-time --format json` and `CARGO_BIN_EXE_minifactory` and `CARGO_MANIFEST_DIR` set as cargo sets them, in the foreground (never under `nohup`). `work/spikes/2026-12-02/SPK-DEC-0065.md` proposes a balanced split after MIS-0106.
- You do not push: the orchestrator pushes your commits and records the CI lines. Write the CI lines of your report as "to be filled by the orchestrator". Validate the workflow's syntax locally (for example with `python3 -c 'import yaml,sys; yaml.safe_load(open(sys.argv[1]))' .github/workflows/ci.yml`) and run each job's commands locally once.
- Stop condition: if the 4-vCPU label gets no runner, stop and say so.
