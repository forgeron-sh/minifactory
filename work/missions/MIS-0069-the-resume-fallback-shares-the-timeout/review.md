# MIS-0069 review 1

Reviewed head: babeda0 (base 34608c7). Lane: full.

**Verdict: valid.** No blocking finding. No chores.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 438, cli integration 638 (1 ignored, already was), store 304, bin 294, others 1 and 2; 0 failed.

## Checklist

| Line | Covered by |
| --- | --- |
| Without `resume`, unchanged | Existing tests without `resume` pass. The timed-out output keeps the same fields (`mission`, `role`, `session`, `status`) and message as before (`timed_out` replaces the inline copy). |
| One budget, fallback gets the rest | `a_failed_resume_and_its_fallback_share_the_timeout` (fallback starts ≥2.9 s after the resume, run under 6 s, last session `TimedOut`) |
| Nothing left: timeout, no fallback | `a_resume_that_uses_the_whole_timeout_launches_no_fallback`; `the_deadline_leaves_nothing_at_or_past_it` for the exit-at-deadline race |
| Fallback within the timeout unchanged | `a_fallback_inside_the_timeout_runs_as_before` |
| Latest session | `a_fixer_session_of_round_one_or_two_is_the_latest_of_the_lineage`, `a_resumed_fixer_session_keeps_the_lineage_id`, `sessions_of_other_roles_are_not_in_the_lineage`, `the_latest_session_that_recorded_an_id_is_the_one_resumed`; integration `after_a_fallback_round_two_resumes_the_fallbacks_session` |
| Merge round | `merge_round.rs::the_coder_of_a_merge_round_resumes_the_latest_coder_session` |
| Small fixes | `getrandom` comment says gix-utils; guide has the two sentences |
| No large output on the runner's stdout/stderr | The fake agents write one line to a file; `MINIFACTORY_QUIET_AGENT` is set. Nothing large is printed. |
| `report.md` citing NB-0216, NB-0217 | present |

## Deadline arithmetic

The deadline is fixed at the first spawn and kept in the context; the fallback reuses it, so it is stopped at the phase's deadline. After a failed resume, `time_left` (`now < deadline`, none means always) gates the fallback; otherwise the phase returns the usual timeout output with code 124. A resume killed at the deadline never fell back. Tried: no timeout (always time left), exit exactly at the deadline (unit test), exit before it (integration). Nothing failed.

## Choice of session (the coder's report 1)

At the last round, a fixer session with `resumed == None` is taken for round 3's fixer and left out. Reachable only when a round 1 or 2 fixer fell back fresh (its resume failed) **and** a merge round then follows round 3: the fallback's session is skipped and an older lineage session is resumed (it lacks that round's work, but it is a valid session of the lineage). Normal paths (coder, resumed fixers, round-1 fallback followed by round 2 or by a merge round before round 3) are right. No failing test on a path normal use produces, and the result degrades rather than corrupts: a note, not a block. Recording the round on the session is outside `touches`.

The "latest session" ruling holds for every case the mission names (round 2 after a round-1 fallback is tested end to end).

## Changed test (report 2)

`no_resume_when_the_last_coder_session_has_no_id` asserted "last only", the rule the mission replaces with "latest that recorded an id". The new version asserts the new rule and keeps the no-id-at-all case as None. Accepted: not a weakened assertion, a replaced rule.

## Process checks

- Tests commit 038b12d before code commit babeda0. The only code in the tests commit is a stub `time_left` with `#[expect(dead_code)]`, which is in scope and expires with the next commit.
- Every touched file is inside `touches` (run.rs, run/tests.rs, Cargo.toml comment, run_resume.rs, merge_round.rs, getting-started.md, plus the mission folder). `status.rs`, `view/`, `overview` untouched.
- No dependency added. No `unwrap` or `let _ =` outside tests in the diff.

## Notebook candidates

- **Record the round on the session** (kind: improvement, file `crates/minifactory-cli/src/run.rs`, `in_lineage`). Settles the round-3 fixer exactly instead of by `resumed.is_some()`. Cost today: after a round 1 or 2 fresh fallback and a merge round past round 3, the fallback's session is skipped. Needs a model change, outside this mission's touches.
- **`Option<Option<Instant>>` for the shared deadline** (kind: cleanup, `Attempt.deadline`). Works but reads hard; a small enum would say "not yet fixed / none / at".

## Notebook upkeep

- NB-0216: propose `fixed` (babeda0), all three edges closed.
- NB-0217: propose `fixed` (babeda0).
