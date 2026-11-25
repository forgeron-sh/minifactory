Complete: 11 of 11 checklist lines covered; format, lint and tests pass on 731ca7c.

Started 2026-11-25T18:19Z, finished 2026-11-25T18:31Z (UTC).

## What was built

**Milestone 1, pure decisions (`crates/minifactory-cli/src/run.rs`).**
- `launch(sessions, mission, role, now) -> Launch` returns one of two answers. `Refused { running, host, started_at }` when a session of that role runs on the mission. `Allowed { lost }` otherwise, with the stale sessions of that role to record as lost.
- `AgentConfig` gains `heartbeat_seconds: NonZeroU64`, read from the optional key of `agent.toml`. The default is `DEFAULT_HEARTBEAT` (300). Zero, a negative number or anything but an integer is a `ConfigIssue` on that key.
- `next_heartbeat` and `heartbeat_due` say when the next heartbeat is due.
- `ending(Ended) -> Ending` gives the end for each way `run` stops. `session::Ended` gains `Interrupted(ExitStatus)` for that.
- `host_name` and `host()` give the host. On Unix it comes from rustix `uname`, with the `system` feature added and its reason in `Cargo.toml`. On Windows it comes from `COMPUTERNAME`, and it is `unknown` when absent.

**Milestone 2, run writes the session.**
- `spawn_and_wait` takes an infallible `tick`, which runs on each poll. It reports `Interrupted` when a signal was caught during the wait.
- In `run.rs`, a `Recorder` does the writes. Under the store lock it lists the sessions and applies `launch`, records each stale one as `Lost`, then allocates and creates the session. This happens after every refusal `run` already makes, the deadline included.
- `MINIFACTORY_SESSION` (`SESSION_VAR`) is set in the agent's environment.
- `tick` writes a heartbeat when one is due. The end is written after the agent stops, and also when the spawn or the wait fails.
- After each write, the recorder pushes to the configured authority. A failure gives one warning line per kind (push, store write) and changes nothing else.
- `--json` gains `session`.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Launch decision, `heartbeat_seconds`, heartbeat due times and endings are pure functions with unit tests that fail before the code | `src/run/tests.rs`: `a_running_session_of_the_role_refuses_the_launch`, `a_role_with_no_running_session_may_launch`, `stale_sessions_are_recorded_lost_and_do_not_block`, `a_running_session_refuses_even_beside_a_stale_one`, `heartbeat_seconds_is_read_with_its_default`, `a_heartbeat_seconds_that_is_not_a_positive_integer_is_named`, `a_heartbeat_is_due_once_the_interval_has_passed`, `each_way_run_ends_gives_its_ending`, `the_host_is_the_name_given_or_unknown` | launch: running (two running, first by id; 179 s at interval 60); none; other role, other mission, ended, lost; one or two stale; stale beside running. key: absent, 1, 300, 86400; 0, -1, 1.5, "60", true, []. due: before, at, after, unholdable interval. ending: exit 0 and 3, killed by TERM (143), timed out, interrupted (two statuses). host: name, padded, empty, blank, absent | 9 of 9 fail on 23977ea; pass on e96fe8a and 731ca7c |
| One session before the agent starts, `MINIFACTORY_SESSION`, ends with the exit code | `tests/cli/run_sessions.rs`: `a_run_records_one_session_that_ends_with_the_agents_code` | exit 0 and 5. The agent prints its variable and the session refs it sees (`SES-0001`, `refs/minifactory/sessions/SES-0001`). Mission, role, host and interval are checked, and `--json` `session` and `status` | Fails on 82bd023, passes on 731ca7c, 5 runs |
| ≥ 2 heartbeats for a 3 s agent at `heartbeat_seconds = 1` | `an_agent_of_three_seconds_leaves_at_least_two_heartbeats` | heartbeat events counted on the ref; last heartbeat after the start | as above |
| Timeout ends it `timed out`; a spawn that fails after creation ends it | `a_timeout_ends_the_session_timed_out`, `a_launch_that_fails_still_ends_the_session` | timeout 1 with `--json`; a program that does not exist | as above |
| Interrupt forwarded ends it | `a_second_run_while_one_runs_is_refused_and_writes_nothing` (its last part) | TERM to `run`, forwarded to the agent: exit 143, `Interrupted` | as above |
| A second run while the first runs: refused, one line naming the session, nothing launched, no session written | `a_second_run_while_one_runs_is_refused_and_writes_nothing` | text and `--json`. Session ids stay `[SES-0001]` and the counter ref does not change. The agent mark stays absent | Fails on 82bd023: no session existed for the counter, and the second agent would have launched. Passes on 731ca7c |
| A stale session is recorded `lost` and the run launches | `a_stale_session_is_recorded_lost_and_the_run_launches` | stale coder session written through the store 10 000 s ago at interval 300; `Lost` at or before the new session's start | Fails on 82bd023, passes on 731ca7c |
| Authority: each write reaches it. Unreachable: the agent runs to its end, `run` returns its code, one warning line | `with_an_authority_the_session_reaches_it`, `an_unreachable_authority_warns_once_and_the_agent_runs_to_its_end` | The creation is on the authority before the agent starts (the agent reads the bare repository). At the end the authority's ref equals the local one, with ≥ 2 heartbeats and the end. Unreachable: exit 5, `waited` printed, exactly one stderr line naming `origin` and `SES-0001`, all writes made locally | Fails on 82bd023, passes on 731ca7c |
| `--dry-run` writes no session | `a_dry_run_writes_no_session` | refs under `refs/minifactory/` equal before and after; no session | Passes on 82bd023 as well: it guards existing behaviour |
| Existing `run` tests pass, assertions unchanged | `tests/cli/run.rs`, `src/run/tests.rs` | — | The 36 existing end-to-end tests of `tests/cli/run.rs` and the 25 existing unit tests of `src/run/tests.rs` pass. No existing test compares the repository before and after a launch, so none needed the session refs |
| fmt, clippy, workspace tests; `run` end-to-end tests 5 times | commands below | — | all pass |
| Report maps each line to evidence | this table | — | — |

