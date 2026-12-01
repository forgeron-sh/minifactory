# MIS-0073 review 2

Reviewed head: `0c59221` (fix round 1 on `claude/mis-0073-coder`; base of the fix `905e70c`). Standard: `fix-brief-1.md`.

**Verdict: valid.** Item 1.1 is fixed. No blocking finding, no chores.

## Item 1.1: a stale session is drawn in the history as lost: fixed

- Commits since `905e70c`: `4eae024` (tests), `e706f51` (fix), `0c59221` (report). The tests come first and compile alone.
- Fix diff: `history` takes the time of the call and keeps a session with no end whose `Session::state(now)` is stale; it draws `✗ <role> SES-n <duration> lost`, the duration from its start to its last heartbeat, in session order, any role. `history_of` passes `write::now()`. Files: `live.rs`, `orchestrate.rs`, `tests/cli/run_screen.rs`, all inside the brief's scope and the mission's `touches`.
- Tests at `4eae024` (tests commit, code of `905e70c`): `a_stale_coder_is_crossed_as_lost_in_its_place_in_the_order`, `a_stale_reviewer_and_a_stale_fixer_are_crossed_as_lost_too` and `run_screen::a_stale_session_opens_the_screen_as_lost_and_is_drawn_once` fail. They pass at `0c59221`. `a_running_session_with_a_fresh_heartbeat_is_not_a_past_phase` passes before and after, as the report says (guards behaviour).
- Replay through `script -qfc` (100 columns, fake agent), a coder SES-0001 recorded with no end and started 10 000 s ago, then `run MIS-0001`. First frame: `✗ coder SES-0001 0s lost`, then `● coder running`, `○ reviewer`, `○ checks`, `○ merge`. Next frames: `✗ coder SES-0001 … lost`, `✓ coder SES-0002`, `✓ reviewer SES-0003`; last frame: `✗ coder SES-0001 lost`, `✓ coder SES-0002`, `✓ reviewer SES-0003`, `✓ checks`, `✓ merge`, then `✓ merged`. SES-0001 is drawn once in every frame, though the launch records it lost during the call. The `0s` is my setup (the store gives it a heartbeat equal to its start); the 1m00s duration is in the unit test.
- Running session: a coder SES-0001 started 5 s ago with a fresh heartbeat, then `run`: the history holds no line for it; the only running line is the one `redraw` draws, and the launch is refused (`SES-0001 is running the coder`). Not drawn as past, not drawn twice.

## Commands, at `0c59221`

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 476, cli integration 655 (1 ignored, as before), model 306, store 307, others 3; 0 failed.
- cli test binary as uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups`, binary and test binary copied to `/tmp`): 655 passed, 0 failed, 1 ignored; stderr empty. (The flaky test of review 1 passed this time.)

## Process checks

- Existing assertions: the fix removes only the old calls and adds the `now` argument; one setup change (`a_session_still_live_is_not_a_past_phase` gives its running session a fresh heartbeat, because with a clock far after its start it would be stale). Its assertion is unchanged. No other existing line removed in tests.
- No large output: added test lines hold no `println!`, `eprintln!`, `inherit` or `dbg!`.
- No dependency added; the fix is inside the brief's scope.

## Notebook candidates

None new. The three of review 1 stand (commit-order trap, `redraw` running line before a refused launch and no screen on plan stops, flaky `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` under load).

## Notebook upkeep

None: no open note on `live.rs` or `orchestrate.rs` was named by the mission.
