# MIS-0027 report

Complete: 10 of 10 checklist lines covered; format, lint and tests pass on `5bc06b7`. One consequence of the accepted risk was not foreseen by the mission and needs a human: an abandoned push leaves the store lock file behind (section 8).

## What was built

**Milestone 1.** `crates/minifactory-cli/src/run/push.rs` holds `Pusher`, declared as `run::push`. `Pusher::spawn` starts a thread that runs a `FnMut() -> Result<(), String> + Send` push. `request` sets a flag and returns, `busy` says whether a push runs or is asked for, `failures` drains the failures since the last call, `wait` waits until idle up to a deadline, and `finish` asks for a last push, waits up to a limit and says whether every push completed. A dropped pusher tells its thread to stop.

**Milestone 2.** `Recorder` in `run.rs` owns an `Option<Pusher>` and every push it made before is now a `request`: after the creation, after a heartbeat, after a drive save while running and at the end, and after the end. The store handle used by the thread: `Store` is not `Send` (gix is built without its `parallel` feature, so the repository holds `Rc`s), so each push opens its own `Store` on the pusher thread with `Store::open` on the same working tree, or the common directory of a bare repository. At the end, `run` waits for its last pushes for at most `LAST_PUSH` (ten seconds), then gives one push warning naming `minifactory sync`. A launch failure after the session exists now returns an `Output` that carries the session's warnings and then the failure (NB-0092). `tests/cli/common.rs`: `minifactory()` removes `MINIFACTORY_SESSION` (NB-0089).

## Checklist

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| A request never blocks, overlapping requests give exactly one more push, `finish` waits up to its limit and reports an incomplete wait, a failed push is reported once | `run/push/tests.rs`: `a_request_returns_at_once_while_a_push_sleeps`, `five_requests_during_one_push_give_exactly_one_more`, `finish_waits_for_a_push_in_progress_and_the_last_one`, `finish_returns_at_its_limit_when_a_push_outlasts_it`, `a_failed_push_is_reported_once` | request while idle and while a push sleeps; five requests give 2 pushes, none later, never two at once; finish complete after the push in progress and the last; finish returns between 0.5 and 1.5 s with a 3 s push and a 0.5 s limit; a failure drained once, a later success adds nothing | all 5 fail at `dac4320` (stubs), pass at `835d810` and at `5bc06b7` |
| Push 6 s, hanging agent under `--timeout 2` gets TERM within 3 s of its start | `run_push.rs`: `an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push` | the trap's file time minus the start file's; exit 124; `TimedOut`; the warning naming sync | old code: `TERM after 13.028s`; passes 5 runs of 5 |
| Push 6 s, INT to `run` 1.5 s after the start during a heartbeat push reaches the agent within 1 s | `run_push.rs`: `an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once` | the transport counts real connections: the creation's fails at once, the heartbeat's sleeps 6 s; the test asserts the count is 2 when it sends INT; exit 130; `Interrupted`; the warning naming sync | old code: `INT after 5.577s`; passes 5 runs of 5 |
| Push 60 s, `run` exits within 15 s with the agent's code, the end recorded locally, one warning naming `minifactory sync` | `run_push.rs`: `a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end` | elapsed < 15 s; exit 5; `Exited { code: 5 }`; exactly one stderr line naming `minifactory sync`, naming SES-0001 | old code: `run took 240.08s`; new code about 10 s; passes 5 runs of 5 |
| Reachable authority: creation, heartbeats and end reach it, the end is its last record | `run_push.rs`: `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last` | from the authority's pre-receive log: the first push of the session ref is its creation, one push carries a heartbeat, the heads pushed are in history order, the last is the end; authority ref equals the local one | passes on the old code too (preserved behaviour, the checklist does not ask it to fail); passes 5 runs of 5 |
| Launch failure after creation prints the session's warnings with the failure | `run_push.rs`: `a_launch_failure_prints_the_push_warning_with_it`; no-warning variant: existing `run_sessions::a_launch_that_fails_still_saves_the_drive_at_the_end` (`assert_one_line_error`) | a failed push: 2 lines, one `cannot launch`, one `cannot push SES-0001` naming sync, exit 1, the end `Exited { code: 1 }`; no warning: one line as before | old code: 1 line instead of 2; passes 5 runs of 5 |
| `minifactory()` removes `MINIFACTORY_SESSION` | `tests/cli/common.rs` at `5bc06b7`, lines 41-48; `run_push.rs`: `the_suite_helper_does_not_pass_an_inherited_session_on`, which reruns the test binary with `MINIFACTORY_SESSION=SES-0001` on the ignored `the_suite_helper_with_a_session_in_its_environment` | `question ask` through the helper reports `MINIFACTORY_SESSION is not set` | old code: `MINIFACTORY_SESSION names SES-0001, which does not exist`; passes |
| Preserved behaviour of `run`, `run_sessions`, `run_questions`, drive saves and heartbeats | the existing tests, files unchanged (`git diff b7fbd3a -- tests/cli/run.rs tests/cli/run_sessions.rs tests/cli/run_questions.rs` is empty) | — | 260 passed, 1 ignored (the helper test above) |
| `cargo fmt`, clippy, `cargo test --workspace`; `run` end-to-end tests five times | commands below | — | all exit 0; 76 passed, 0 failed in each of 5 runs |
| The report maps each line to its proof | this table | — | — |

