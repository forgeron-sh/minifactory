# MIS-0021 fix round 1

Brief: `fix-brief-1.md`, one item (1.1). The reviewed head is `dae99e1`. Started 2026-11-25T18:53Z, finished 2026-11-25T19:02Z (UTC).

## Item 1.1: the time spent recording the session is not charged to the agent

**What was wrong.** Two code paths charged `run`'s recording time to the agent's `--timeout`.
- The deadline was computed before `Recorder::start`, so the push after the session's creation spent the agent's time (`run.rs`).
- In `wait_until`, the deadline was judged right after `tick` with no second `try_wait`. An agent that exited during a slow heartbeat write or push was stopped as timed out (`session.rs`).

**What changed (640bafa).**
- `run.rs`:
  - The early `deadline(...)` call stays where it was, as a refusal. A `--timeout` the clock cannot hold is still refused before anything is recorded.
  - The deadline is taken again after `Recorder::start`, right before the spawn. If that second computation fails, the session is ended (`Exited { code: 1 }`) before the failure is returned, so it is never left running.
  - `Recorder::start` resets the heartbeat clock after the creation push, so the first heartbeat is due an interval after the spawn.
- `session.rs`, `wait_until`: when the deadline has passed after `tick`, it returns `child.try_wait()` rather than `None`. A session that ended during the tick is reported as exited. One that still runs is stopped, as before. This also covers the non-Unix `imp`, which uses the same `wait_until`.

**Tests (108aff2), in `tests/cli/run_sessions.rs`.** Each test uses an authority whose push waits 3 s, then fails: an ssh remote with `core.sshCommand = "sleep 3; false"`. Test 3 uses no authority.

| # | Test | Result on the reviewed code (108aff2 = dae99e1 plus the tests) | Result on 640bafa |
| --- | --- | --- | --- |
| 1 | `a_slow_creation_push_does_not_time_out_an_agent_that_exits`: `--timeout 2`, agent exits 5 at once. Asserts exit 5, `Exited { code: 5 }`, one warning line | fails: exit 124 | passes |
| 2 | `an_agent_that_exits_during_a_heartbeat_push_ends_exited`: `--timeout 4`, agent pauses 1.5 s then exits 5. Asserts exit 5, `Exited { code: 5 }`, at least one heartbeat | fails: exit 124 | passes |
| 3 | `an_agent_that_exits_while_the_store_lock_is_held_ends_exited`: no authority, `--timeout 2`, agent pauses 1.5 s then exits 5. The test takes `Store::writer` for 3 s once the agent has started. Asserts exit 5, `Exited { code: 5 }` | fails: exit 124, "timed out after 2 seconds" | passes |
| 4 | `a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent`: slow authority, hanging agent, `--timeout 2`. Asserts exit 124, `TimedOut` | passes | passes |

Test 4 passes on the reviewed code, and it cannot fail there. That code over-enforces the timeout: it stops the agent early rather than missing the timeout. The test guards the fix against disabling the timeout. It does not show the bug, so the brief's "each fails at dae99e1" holds for tests 1 to 3 only.

The fake agent in `tests/cli/run.rs` gains `AGENT_PAUSE`, which is off unless set: it sleeps, then exits with `AGENT_EXIT`. This change is setup only, and no assertion changed.

**Siblings checked.**

| Path where recording takes time | Covered by |
| --- | --- |
| The creation push | test 1 |
| A heartbeat push | test 2 |
| A heartbeat store write blocked by the lock | test 3 |
| The end write and its push | not covered. They run after the agent has stopped and the ending is decided, so no test is needed |
| Recording `lost` for stale sessions | not covered. It happens before the deadline is taken again, inside `Recorder::start` |

**Side effects checked.**
- **The timeout is still enforced.** Test 4, and `a_timeout_ends_the_session_timed_out`.
- **The clock refusal still happens before anything launches.** `a_timeout_too_large_for_the_clock_is_refused_before_anything_launches`, `the_clock_refusal_names_no_bound_in_years_and_launches_nothing`, `an_absurd_timeout_does_not_hide_*`.
- **The deadline still starts after the config is read.** `the_deadline_starts_after_the_config_is_read`.
- **The grace and kill path is unchanged.** `a_session_that_ends_during_the_grace_exits_with_its_own_code`, `the_timeout_kills_the_session_and_its_children_and_leaves_no_process`.
- **The heartbeat count holds with the reset heartbeat clock.** `an_agent_of_three_seconds_leaves_at_least_two_heartbeats`.

All of these pass on 640bafa.

**Reproduction script** `notes/review-1/slow_authority.sh` on 640bafa:

| Push delay | `--timeout` | Agent | Result |
| --- | --- | --- | --- |
| 4 s | 6 | 2 s | `exit=5 elapsed=25s`, `exited 5` |
| 4 s | 2 | 0 s | `exit=5 elapsed=16s`, `exited 5` |
| 3 s | 6 | 2 s | `exit=5 elapsed=19s`, `exited 5` |
| 3 s | 2 | 0 s | `exit=5 elapsed=12s`, `exited 5` |

Before the fix, the same runs gave `exit=124` and `timed out`. The elapsed time is still long: each write's push is synchronous, which is the mission's accepted risk "a store write that blocks delays the next heartbeat". The agent is no longer charged for it.

## Decisions

| Ruling | Why | Cost if wrong |
| --- | --- | --- |
| Keep the early deadline check and take the deadline again at the spawn | The clock refusal records nothing, as before. The agent's time starts at its spawn | None expected |
| Re-check `try_wait` only when the deadline has passed after a tick | Otherwise the next iteration's `try_wait` sees the exit anyway | None |
| Reset the heartbeat clock after the creation push | A slow creation push would otherwise make a heartbeat due at once, and its push delay the start of the wait | None |
| Pushes stay synchronous | A background thread is the reviewer's other suggestion. It would also settle note 1 of the review (non-goal), but that is a larger change than the item needs | `run` takes longer than the agent when the authority is slow (see the table above) |

## Commands on 640bafa

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warning |
| `cargo test --workspace` | CLI unit 81, CLI end-to-end 207, model 211, store 140, doctests 1 + 2: all pass |
| `cargo test -p minifactory-cli --test cli run_sessions`, five times | 13 passed on each of the 5 runs (22.5 to 22.7 s) |

## Commits since the reviewed head (dae99e1)

- f21f797 MIS-0021 review 1: not valid, fix brief 1 (merged from `claude/mis-0021-review`)
- 108aff2 MIS-0021 fix round 1 tests: recording time is not charged to the agent's timeout
- 640bafa MIS-0021 fix round 1: the deadline starts at the spawn, and the session is checked again after a tick
- this commit: fix-round-1.md and notes

## Not done

- **Non-goals left alone.** Review notes 1 (a signal forwarded late while a push runs), 2 (the push of a single ref) and 4 (a signal that arrives before the handlers are installed) were not touched, and this fix does not settle them.
- **Untested platform.** The non-Unix path was not compiled here.

## Notebook candidates

- **Synchronous pushes make `run` outlast its agent.** With an authority that is slow to fail, `run` outlasts its agent by the delay of each push: 25 s for a 2 s agent with a 4 s push (`notes/review-1/slow_authority.sh`, at 640bafa). Pushing from a background thread would bound that, and would also settle review note 1 (`crates/minifactory-cli/src/run.rs`, `Recorder::push`).
