# MIS-0021 review

Reviewed head: `dae99e1` on `claude/mis-0021-run-sessions`. The standard is `mission.md` at that head. Lane `full`.

Review started 2026-11-25 18:33 UTC, finished 18:45 UTC.

## Verdict: not valid

One blocking finding; fix brief in `fix-brief-1.md`. No chore.

**Finding 1. A slow push to the authority counts against the agent's `--timeout` and turns an agent that exited into `timed out`.** `run` computes the deadline before `Recorder::start`, so the push after the session's creation spends the agent's time (`crates/minifactory-cli/src/run.rs:661-662`). In `wait_until`, `tick` runs between `try_wait` and the deadline check (`crates/minifactory-cli/src/session.rs:129-134`), so an agent that exits during a heartbeat push is judged timed out without a second `try_wait`. Both point to one cause: time spent recording is charged to the agent.

- Line made false: "with an unreachable authority, the agent runs to its end, `run` returns its code" (checklist). The Objective also says "a failed push never stops the agent", and the Review focus names "A failed push (no authority reachable) stopping or failing the agent".
- Evidence at `dae99e1`: the reproduction script `notes/review-1/slow_authority.sh` (`slow_authority.sh <binary> <delay> run MIS-0001 coder --lane full --timeout N`) sets up a ready mission, `heartbeat_seconds = 1` and an ssh authority `origin` whose transport waits N seconds and then fails (`core.sshCommand = "sleep N; false"`). The agent prints, sleeps, prints `agent done` and exits 5.
  ```
  push 4 s, --timeout 6, agent of 2 s:
    agent started session=SES-0001
    agent done
    minifactory: cannot push SES-0001 to origin: ...
    minifactory: MIS-0001 coder session stopped: it timed out after 6 seconds, ...
    exit=124 elapsed=24s
    SES-0001  ended ... timed out
  push 3 s, --timeout 2, agent that exits at once:
    exit=124 elapsed=18s   SES-0001 ... timed out
  control, push failing at once, --timeout 6:   exit=5 elapsed=2s  ... exited 5
  same as the first case on the binary before milestone 2 (82bd023): exit=5 elapsed=2s
  ```
  The `--timeout` is also enforced 18 s late in the first case.
- Actor: a human runs `minifactory run … --timeout N` on a machine where the authority is an ssh remote that does not answer, for example a laptop offline or a host behind a firewall that drops packets. ssh then waits for its connect timeout before it fails. This is normal use. The `sleep` in `core.sshCommand` stands in for that wait.
- In scope: introduced by this mission; the fix fits in `run.rs` and `session.rs`.

## Commands

At `dae99e1`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 81, CLI end-to-end 203, model 211, store 140, doc tests 0, 1 and 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run`, 5 runs in a row | 5 × 48 passed; 10, 10, 10, 9 and 10 s |
| New tests on the old code, own worktree and build directory | e2e at `82bd023`: 8 of 9 fail, `a_dry_run_writes_no_session` passes (it guards existing behaviour, as the report says); unit at `23977ea`: 9 of 9 new fail, 25 existing pass |

## Checklist

U is `crates/minifactory-cli/src/run/tests.rs`, E is `crates/minifactory-cli/tests/cli/run_sessions.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Launch decision, `heartbeat_seconds`, due times, endings: pure, unit tests fail first | U `a_running_session_of_the_role_refuses_the_launch`, `a_role_with_no_running_session_may_launch`, `stale_sessions_are_recorded_lost_and_do_not_block`, `a_running_session_refuses_even_beside_a_stale_one`, `heartbeat_seconds_is_read_with_its_default`, `a_heartbeat_seconds_that_is_not_a_positive_integer_is_named`, `a_heartbeat_is_due_once_the_interval_has_passed`, `each_way_run_ends_gives_its_ending`; all fail at `23977ea` | yes |
| One session before the agent, `MINIFACTORY_SESSION`, ends with the code | E `a_run_records_one_session_that_ends_with_the_agents_code` (the agent reads the ref and the variable) | yes |
| ≥ 2 heartbeats for 3 s at interval 1 | E `an_agent_of_three_seconds_leaves_at_least_two_heartbeats` | yes |
| Timeout ends `timed out`; failed spawn ends it | E `a_timeout_ends_the_session_timed_out`, `a_launch_that_fails_still_ends_the_session` | yes |
| Second run refused, one line, nothing launched or written; fails first | E `a_second_run_while_one_runs_is_refused_and_writes_nothing` (counter ref compared, mark absent); fails at `82bd023` | yes |
| Stale recorded `lost`, run launches | E `a_stale_session_is_recorded_lost_and_the_run_launches` | yes |
| Authority reached; unreachable: agent runs to its end, `run` returns its code, one warning | E `with_an_authority_the_session_reaches_it`, `an_unreachable_authority_warns_once_and_the_agent_runs_to_its_end` | **no**: the test's authority is a missing path that fails at once; an authority that fails slowly makes `run` return 124 (finding 1) |
| `--dry-run` writes no session | E `a_dry_run_writes_no_session` | yes |
| Existing `run` tests unchanged | full suite passes; `tests/cli/run.rs` changes are setup only (fake agent gains three opt-in variables, items become `pub(crate)`); U `a_config_reads_the_command_and_the_prompt` gains the new field in its literal, nothing removed | yes |
| fmt, clippy, tests, code rules; `run` e2e 5 times | commands above; new non-test code has no `unwrap(`, `panic!`, `let _ =`, `_ =>` or `#[allow]`; the matches on `Launch`, `SessionState`, `Ended`, `SessionEvent` are exhaustive | yes |
| Report maps each line | `report.md`, "Checklist, line by line" | yes |

