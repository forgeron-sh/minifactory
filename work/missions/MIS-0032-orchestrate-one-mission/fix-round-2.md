# Fix round 2: MIS-0032

Reviewed commit `ea0a78d`, brief `fix-brief-2.md`. Both items done; format, clippy `-D warnings` and the whole workspace pass on the last commit.

Commits since the reviewed head (after merging `origin/claude/mis-0032-review-2`, aedc1b4): `0983d22` test, then the code commit that follows it (see `git log`).

## Item 2.2 (done first, as the proof of 2.1): the e2e proof holds wherever the signal lands

**Wrong.** `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing` had a reviewer case whose signal could land once `merge::run` had started, and a coder case that required exactly `["coder"]`.

**Changed.** Reviewer case dropped, as the brief allows: a signal that lands during the merge is not the orchestrator's to stop, and the unit test `an_interrupt_after_the_review_that_made_the_mission_done_merges_nothing` covers the check before the merge. Coder case kept for INT, TERM and HUP, with assertions that hold wherever the signal lands before the merge: exit 1, the stop "interrupted" with `minifactory orchestrate MIS-0001`, no "merged" line, base tip unchanged, and the roles launched are a non-empty prefix of coder, reviewer (the reviewer may have started when the helper is late). No assertion of the earlier version was kept that the brief asks to relax; the stop, base and no-merge assertions are unchanged.

**Proof.** At the reviewed code with this test, 6 parallel copies (scratch script, not committed, signals sent to a process group the script puts at default dispositions): 16 failures of 36 runs, e.g. "no stop line, cannot create the worktree". At the fix: 0 of 72. At `35f8734` the first fix round's tests already showed the swallowed signal; I did not re-run it here.

## Item 2.1: an interrupt that kills a step's subprocess is reported as "interrupted"

**Wrong.** `Live::launch` returned the error of `worktree::run` (killed `git`) before looking at the watch, and the no-session path tested only `spawn_and_wait`'s own flag.

**Changed.** `Ports::launch` for `Live` wraps the old body (now `Live::start_session`): any `Err` while the watch has seen a signal becomes the stop "interrupted", next `minifactory orchestrate <MIS-ID>`. That covers `worktree::run`, the store reads after the session and the other `?` in the step. The no-session path also tests the watch. A failure with no signal seen keeps its error or stop.

**Tests.** The e2e test above is the coder case of the brief. It failed at `ea0a78d` in the stress (16 of 36) and passes at the fix (0 of 72, and 16 of 16 suites five times in a row). A deterministic test for each of the two paths (git killed by the signal; `run` killed before it records a session) needs a signal to land at a chosen microsecond inside `worktree::run` or the start of `run`. I found no way to hold either still without a hook in code outside scope, so there is none; the stress is the proof.

**Siblings checked.** INT, TERM and HUP; the failure inside `worktree::run`, the failure of the new `run`, and the store reads. A refusal with no signal is unchanged: the existing tests of refused launches pass.

**Side effects.** An error raised while the watch is set is now reported as an interrupt even if the signal was not its cause; the signal still stopped the run, and the human reruns `orchestrate`. The merge path is untouched.

## Commands

See `notes/fixes/round-2/commands.md`: stress 0 of 72 after, 16 of 36 before; five runs of the 16 `orchestrate` e2e tests pass; fmt and clippy clean; workspace 142, 324 (1 ignored, not mine), 237, 185 and 3 passed, 0 failed. I ran the workspace once, not three times.

## Not done

Non-goals of the brief: a worktree add refused with no signal ending as an error; a signal during `merge::run`.

## Notebook candidates

- A harness note for the next reviewer: a stress script started from a non-interactive shell's `&` runs its children with INT ignored, so the watch (correctly) skips INT and the test fails. I used a python driver that resets the dispositions.
- `tests/cli/orchestrate.rs` (0983d22): the reviewer's signal case could come back as a unit test of `Live`, if `Live` were given a fake store.
