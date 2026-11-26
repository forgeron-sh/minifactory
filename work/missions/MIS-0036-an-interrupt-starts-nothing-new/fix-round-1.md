# MIS-0036 fix round 1

Reviewed head `6b377f0`. Commits since: merge of the supervisor's branch (review, ruling, fix brief), tests `6933628`, code `9d22a04`, this file.

## Item 1.1: `run` finishes its closing writes

- **Wrong:** `spawn_and_wait` puts the default action back, so a signal reaching `run` after its agent ended killed it during the end save, push wait and `Ended` record.
- **Changed:** `run.rs` holds a `session::Watch` from before the session is recorded until it returns. A signal in the closing writes is caught, and `run` finishes and exits with its usual code. A signal seen between the session's creation and the spawn records the end as `interrupted`, launches nothing and exits 130 (or 143 / 129 by signal). A signal between that check and the fork is passed to the agent with the spawn (`Relay`, no `all`).
- **Tests, failing at `6b377f0`** (copied onto a worktree of that commit): `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` (slow authority, TERM during the last push wait; got a death by TERM, no code 5), `orchestrate::one_ctrl_c_on_the_orchestrator_leaves_the_coders_session_ended_every_time` (the review's reproduction, 20 rounds, group INT; fails there, passes at `9d22a04`).
- **Not tested:** the creation-to-spawn path. The window is microseconds and no test hits it deterministically. It is covered by reading only.
- **Siblings checked:** the failure paths of `run` (launch error, deadline refused) return before or after the watch with the same ends; `--dry-run` returns before the watch starts, as before.

## Item 1.2: `checks`

- **Reproduced differently from the brief.** At `6b377f0`, `checks::run` already holds a `Watch` and `run_all` already takes a stop (commit `8edca45`, `checks.rs` line 353), so a signal between two checks does not kill the command. The test I wrote for the brief fails at `6b377f0` for another reason: when the signal lands as a check ends with code 0, the verdict was `Interrupted(1)` and the command exited 1, not 130.
- **Changed:** in that case the code is the raised signal's (`stop()`), 1 only when none is known. Merge's interrupted report gets the same code.
- **Test:** `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`, 15 rounds; fails at `6b377f0` in every round (exit 1).

## Item 1.3: the queue test

`orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` now accepts only: nothing held, or the hold written first (`held, then interrupted`, or plain `held (…)` when the second mission's turn had come) with MIS-0002 `not reached` or `interrupted`, never started, ready and not held. The stress driver was not run by me.

## Commands, on the final commit

`cargo fmt --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0; `cargo test --workspace` 0 (cli unit 169, cli end-to-end 354 with 1 ignored, store 195, model 247); `cargo test -p minifactory-cli --test cli -- orchestrate merge checks run`: 147 passed, five times in a row.

## Not done

- The review's stress driver on the queue, the merge and the single mission: not run here.
- Six parallel copies of the Ctrl-C reproduction hung when I tried them by hand and were killed; the plain single run is the evidence above.

## Notebook candidates

- The creation-to-spawn path in `run` has no deterministic test.
