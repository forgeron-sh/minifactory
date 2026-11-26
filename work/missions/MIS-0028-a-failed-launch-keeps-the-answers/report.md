# MIS-0028 report

Head: see `git log` (the commit that carries this report), on `claude/mis-0028-failed-launch`. The mission file says `draft`; treated as ready as instructed.

## What changed

- `Ending::Failed` (serialized `failed`) in the model. `shown.rs` shows it as `failed to launch or wait`. The summary `status` match in `run` gives it the exit code, like the other process endings.
- `run` records `Failed` at both launch paths (deadline at the spawn, `spawn_and_wait` error). `LAUNCH_FAILED` is removed. Exit code and failure line are unchanged.
- `answers` walks the role's sessions on the mission from the latest back, with exhaustive matches on `SessionEnd` and `Ending` (no `_`, no `matches!`). It skips `failed`, `timed out`, `interrupted` and lost sessions. It stops at `waiting` and gives its questions. It stops at `exited` or a running session and gives none.

## Checklist, with evidence

- `Ending::Failed` exists, serialized, an end, shown: `session::tests::failed_is_an_end_serialized_failed` (model, 237 pass). The test passes in its tests commit because the variant is declared there to compile (see Rulings). `shown.rs` text is checked by `a_launch_that_fails_ends_the_session_failed` through `show`.
- `answers` rule: `run::tests::the_answers_skip_sessions_whose_agent_did_not_run_to_its_own_end` covers waiting then failed, then timed out and interrupted, then lost, then exited, then running, waiting alone, a failure then exited, failed alone and no session. It failed before the code (left `None`, right `Some`), and the cli bin tests now pass 114/114.
- Missing program records `failed`, same exit code and message: `run_sessions::a_launch_that_fails_ends_the_session_failed` checks the session end, `show` and `show --json`. The existing `a_launch_that_fails_still_ends_the_session` is unchanged and passes. Failed on the old code in a separate worktree.
- Failed relaunch, then a working one, gets the answers: `run_questions::a_failed_relaunch_keeps_the_answers_for_the_next_agent`. Failed on the old code in the worktree.
- No answers after a session that exited on its own: the last step of that same test. A fourth run, after the exited third, sees no `MINIFACTORY_ANSWERS`.
- Exhaustive match: read `run.rs`, `answers`.
- Preserved behaviour: every other existing `run`, `run_sessions` and `run_questions` test passes unchanged.
- Checks at 62cd884: `cargo fmt --check` ok. `cargo clippy --workspace --all-targets -- -D warnings` clean. `cargo test --workspace`: model passes, bin 114 pass, cli 277 pass, 1 fail (`run_push::a_launch_failure_prints_the_push_warning_with_it`, the block above). The `run_sessions` + `run_questions` tests passed 5 runs in a row (35/35 each). I did not run the 5x on `run_push`, which cannot pass before the block is settled.

## Widening of touches

`run_push.rs` joined `touches` on 2026-11-26 at the coder's question (merged from e80da1b). One assertion changed, in `a_launch_failure_prints_the_push_warning_with_it`: `Ending::Exited { code: 1 }` became `Ending::Failed`. It stated the behaviour this mission replaces. The `run_push` end-to-end tests passed five runs in a row (6 pass, 1 ignored each time).

Final checks on the merged head: `cargo fmt --check` ok, clippy clean, `cargo test --workspace` all pass (cli 278 pass, 1 ignored; bin 114; model 237; others pass). The earlier workspace failure and the Checks line above are superseded by this.

## Rulings

- The tests commit declares `Failed` with its two arms, because the exhaustive matches would not compile without them. So the model test passes there.
- I wrote the milestone 2 code before its end-to-end tests, against the skill's order. I proved the tests guard the fix by running both on the code before my change.
- The "no answers after an exited session" end-to-end case is the end of the relaunch test, not a separate test. The sequence is the same.
- Unit-test expectation fix: my first draft expected one question where both belonged to the same session. The test was wrong, not the code.

## Notebook candidates

- NB-0085 and NB-0096 are settled here; the reviewer proposes them `fixed`.
