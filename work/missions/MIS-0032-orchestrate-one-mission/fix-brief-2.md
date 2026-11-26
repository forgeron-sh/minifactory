# Fix brief 2: MIS-0032

Mission MIS-0032, reviewed commit `ea0a78d`, round 2 of 3.

Items, in working order: 2.1, then 2.2.

Everything not listed here is a note in the notebook and is not to be touched in this round.
Keep every existing assertion.

### Item 2.1: Report an interrupt that kills a step's subprocess as "interrupted"

- **Blocks because:** brief 1, item 1.1, Expected: an INT, TERM or HUP that reaches `orchestrate` "at any moment after it started (during a session, after an agent ended, while `run` exits, while the worktree is made, before the merge) leads to ... the stop "interrupted" with `minifactory orchestrate <MIS-ID>` as next, exit 1."
- **Evidence:** at `ea0a78d`, the fixer's e2e test, coder case, run in 6 parallel copies (`notes/reviews/round-2/stress.patch`, `review_after_coder`, output in `after-coder.txt`): 72 of 270 runs end with no stop line and `minifactory: cannot create the worktree of MIS-0001: git worktree refused: no output`, and 1 ends `stopped: minifactory run launched no reviewer session (exit code 130) ...; next: minifactory run MIS-0001 reviewer --dry-run`.
- **Actor:** the human presses Ctrl-C at the terminal as a session ends, while `orchestrate` makes the next worktree or starts the next `run`.
- **Expected:** when the watch has seen a signal, every way `Live::launch` ends after it reports the stop "interrupted", next `minifactory orchestrate <MIS-ID>`, exit 1. That covers `worktree::run` failing, `run` exiting with no session recorded, and the store read after the session. A failure with no signal seen keeps its current error or stop.
- **Scope:** `crates/minifactory-cli/src/orchestrate.rs`, `crates/minifactory-cli/tests/cli/orchestrate.rs`.
- **Proof of done:** tests written first, failing at `ea0a78d`:
  - e2e: the coder case of item 2.2's test, robust as item 2.2 asks. It must fail at `ea0a78d` in the reviewer's stress run.
  - If the fixer finds a deterministic way to make `git worktree` or `run` die of the signal (for example a check that waits for the signal), a test for each of the two paths. Otherwise say so in `fix-round-2.md`.
  Commands: `cargo test -p minifactory-cli orchestrate`, fmt, clippy `-D warnings`, `cargo test --workspace`.
- **Non-goals:** a worktree add refused without a signal ending as an error (review 1, note 2); a signal during `merge::run` (review 2, note 1).
- **Depends on:** none.
- Suggestion: check `self.watch.raised()` on the `Err` of `worktree::run` and next to `interrupted` on the no-session path.

### Item 2.2: Make the e2e proof of an interrupt between steps pass on every run

- **Blocks because:** checklist: "`cargo test --workspace` pass ... In the `full` lane, the `orchestrate` end-to-end tests pass five times in a row." At `ea0a78d` both fail intermittently.
- **Evidence:** at `ea0a78d`: `cargo test --workspace` had 1 failure, and the five `orchestrate` runs gave 16, 16, 16, 15 + 1 failed, 16. The failure: `reviewer SES-0002 exited 0 | stopped: git worktree refused: no output; next: minifactory merge MIS-0001`. Under load, the reviewer case gave 25 of 270 merged with exit 0 and 39 of 270 merge stops: the signal landed once `merge::run` had started, which `drive` cannot prevent. The coder case had 1 run where the helper's signal arrived only during the reviewer.
- **Actor:** anyone running the suite, the coder, the reviewer or CI.
- **Expected:** `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing` (or what replaces it) passes on every run, under the parallel load of the suite. It asserts, for INT, TERM and HUP sent to the group once the coder's `run` is gone: exit 1, the stop "interrupted" with `minifactory orchestrate MIS-0001` as next, no merge, base unchanged, and no session started after the signal. It still fails at `35f8734`.
- **Scope:** `crates/minifactory-cli/tests/cli/orchestrate.rs`.
- **Proof of done:** the next reviewer runs `cargo test --workspace` three times, `cargo test -p minifactory-cli --test cli orchestrate` five times, and the stress of `notes/reviews/round-2/stress.patch` (6 parallel copies, adapted to the new test) with no failure. The reviewer also runs the test at `35f8734` and expects a failure.
- **Non-goals:** asserting what a signal during the merge gives (review 2, note 1). The reviewer case may be dropped: brief 1 asked for the coder case only, and the unit test `an_interrupt_after_the_review_that_made_the_mission_done_merges_nothing` covers the check before the merge. It may also be kept, with assertions that hold wherever the signal lands. Say which in `fix-round-2.md`.
- **Depends on:** 2.1.
- Suggestion: the helper writes the time it sent the signal to the agent log, and the test asserts that no agent stamp is later than it, rather than a fixed list of launched roles.
