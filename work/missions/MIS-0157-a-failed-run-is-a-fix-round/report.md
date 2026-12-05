# MIS-0157 report

## What was built

A run that failed at the change's head is now a fix round, written by the server in the same group that records the run. The model has a new mission event, `ChecksFailed`, and a new declaration of the same name. It works like a `not valid` verdict: while the mission has rounds left it lists one fix item per failed job, the next round opens and the mission goes back to `running`; after the last round it opens nothing, keeps the failures as findings and sends the mission to `problem`, which is where the Inbox item comes from. With `MAX_FIX_ROUNDS` at 3, the first and second failures resume the coder, the third makes the fixer round, and the fourth stops the mission. No agent reads a failure first and no Inbox item exists before the fourth.

The server (`checks_flow::refresh`) takes the failed jobs of the failed runs at the head, asks the host for the end of each job's log through `CodeBackend::checks`, allocates one fix number per job, and writes the recorded runs and the model's group together. A job whose log the host cannot give is kept with a line saying so. A failure of a run that was already recorded cannot open a second round: the mission has left `checks`, so a later webhook or poll finds nothing.

Past the first change, finishing a round now sends the mission to `checks` and not to `review`: the snapshot carries `change_open`, set by `ChangeOpened`, and a review request on a mission with a change goes to `checks`. This holds for rounds opened by a verdict and merge rounds too, since a new head is unchecked whatever opened the round. A mission with no change, as every CLI-only flow today, still goes to `review`.

The change's title and body are rewritten after each failure. `ChangeReport` gains `round_causes`, built by `round_causes` from the mission's events and fix items, and the body's "Rounds" section lists each fix round with its origin (the checks or the review) and the titles of its items, so a second round's body lists both.

## Differences from the mission text

- The mission asks for the fix item to carry "the end of their logs": it does, as a fenced block in the item's body. The fence is longer than any run of backticks in the log.
- Files outside the listed touches: `crates/minifactory-model/src/stored.rs` (the new event is not a human gate) and `crates/minifactory-cli/src/view/ticket.rs` (one Activity sentence, since the match is exhaustive); the mission's touches now list them. Three CLI test fixtures gained `change_open: false`.
- The mission's checklist says a failed run sends the mission "to `in progress`": the state is `running`, as everywhere else in the model.

## Code removed

None of DEC-0093's code is removed here: the local merge and the reviewer's reruns go with MIS-0158.

## Checklist

- A failed run sends the mission to a fix round 1 with the failing job names and their last log lines in the fix item and makes no Inbox item; the third failure makes a fixer round and the fourth stops the mission: `tests/server/checks.rs`, `a_failed_run_sends_the_mission_to_a_fix_round_with_the_failing_jobs_and_their_logs` and `the_third_failure_makes_the_last_round_and_the_fourth_stops_the_mission_in_problem` (the second runs four failures through the server, finishing each round, and checks the fourth makes no item and keeps the failure). The pure decision is in the model's `a_failed_run_opens_a_round_with_an_item_per_failure_and_the_new_head_goes_back_to_checks`, `the_third_failure_opens_the_last_round_and_the_fourth_sends_the_mission_to_problem` and `a_failure_needs_a_fix_item_each_before_the_last_round_and_none_after`.
- A second round updates the pull request body, which then lists both rounds and their causes: `a_second_round_rewrites_the_change_text_and_lists_both_rounds_and_their_causes`, with the fake host recording each text; the model side is `the_body_lists_each_round_with_its_cause` and `the_causes_of_the_rounds_follow_the_events_and_skip_merge_rounds_and_a_last_failure`.
- Also: only the server writes `ChecksFailed` (`the_server_alone_writes_a_failure`); a run is not turned into a second round (`a_run_still_failed_in_a_later_look_does_not_open_another_round`); a round's new head is checked, not reviewed (`a_mission_with_no_change_goes_from_its_round_to_review` and the last model test).
- Gates run here: `cargo fmt`, and `cargo test` for `minifactory-model` (828 passed), `minifactory-protocol`, `minifactory-store`, `minifactory-server` (95 passed, 3 warehouse tests failing because `duckdb` is not on PATH) and the `minifactory` binary's unit tests (832 passed, 1 failing for the same reason: `every_builtin_view_answers_on_an_empty_warehouse`). Clippy and the full workspace suite are left to CI.

## Not proven here

- No test calls GitHub: the real App and a real failed run are not exercised, and the manual run on a scratch repository is still to do.
- If the host refuses the rewrite of the change's text after the round is written, the round stands and the old text stays until the next round; the failure is said once on stderr.
- After a round, runs at the head that already ended the last checks are ignored (`judged_heads`) until the host shows the new push, so the old failed run opens no second round (`the_old_head_after_a_finished_round_waits_for_the_push_and_opens_no_round`). The Activity tab and the ticket's last findings show a failed run's failures after the last round.
- A review that starts on a mission in `review` after a round is MIS-0158's: until the reviewer starts only on a passing head, the existing orchestrator does not wait for `checks`.