## What I tried to break

- **Second run while one runs (Review focus 1).** Two `run` of the coder started at the same instant on one clone, three times: each time one launched SES-0001 and the other was refused with one line naming SES-0001, and only one session existed. Held. The background-run case is covered by E.
- **A session left `running` (Review focus 2).** Agent exit, timeout, forwarded TERM and a missing program each end the session (E tests, plus the reproductions above, which end `timed out`, never `running`). A failure in `wait_until` or `forward` returns `Err` and the end is written. Not tried: an interrupt that arrives after the session is created but before `spawn_and_wait` installs its handlers kills `run` with the default action, so the session stays `running` until it goes stale (note 4, read only).
- **A failed push (Review focus 3).** A push that fails at once: held (exit 5, one warning). A push that fails after a few seconds: broken, see finding 1.
- **Public API bypass (full lane, step 4).** `Recorder` is private; the launch decision runs under the store lock taken by `crate::write::writer`. A session written by another path (`Store::append`) is outside DEC-0016's scope for this mission. Nothing found.

## Process checks

- Tests before code: `23977ea` → `e96fe8a`, `82bd023` → `731ca7c`. Both tests commits compile alone, and their new tests run red.
- Every touched file is in `touches` or in the mission folder. `Cargo.lock` is unchanged: rustix's `system` feature adds no package. The feature's reason is in `Cargo.toml`.
- No assertion weakened.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0021 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "dae99e1"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The heartbeat push runs in `forward`, the closure that also passes INT, TERM and HUP on to the agent. While a push to a slow authority is running, a signal `run` caught is passed on only after the push returns, so Ctrl-C reaches the agent seconds late. Finding 1 covers the timeout; this covers the forwarding. A fix that takes the push off the poll loop settles both.

Small, in `run.rs` or `session.rs`; possibly settled by fix round 1.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0021 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "dae99e1"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run` pushes with `Store::push`, which sends every ref under `refs/minifactory/` in one atomic push. A heartbeat therefore also publishes any unsynced local work, and when any other Minifactory ref has diverged from the authority, every session push is refused and warns, although the session ref alone could have moved. The coder's report names this too.

A store push for one ref, or a decision that run's push is a full push; a small store mission.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0021 review 1, note 3"
file = "crates/minifactory-model/src/session.rs"
commit = "dae99e1"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The model's `Ending` has no case for an agent that never launched, so `run` records a spawn failure as `Exited { code: 1 }` (`run.rs`, `LAUNCH_FAILED`). A reader cannot tell a missing program from an agent that exited 1. The coder's report names this too.

A model variant and its arms; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0021 review 1, note 4"
file = "crates/minifactory-cli/src/run.rs"
commit = "dae99e1"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Recorder::start` creates the session and pushes it before `spawn_and_wait` installs its signal handlers. An INT, TERM or HUP in that window (as long as the push, with a slow authority) kills `run` with the default action, and the session stays `running` until it goes stale, after three intervals. DEC-0016's stale rule then recovers it.

Catch the signals before the session is created; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0021 review 1, note 5"
file = "crates/minifactory-cli/src/session.rs"
commit = "dae99e1"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The Windows branch of `spawn_and_wait` (with `tick`) and of `host()` (`COMPUTERNAME`) was compiled neither by the coder nor by this review: there is no Windows target here.

A Windows CI job, or a cross `cargo check`.
```

## Notebook upkeep

- NB-0051 (two runs of one role both launch): propose `fixed` by `731ca7c`; a second `run` of a role is refused while the first runs (E `a_second_run_while_one_runs_is_refused_and_writes_nothing`, and my simultaneous runs).
- NB-0080 (the model accepts `Lost` while a session runs): stays `open`. `run` records `Lost` only for a `stale` session, and the model side is unchanged.
- NB-0078 (the host is free text printed raw): stays `open`. `run` now writes the host from `uname`, trimmed but not checked for control characters. Only someone who controls the machine's name can set it.
