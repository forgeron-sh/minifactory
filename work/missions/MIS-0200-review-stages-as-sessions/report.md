# MIS-0200 report

Milestone 1 is three commits: tests of the plans, the plans in the model, and `[review]` of `agent.toml` with its tests. The mission was set `ready`.

## What was built

- `minifactory-model` `review::stages`, pure: `finder_plan` gives one contract run (it reads the report) and the defect runs the difficulty asks, each in another file order and without the report. `verifier_plan` gives one fresh, read-only verifier per merged finding. `coverage` counts a failed or out-of-budget stage as failed, so `verdict` gives `incomplete`. `next` reruns an incomplete review once, then sends it to the human, and never makes it final.
- `minifactory-cli` `run`: `[review]` in `agent.toml` as DEC-0086 words it: `defect_runs` as a number or `{ low, medium, high }` (each 1 to 3, default 1, 2, 3) and a model per stage (`contract`, `defect`, `verify`), each a name or a table by difficulty. A stage with no model runs on the machine's own choice. A bad key is refused naming it.

## Checklist

- 3 defect runs and 1 contract run on a high mission, defect runs without the report: `cargo test -p minifactory-model review::stages`, tests `a_high_mission_launches_three_defect_runs_and_one_contract_run` and `the_defect_runs_do_not_see_the_report_and_the_contract_run_does`.
- A failed verifier makes the review `incomplete`, rerun once, then the human, never `valid`: tests `a_failed_stage_makes_the_review_incomplete_never_valid`, `an_out_of_budget_verifier_counts_as_failed`, `incomplete_is_rerun_once_then_goes_to_the_human`.
- Two defect runs wording one failure differently are one block: test `two_defect_runs_wording_one_failure_differently_are_one_block`.
- `git grep -n "opus\|sonnet\|haiku" crates/minifactory-*/src` still hits three places that were there before and name no model for a stage: the `init.rs` comment of a sample config, the error text of `settings.rs`, and the list of models the view offers (`view/factory.rs`). This mission adds none.
- Local gates: `cargo fmt`, `cargo test -p minifactory-model review` (61 passed), `cargo test -p minifactory-cli --bin minifactory run::` (49 passed). Clippy and the full suite are left to the CI.

## Not done, on purpose

- No session is launched: since DEC-0110 there is no orchestrator in the CLI, and the server has no runner yet (MIS-0167, MIS-0169). The plans and the rerun rule are what the runner will call. "Sessions logged with their stage" waits for that runner, as does the `Session` record gaining a stage.
- No touch was widened.
- Tests removed: none.

## Review round

One fix round after the one-pass review: `coverage` now takes the number of launched stages and counts one that never reported as failed, the stage key is `verify` as DEC-0086 names it, and `defect_runs` and the stage models accept the number and by-difficulty forms of the decision. Tests: 62 model review tests and 50 CLI `run::` tests pass.