## Commands on the final commit (731ca7c)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warning |
| `cargo test --workspace` | CLI unit 81, CLI end-to-end 203, model 211, store 140, doctests 1 + 2: all pass, 0 failed |
| `cargo test -p minifactory-cli --test cli run`, five times (36 `run`, 9 `run_sessions`, 3 other tests whose name contains "run") | 48 passed on each of the 5 runs |

## Tests run against the code before the change

Each tests commit is the old-code run.

- **23977ea.** All 9 new unit tests fail against empty stubs.
- **82bd023.** 8 of 9 new end-to-end tests fail on the code before milestone 2. Those tests find no session, no `MINIFACTORY_SESSION` and no counter ref, and the second run launches. `a_dry_run_writes_no_session` passes there, as expected: it guards behaviour that already held.

## Commits that changed tests

- **23977ea**, `src/run/tests.rs`, `a_config_reads_the_command_and_the_prompt`. Its struct literal gains `heartbeat_seconds: DEFAULT_HEARTBEAT`. The compiler requires the field. The assertion is now stronger, since it also checks the default. Nothing was removed.
- **82bd023**, `tests/cli/run.rs`. This change is setup only:
  - the fake agent gains three variables, each off unless set: `AGENT_SESSION`, `AGENT_AUTHORITY` and `AGENT_SLEEP`;
  - `Setup`, its used methods, `PROMPT` and `CODER` become `pub(crate)`.

  No assertion changed.

## Decisions where the mission left room

| Ruling | Why | Cost if wrong |
| --- | --- | --- |
| `Interrupted` means a caught INT, TERM or HUP during the wait, whether it was forwarded or not | Without `--timeout`, the terminal signals the session directly and `run` forwards only TERM | A session ended by the terminal would read `exited` instead |
| `Ending::Exited.code` is `run`'s own exit code (128 + n after a signal) | The record and `run`'s status agree | A reader sees 143, not "signal 15" |
| A launch or wait that fails ends the session `Exited { code: 1 }`, the code `run` exits with then | The model has no launch-failed ending, and the model is outside `touches` | A model variant later |
| The push is `Store::push`: every Minifactory ref, in one atomic push | The store has no push for a single ref, and the store is outside `touches` | If another ref diverged on the authority, every push warns, although the session ref alone could have moved |
| One warning line per kind (push, store write), printed when `run` ends | "One warning line" with a heartbeat each second | A warning during a long session shows only at its end |
| Heartbeats are scheduled on `Instant`. Each record is stamped with the system clock, never earlier than the previous record | A clock stepping back would otherwise make the model refuse a heartbeat or the end, and leave the session running | None expected |
| The launch decision and the creation happen under the store lock | Two `run` on one clone cannot both pass | `run` waits behind another writer |
| An unreadable session is skipped by the launch decision | Same as `board`; `list sessions` reports it | A broken session cannot block a launch |
| The refusal names the session, role, mission, host and start, with the fix `wait for SES-… to end; minifactory show SES-…` | One line naming the session | None |

## Assumptions that turned out false

None.

## Not done, and why

- The Windows branch (`COMPUTERNAME`, and a tick with no signal handling) was not compiled here: there is no Windows target in this environment.
- `run` does not record `Lost` for a session that is still `running`, per NB-0080. The model side stays open.

## Notebook candidates

- `Store::push` has no form for one ref. A session's heartbeat push is refused whenever any other Minifactory ref has diverged from the authority (`crates/minifactory-store/src/transport.rs`, `push_locked`, at 731ca7c).
- The model's `Ending` has no "never launched" case. `run` records a failed launch as `Exited { code: 1 }` (`crates/minifactory-model/src/session.rs`, at 731ca7c).
- NB-0051 is settled by this mission: the reviewer may propose it `fixed`.