## Commands on the final commit `5bc06b7`

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 101, CLI end-to-end 260 passed and 1 ignored, model 236, store unit 0, store 150, doc tests 0, 1 and 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run`, five times in a row | 76 passed, 0 failed, 1 ignored each time; 40.2 to 41.2 s |

## Tests run against the code before the change

Milestone 1: at `dac4320` (tests with empty items) the 5 unit tests fail: four at `0 started`, one at `pusher.wait(...)`.

Milestone 2: the tests file of `56bb3c8` (identical to the final one except the clock fix of `5bc06b7`) run on the code of `b7fbd3a`, in a worktree with its own target directory: 5 fail, 1 passes. Failing: TERM after 13.0 s, INT after 5.6 s, run took 240 s, the launch failure printed 1 line, the inherited session reached `question ask`. Passing: the reachable-authority test, which guards preserved behaviour.

## Commits that changed tests

- `5bc06b7` changes `an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once` only in how it reads the sending time: from a file touched before the kill rather than `SystemTime::now()`. File times use the kernel's coarse clock, which lagged the system clock by 3.5 ms in one workspace run and made `duration_since` fail. The one-second assertion is unchanged.
- `tests/cli/common.rs`: `minifactory()` also removes `MINIFACTORY_SESSION`. Setup only; it is the NB-0089 fix the mission asks for.
- No existing test file of `run`, `run_sessions` or `run_questions` changed.

## Decisions where the mission left room

- **Heartbeats and the end are written with `Store::append`, without the store lock.** `Store::push` holds the store-wide lock for the whole git push, and `Store::writer` waits up to ten seconds for it. With the old `writer().and_then(append)`, a heartbeat on the poll loop waits for the push in progress, and the end write waits ten seconds then fails, so the 60 s test could not hold. `append` moves one ref, the session's own, by compare-and-swap against the head `run` holds; the lock exists for writes of several refs and sends, which a single-ref append is not. Cost if wrong: if the lock is required for every write, this mission cannot be done without a store change, and the poll loop waits for each push again.
- **A drive save due during this run's own push waits for the next check after it.** A save writes several refs and needs the lock. `busy` is true while a push runs or is asked for; once it is false, only this run's own requests can start one, so the save never meets this run's push. When the save is due does not change. Cost if wrong: under a slow authority, saves while running are later by up to one push.
- **The end save's push is waited for before the end is written, and that wait and `finish` share ten seconds.** Existing `saved_before_the_end` asserts the drive content reaches the authority in an earlier push than the end; without the wait, one coalesced push could carry both. The shared limit keeps the wait at the end to ten seconds in all. With no end save, `finish` gets ten seconds less the time to write the end. Cost if wrong: after an end save, `finish` gets less than ten seconds. The end save itself still takes the store lock, so another process holding it can add up to ten seconds, as before this mission.
- **One push warning per session, built at the end.** A failed push and a last push that did not end are one line: existing `a_slow_creation_push_does_not_time_out_an_agent_that_exits` asserts one stderr line, and its transport now gives both. Cost if wrong: none found.
- **The INT test passes `--timeout 30`.** Without a timeout the agent shares `run`'s process group and `run` passes on only TERM (MIS-0010); with one, `run` forwards INT to the agent's group, which is what the test measures.

## Assumptions that turned out false

- **The abandoned push leaves the store lock behind.** The mission's accepted risk says a push in progress when `run` exits "may finish or fail on its own", and `minifactory sync` sends the rest. The push holds `.git/minifactory.lock`, whose removal happens when the lock is dropped, which never happens once `run` exits. Reproduced with `slow_authority.sh` of MIS-0021 and a 60 s push: after `run` exited and the push's process ended, `minifactory sync` failed with `.git/minifactory.lock is held by another writer, or was left by one that crashed: remove it if no writer runs`. Any later writer of that repository fails the same way until a human removes the file. `run` cannot remove it safely: the pusher thread may still be waiting for a lock that another process holds. I kept the behaviour the mission asked for and added to the warning: `(if sync finds the store lock that push left, remove it once no git push of this repository runs)`. A real fix needs the store (a push that can be abandoned, or a lock released at exit): see notebook candidates.
- **Git runs `core.sshCommand` once with `-G`** to learn which ssh it is before each connection. A transport that counts its runs counts that probe, and a first version of the INT test passed on the old code because of it. The transport now ignores `-G`. With `sleep N; false` as the command, each push therefore takes 2N seconds; the tests' thresholds hold either way.

## Not done, and why

Nothing in the checklist. NB-0084, NB-0086 and NB-0095 are untouched, as the mission says.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 report"
file = "crates/minifactory-store/src/transport.rs"
commit = "5bc06b7"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A push that `run` gives up on at its end keeps the store lock: `Store::push` holds `.git/minifactory.lock` for the whole git push, and when `run` exits during it the lock file is never removed. Every later writer, `minifactory sync` included, then fails with the lock "held by another writer" until a human removes it. Reproduced with MIS-0021's `slow_authority.sh` and a 60 s push. `run`'s warning says so, but `sync` sending the rest needs the human first.

A store that can abandon a push (a push the caller can stop, or a lock released at process exit), in its own mission.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 report"
file = "crates/minifactory-cli/src/run.rs"
commit = "5bc06b7"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The end save of `run` takes the store lock with `Store::writer`, which waits up to ten seconds. When `run`'s own push is stuck on an authority that does not answer, that push holds the lock, so a session with a drive folder waits those ten seconds and its end save fails; the ten seconds `run` gives its last pushes are then spent, so `finish` waits for nothing. The drive stays in its folder and a later `drive save` writes it. Not reproduced.

The same store change as the lock left behind would settle it.
```
