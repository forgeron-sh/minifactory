# MIS-0073 fix brief 1

Mission: MIS-0073. Reviewed commit: `905e70c`. Round 1 of 3. Items in working order: 1.1.

Everything not listed here is a note in the notebook and is not to be touched in this round. Keep every existing assertion.

### Item 1.1: Draw a stale session in the history as lost

- **Blocks because:** the Objective says "the screen opens with every session the mission has recorded, oldest first, each as a line like the ones `run` draws today ... a mark per how it ended". A session left by a crash has no end, and `history` drops it.
- **Evidence:** at `905e70c`, a coder SES-0001 recorded with no end and a heartbeat 10 000 s old, then `run MIS-0001` on a pseudo-terminal with the fake agent: no frame, first to last, holds SES-0001; they list `coder SES-0002`, `reviewer SES-0003`, `checks`, `merge`. `history` filters `session.end.is_some()`, `history_of` runs once on the first read, and the launch records the session lost after that.
- **Actor:** the human running `run` after an agent crash, kill or lost host. Normal use.
- **Expected:** in the human form, a session of the mission with no end whose state is stale (`Session::state` at the time of the call) opens the screen as a past line, in session order with the others, crossed `✗`, with the word `lost` and a duration from its start to its last heartbeat; a session with no end that is not stale (running) is still not drawn as past; a stale session of any role (coder, reviewer, fixer) is handled the same, and it is drawn once even though the launch records it lost during the call.
- **Scope:** `crates/minifactory-cli/src/live.rs`, `crates/minifactory-cli/src/orchestrate.rs`, `crates/minifactory-cli/tests/cli/run_screen.rs`.
- **Proof of done:** write first, failing at `905e70c`:
  - a unit test in `live::history_tests`: a stale coder and a done reviewer give `✗ coder  SES-0001  <n>s lost` then the reviewer line; a running session (fresh heartbeat) gives no line;
  - a unit test for a stale reviewer and a stale fixer;
  - a test in `run_screen.rs`: a stale coder recorded as in `run_sessions::a_stale_session_is_recorded_lost_and_the_run_launches`, then `run` on the pseudo-terminal: the first frame holds its `✗ ... lost` line, and the last frame holds it once, followed by the new coder.
  Then `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the cli binary once as uid 65534.
- **Non-goals:** a stop decided by the plan before any launch draws no screen (NB for the human, note 2 of the review); the `● coder running` line shown before a refused launch (same note).
- **Depends on:** none.
- Suggestion: have `history` take the time of the call and use `Session::state`, as `shown::session_words` does.
