# MIS-0186 report

The mission was a draft written against the git-refs era, so its first commit refreshes it against `main` and sets it `ready`: its touches named view files of the CLI, while the slice is a pure function, so they now name a new model module, the model's `Cargo.toml` and `Cargo.lock`; its context named `change.rs`, which no longer exists, and now names this repository's `ci.yml`, which the tests read.

The graph lives in `crates/minifactory-model/src/workflow.rs`. `parse` reads a workflow's text into its jobs in file order, each with its name, its `needs` (a string or a list), its `if` as written, and its matrix. A matrix is expanded as GitHub does: the product of its axes with the first axis outermost, `exclude` removing what it matches, and each `include` entry extending every combination whose original values it does not change, or standing alone when it extends none. A matrix given as an expression stays one job that keeps the expression. `Workflow::layout` then gives the stages, a job's column being one past the furthest of what it needs, the nodes of a column in file order with a matrix job once per value, and a line from every node of each need to every node of the job. A node is greyed when its `if` is false, written bare or as `${{ false }}`, or when it needs a greyed job and its `if` does not call `always()`, `failure()` or `cancelled()`, since GitHub skips such a job too. An unknown need and a cycle of needs are refused with the job at fault. The labels follow GitHub: the job's name or id, with `${{ matrix.key }}` replaced when the name uses it, otherwise the values in brackets after it.

The tests read `ci.yml` and the two fixtures with `include_str!`, so the model still does no I/O; drawing the graph is MIS-0187's.

## Checklist

- **`ci.yml` and a fixture with `needs: [a, b]`, a matrix of 3 and a job under `if: false` lay out with the stage count, columns and greyed job expected.** `this_repository_ci_is_one_stage_of_one_job` lays out this repository's `ci.yml` as one stage holding `check`. `fan_in_lays_out_three_stages_from_needs` lays out `fixtures/fan-in.yml` as three stages: `a`, `b`, `never`; the three `test` values and `after-never`; `publish`. `fan_in_draws_a_line_from_each_need_to_each_matrix_value` checks the ten lines, and `a_job_under_if_false_is_greyed_and_so_is_what_needs_it` the greyed `never` and `after-never`. `fixtures/matrix.yml` covers exclude and include, a name built from the matrix, `${{ false }}`, `always()` and a matrix from an expression. `cargo test -p minifactory-model workflow` gives `test result: ok. 15 passed; 0 failed`.
- **The repository checks pass and the code rules of `CLAUDE.md` hold.** Locally `cargo fmt -p minifactory-model` changed nothing else and `cargo clippy -p minifactory-model --all-targets -- -D warnings` printed nothing; the rest is the CI's, on the pull request.
- **The report maps each checklist line to the test or command that proves it.** This section.

## Dependencies

- `yaml-rust2` 0.13, MIT or Apache-2.0, without its default `encoding` feature: the workflow is YAML and the workspace had no YAML parser. It is pure Rust and keeps a mapping's keys in file order, which the order of the jobs in a column needs. It is declared in the model's `Cargo.toml` and not the workspace's, as the refreshed mission asks, because MIS-0146 owns the root `Cargo.toml` in parallel.
- `hashlink` and `arraydeque`, both MIT or Apache-2.0, come with `yaml-rust2`: the ordered map it parses mappings into, and the buffer of its scanner.
