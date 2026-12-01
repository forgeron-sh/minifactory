# MIS-0073 fix round 1

Reviewed head `905e70c`. Brief: `fix-brief-1.md`, one item.

## Item 1.1: a stale session is drawn in the history as lost

**Wrong:** `live::history` dropped every session with no end, so a session left by a crash never appeared, and the launch records it lost only after the history was built.

**Changed:** `history(sessions, merged, now)` also keeps a session with no end whose `Session::state(now)` is stale. It is drawn `✗ <role> SES-n <duration> lost`, in session order with the others, whatever the role, with the duration from its start to its last heartbeat. A running session (fresh heartbeat) is still not a past line. `orchestrate::history_of` passes `write::now()`. The history is built once, at the first read, so the session the launch then records lost is already drawn and is not drawn again (checked in the last frame).

**Tests, written first (commit `f4a1f4b` tests; fail at the reviewed behaviour):**
- `live::history_tests`: `a_stale_coder_is_crossed_as_lost_in_its_place_in_the_order` and `a_stale_reviewer_and_a_stale_fixer_are_crossed_as_lost_too` fail on the stub; `a_running_session_with_a_fresh_heartbeat_is_not_a_past_phase` passes before and after (guards preserved behaviour).
- `run_screen::a_stale_session_opens_the_screen_as_lost_and_is_drawn_once`, on a pseudo-terminal with the fake agent, the stale coder recorded as in `run_sessions`: fails before (no SES-0001 line in the first frame); now the first frame holds `✗ ... lost`, and the last frame lists SES-0001, SES-0002, SES-0003 once each.

**Setup changes to existing tests, no assertion changed:** `history` takes the time, so each call passes `NOW`; `a_session_still_live_is_not_a_past_phase` now gives its running session a fresh heartbeat, since with a clock far after its start it would be stale.

**Siblings:** coder, reviewer, fixer (unit tests); stale before running (integration). **Side effects:** a session lost *during* the call is not read again by the history, so no duplicate; sessions with an end are unchanged (all earlier history tests pass).

## Commands, on the final commit

- `cargo fmt --all`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 476, cli integration 655 (1 ignored, as before), model 306, store 307, others 3; 0 failed.
- CLI test binary as uid 65534 (copy in /tmp, `setpriv`, `CARGO_BIN_EXE_minifactory` set): 655 passed, 1 ignored.

## Not done

The non-goals of the brief: a stop decided before any launch draws no screen; `● coder running` is drawn before a refused launch.

## Notebook candidates

None new.
