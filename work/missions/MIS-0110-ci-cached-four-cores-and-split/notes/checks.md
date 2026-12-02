# Final checks

Commit `7dd1726` (worktree clean). Target dir `target-0110`, shared machine, load average 11 to 16 throughout (other agents build beside this one), so every time below carries load.

| command | result | wall |
|---|---|---|
| `cargo fmt --all -- --check` | passed | 2 s |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed (cold build of the new profile) | 98 s |
| `RUSTFLAGS="-D warnings" cargo check --workspace --target x86_64-pc-windows-gnu` | passed (cold) | 134 s |
| `cargo test --workspace --no-fail-fast` | passed | 491 s |

`cargo test --workspace --no-fail-fast` per binary:

| binary | passed | failed | ignored | finished in |
|---|---|---|---|---|
| minifactory-cli unit (`src/main.rs`) | 623 | 0 | 0 | 130.94 s |
| minifactory-cli `cli` | 985 | 0 | 1 | 238.23 s |
| minifactory-model unit | 702 | 0 | 0 | 0.25 s |
| minifactory-store unit | 0 | 0 | 0 | 0.00 s |
| minifactory-store `store` | 419 | 0 | 0 | 72.02 s |
| doc-tests (three) | 1 + 0 + 0 | 0 | 0 | 0.11 s |

Group runs on the same commit, the two test steps of `cli-a` and `cli-b` as the workflow writes them:

| step | passed | failed | ignored | finished in |
|---|---|---|---|---|
| group A, `-- <module>:: ...` | 410 | 0 | 0 | 109.84 s |
| group B, `-- --skip <module>:: ...` | 574 | 1 | 1 | 122.16 s |

Group B failed `pipe::version_into_a_closed_stdout_exits_1_without_a_panic` (exit code 0, expected 1). It is not named in an open notebook note. Run alone with `pipe::`, six times in a row: 5 passed each time. In the full `--workspace` run on the same commit, it passed. Treated as a load flake of the test (it closes a pipe against a child that may already have written), not as a failure of the change. Recorded as a notebook candidate in the report.

Before the final commit, the measuring run of the whole `cli` binary at the base `902b995` (load 10 to 12) failed `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` (NB-0304, named flaky). Its rerun alone is the line below.

| flaky test (NB-0304) | result in the full runs | rerun alone |
|---|---|---|
| `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` | failed once at the base (measuring run), passed in the workspace run on `7dd1726` | passed, 1 test, 1.09 s |
