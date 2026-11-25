# MIS-0021 review 2

Reviewed head: `c73ba4e` on `claude/mis-0021-run-sessions`, after fix round 1. The standard is `fix-brief-1.md` and the fix diff `f21f797..c73ba4e`. Lane `full`.

Review started 2026-11-25 19:05 UTC, finished 19:15 UTC.

## Verdict: valid

No blocking finding. No chore.

| Item | Verdict |
| --- | --- |
| 1.1 Do not charge the time spent recording the session to the agent | fixed |

## Commands

At `c73ba4e`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 81, CLI end-to-end 207, model 211, store 140, doc tests 0, 1 and 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run_sessions`, five times | 13 passed, 0 failed, each run (22.4 to 22.5 s) |
| The four new tests on the code of `108aff2` (tests commit, code = `dae99e1`) | 3 failed (`a_slow_creation_push_…`, `an_agent_that_exits_during_a_heartbeat_push_…`, `an_agent_that_exits_while_the_store_lock_is_held_…`), 1 passed (`a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent`) |

## Item 1.1: proof of done

| Proof | Test (`tests/cli/run_sessions.rs`) | Red at `108aff2` | Green at `c73ba4e` |
| --- | --- | --- | --- |
| 1. Creation push, `--timeout 2`, agent exits 5 at once: exit 5, `Exited { code: 5 }`, one warning line | `a_slow_creation_push_does_not_time_out_an_agent_that_exits` | yes | yes |
| 2. Heartbeat push, `--timeout 4`, agent of 1.5 s exits 5 during the push | `an_agent_that_exits_during_a_heartbeat_push_ends_exited` (also asserts ≥ 1 heartbeat) | yes | yes |
| 3. Store lock held about 3 s by `Store::writer`, no authority, `--timeout 2`, agent of 1.5 s | `an_agent_that_exits_while_the_store_lock_is_held_ends_exited` | yes | yes |
| 4. Slow authority, hanging agent, `--timeout 2`: 124, `timed out` | `a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent` | no, and it cannot be: the old code over-enforced the timeout. The brief asked it as a guard; the fixer says so | yes |

Reproduction script `notes/review-1/slow_authority.sh` with the binary of `c73ba4e`:

```
push 4 s, --timeout 6, agent of 2 s:   exit=5 elapsed=25s   SES-0001 ... exited 5   (one warning line)
push 3 s, --timeout 2, agent of 0 s:   exit=5 elapsed=12s   SES-0001 ... exited 5
```

Before the fix, both gave `exit=124`, `timed out` (review 1).

## Fix diff

- `run.rs`: the deadline is checked before the session is recorded (the clock refusal still records nothing), then taken again after `Recorder::start`, right before the spawn. If the second computation fails, the session is ended before the error returns. `Recorder::start` resets the heartbeat clock after the creation push.
- `session.rs`, `wait_until`: once the deadline has passed after `tick`, it returns `child.try_wait()` instead of `None`, so an agent that ended during the tick is reported exited. Shared by the Unix and non-Unix `imp`.
- `tests/cli/run.rs`: the fake agent gains `AGENT_PAUSE`, opt-in. No assertion changed.

## What I tried to break

- **The timeout disabled by the fix.** Slow authority (3 s), an agent that sleeps 30 s, `--timeout 2`: `exit=124`, `timed out`, children stopped. Held. `run` took 20 s in all: each heartbeat push holds the poll loop for 3 s, so the deadline is judged only after the push in progress. This is the synchronous push, not the fix diff; see note 1.
- **An agent that outlives its timeout during a tick.** Slow authority, agent of 3 s, `--timeout 3`: `exit=124`, `timed out`. Correct: the agent was still running when the deadline was judged.
- **The second deadline's error path** (`run.rs`, after `Recorder::start`). It can fail only if `Instant::now() + timeout` overflows a moment after the same sum succeeded; not reachable in practice, and it ends the session before returning. Nothing to try.

## Process checks

Commits since the reviewed head `dae99e1`:

- `f21f797` MIS-0021 review 1: not valid, fix brief 1
- `108aff2` MIS-0021 fix round 1 tests: recording time is not charged to the agent's timeout
- `640bafa` MIS-0021 fix round 1: the deadline starts at the spawn, and the session is checked again after a tick
- `c73ba4e` MIS-0021 fix round 1: fix-round-1.md and notes

- Tests before code: `108aff2` before `640bafa`; three of its four tests run red on the old code (above).
- Touched files: `run.rs`, `session.rs`, `tests/cli/run.rs`, `tests/cli/run_sessions.rs`, all in item 1.1's scope, plus the mission folder.
- No dependency added, `Cargo.lock` unchanged. No existing assertion removed or weakened: the test diffs are additions only.
- The non-Unix path is not compiled here, as before (review 1, note 5).

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0021 review 2, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "c73ba4e"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Pushes to the authority are synchronous on the poll loop. With an authority that takes seconds to fail, `run` outlasts its agent by each push (`slow_authority.sh` at `c73ba4e`, push 4 s, agent of 2 s: 25 s), and a hanging agent is stopped late: push 3 s, `--timeout 2`, agent of 30 s gave `exit=124 elapsed=20s`, the deadline judged only after the heartbeat push in progress. The agent is no longer charged for recording, which was fix item 1.1, but the timeout is enforced only after the push in progress. The fixer names this too. It is the same cause as review 1, note 1 (signals forwarded late).

Push from a background thread, or bound the push with a timeout; small, in `run.rs`, and it would settle review 1, note 1.
```

## Notebook upkeep

- Review 1, note 1 (signal forwarded late during a push): stays `open`; fix round 1 left pushes synchronous.
- Review 1, note 4 (a signal before the handlers are installed): stays `open`; unchanged by the fix.
- Review 1, notes 2, 3 and 5, NB-0078, NB-0080: untouched by the fix diff, no change.
- NB-0051: `fixed` by `731ca7c`, as proposed in review 1.
