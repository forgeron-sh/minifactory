# MIS-0069 report

Outcome: done. Edges of NB-0216 closed, comment of NB-0217 fixed. Tests commit 038b12d, then the code commit that carries this report. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass (bin 294, cli integration 638 with 1 ignored that was already, model 438, store 304, others small; 0 failed).

## One budget (milestone 1)

`run` fixes the phase deadline once, at the first spawn (the session's creation and push are still not the agent's time), and the fresh fallback reuses it, so the fallback is stopped at the phase's deadline. When the resume fails and `time_left` finds nothing left, no fallback launches and the phase ends as a timeout (code 124, same message). Tests in `run_resume.rs`: a resume failing at 3 s of 4 leaves the fallback the rest (fallback starts at least 2.9 s after the resume, run lasts under 6 s, last session ends `TimedOut`); a resume that uses the whole timeout launches no fallback; a fallback inside the timeout is unchanged. Unit test `the_deadline_leaves_nothing_at_or_past_it`. Both new integration tests with a deadline failed before the code commit (the first on the old code; the no-fallback one passes on old code too, because a resume killed at the deadline never fell back: the exit-just-before-deadline race is covered by the unit test of `time_left`).

## The latest session (milestone 2)

`resumable` takes the latest session of the mission that recorded an agent session id and is of the coder's lineage: the coder, or a fixer. Reviewer and author sessions are never. The host check stays on that session. Integration test: round 1's resume fails, the fallback runs under its own id, round 2 resumes that id. Unit tests on the choice.

Rulings:
- A session does not record its round, so "a fixer of round 1 or 2" cannot be read from it. At the last round, a fixer session that resumed nothing is taken for round 3's fixer (fresh by design, holds none of the earlier work) and is left out. Cost if wrong: a fresh fallback of an earlier round's fixer is lost for a merge round after round 3, and the session before it is resumed. Recording the round on the session (a model change, outside this mission's touches) would remove the guess.
- The existing test `no_resume_when_the_last_coder_session_has_no_id` asserted the old "last only" rule that the mission replaces ("the latest ... that recorded an id"); it is now `the_latest_session_that_recorded_an_id_is_the_one_resumed`, with the no-id-at-all case kept as None.

## The merge round (milestone 3)

`merge_round.rs::the_coder_of_a_merge_round_resumes_the_latest_coder_session`: a conflicting mission opens a merge round; the coder launched for it gets `--resume` with the id of MIS-0001's first coder session, read from a wrapper that records each launch's arguments. It passes on the code of MIS-0067 too: it guards preserved behaviour, as the mission asks.

## Small fixes (milestone 4)

The `getrandom` comment in `Cargo.toml` says gix-utils (checked with `cargo tree -i getrandom@0.4`: it comes through gix-utils). The guide's "Resuming the coder" paragraph gained the two sentences. Without `resume`, behaviour and output are unchanged; the existing tests without `resume` pass. Test output is small and goes to the sessions' logs.

## Notebook candidates

- Record the round on the session, to settle the round-3 fixer exactly instead of by the rule above.
- Cited: NB-0216 (the three edges), NB-0217 (the comment).
