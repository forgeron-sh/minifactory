# MIS-0058 report

A coder session can now be launched on a mission `running` at round 0, and `orchestrate` launches it when its run starts on such a mission.

## What changed

- **`run` resumes the coder** (`run.rs`, `fits`). `Role::Coder` is accepted when `turn` is `Turn::Milestones`; `Turn::Milestones` stays its own variant. Any other role there is refused with the fix `minifactory run <MIS> coder`. The old text "a coder starts only on a ready mission" is gone from the code. The question refusal, the lane check and the worktree warning are untouched and still apply. A coder at running round 1 or more is still refused, with the fixer's command.
- **`orchestrate` resumes only at the start of a run** (`orchestrate.rs`, `next_step`). On `Turn::Milestones` with `last` `None` it launches the coder; after a session of this run it stops with "the coder ended with milestones under way" and the board.
- **Guide** (`docs/getting-started.md`, section 6): one paragraph, "A coder that ended mid-way". The question paragraph already said nothing contrary, so it is unchanged.

## Tests (each seen failing before the code commit, passing after)

- `run/tests.rs`: `a_role_is_accepted_only_on_its_turn` (coder accepted on `Milestones`, others refused naming the coder's command), `a_coder_resumes_a_running_mission_at_round_zero_and_no_one_else`, `a_coder_is_refused_on_a_running_mission_past_round_zero`.
- `orchestrate/tests.rs`: `running_at_round_zero_launches_the_coder_when_the_run_has_launched_nothing` (was `..._stops_for_the_board`); the stop after a moved session is unchanged.
- `tests/cli/run.rs`: `a_coder_whose_milestone_is_started_is_launched_again`. Also `each_role_is_accepted_only_in_the_state_that_fits_it`: its running mission now expects the coder as the fitting role (an expectation changed, not weakened).
- `tests/cli/run_questions.rs`: `a_coder_asking_during_its_milestones_is_refused_then_resumed_with_the_answer` (checks `MINIFACTORY_ANSWERS=QST-0001`).
- `tests/cli/orchestrate.rs`: `a_coder_that_ended_mid_way_is_resumed_by_the_next_run_only`, with two new stand-in coder modes, `half` and `rest`.

The tests commit is `MIS-0058 tests: ...`; the code commit follows it. Both are on `claude/mis-0058-coder`.

## Checks, on the final commit

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`, run once under load: 331 unit passed; 476 CLI passed, 5 failed, all signal or hangup tests (`a_signal_*` x3, `a_hangup_to_run_under_a_timeout_reaches_the_session`, `view::pty::hup_ends_the_view_with_129`). The same tests passed on a rerun alone (7 of 7). The earlier full run of the same code had them passing (479 passed, only my two then-broken new tests failing). I read it as timing under load (this run took 320 s against 115 s); I did not run the suite a third time, so the full suite has not been seen green in a single run.

## Points outside the mission

- `work/missions/MIS-0010-run-an-agent-session/report.md` still quotes the old refusal text. It is a finished mission's report, outside `touches`, so left as is. The checklist line "no longer exists anywhere" holds for code, tests and docs only.
- Out of scope, as asked, noted without change: `run` does not refuse a second coder while a first one is alive on a `running` mission beyond the existing per-role launch check of DEC-0016; I did not examine this further.
