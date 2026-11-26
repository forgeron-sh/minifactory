# Fix brief 3: MIS-0032

Mission MIS-0032, reviewed commit `c1d10f1`, round 3 of 3.

Items, in working order: 3.1.

Everything not listed here is a note in the notebook and is not to be touched in this round.
Keep every existing assertion.

### Item 3.1: Launch no session once the watch has seen a signal

- **Blocks because:** brief 2, item 2.2, Expected: the test asserts "no session started after the signal"; brief 1, item 1.1, Expected: the signal "leads to no further `run` launch and no merge started after it"; mission checklist: an INT "launches nothing more".
- **Evidence:** at `c1d10f1`, `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing` in 6 parallel copies, 15 runs per signal each (`notes/reviews/round-3/stress.patch`, `drive.py`, `head-timed.txt`): 31 of 270 runs launched the reviewer, all ending `reviewer SES-0002 exited 0 | stopped: interrupted`. In 13 of them the reviewer's `run` was forked 10 to 20 ms after the signal had been delivered to the group. The test passes all 270 because it accepts any prefix of coder, reviewer and no longer checks the mission's state.
- **Actor:** the human presses Ctrl-C as the coder's session ends, while `orchestrate` prepares the next `run`.
- **Expected:** for INT, TERM and HUP sent to `orchestrate`'s group once the coder's `run` is gone, no `run` is forked after the signal was delivered. The run ends with exit 1, the stop "interrupted" with `minifactory orchestrate MIS-0001` as next, no merge, and the base unchanged.
- **Scope:** `crates/minifactory-cli/src/orchestrate.rs`, `crates/minifactory-cli/tests/cli/orchestrate.rs`.
- **Proof of done:** first, the e2e test gets an assertion that fails when a `run` is forked after the signal. It must fail at `c1d10f1` in the stress below. Then the fix. The next reviewer runs `cargo test --workspace` three times, `cargo test -p minifactory-cli --test cli orchestrate` five times, and the stress of `notes/reviews/round-3/` (6 parallel copies through `drive.py`). They expect no failure at the fix, and failures at `c1d10f1`. Also fmt and clippy `-D warnings`.
- **Non-goals:** the microsecond window between a last check and the fork, which only `session.rs` could close (review 3, note 1). A signal during `merge::run` (review 2, note 1). A reviewer that started before the signal and was interrupted by it stays acceptable.
- **Depends on:** none.
- Suggestion, code: check `self.watch.raised()` again immediately before `spawn_and_wait`, after `drop(store)` (`notes/reviews/round-3/pre-spawn-check.patch`: 1 launch in 270, and it started before the signal).
- Suggestion, test: a stamp taken before the `kill` is not a sound bound, because the helper can be slow. Have the killer run in its own session (`setsid`) so that it survives the signal and records a tick after `kill` returns: the 22nd field of `/proc/self/stat` of a fresh process. Have the agent record its parent `run`'s start tick (`/proc/$PPID/stat`, field 22). Then assert that no `run`'s start tick is greater than the post-kill tick. Equal ticks (same 10 ms) pass. The stress patch already does this. Restore the mission state assertion for the case where only the coder was launched.
