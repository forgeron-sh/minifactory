# MIS-0027 review

Reviewed head: `661a838` on `claude/mis-0027-run-push`. The standard is `mission.md` at that head. Lane `full`.

Review finished 2026-11-25 21:35 UTC.

## Verdict: not valid, needs a human

Two blocking findings. Both come from one cause: `Store::push` holds the store-wide lock for the whole git push, and a drive save needs that lock. Now that `run`'s push runs on its own thread, a save can meet a push from the same session. The fix for finding 1 needs a store change, or a new decision that trades the ten-second wait at the end against DEC-0020's end save. So there is no fix brief. Finding 2 could be fixed inside `touches`.

**Finding 1: the end save fails when a push outlasts ten seconds.** DEC-0020 (decided): "When the session ends, whatever the way (exit, timeout, interrupt), `run` saves each watched drive once more before it writes the session's end." At `661a838`, take an authority whose push takes about 16 s (MIS-0021's ssh transport, `sleep 8; false`, which git runs twice). An agent writes a drive file and exits after 2 s. The heartbeat or creation push is still running, and the end save waits ten seconds for the store lock, then fails:

```
REPRO-A took 12.03s code 3 stderr: minifactory: DRV-0001 not saved by SES-0001: .../.git/minifactory.lock is held by another writer, or was left by one that crashed: remove it if no writer runs
REPRO-A subjects: []
```

At `b7fbd3a` (before the change), the same input gives `REPRO-A subjects: ["DRV-0001: SES-0001 at its end"]`, but `run` takes 65 s. Who produces it: any human whose authority is slow or hangs, which is the input class of the mission's own 60 s test. The file stays in the folder, uncommitted. The reproduction is `notes/review-1/repro.rs`, appended to `tests/cli/run_sessions.rs` in a scratch worktree; the outputs are in `notes/review-1/repro-at-*.txt`. The coder foresaw this as the second notebook candidate of the report, but did not reproduce it.

Why it needs a human: no fix inside `touches` meets both rules. To save, `run` must wait for the push in progress, and that push may never end. Then `run` hangs, which is a Review focus and breaks the 15 s line. The other way is not to save, which breaks DEC-0020. A push that does not hold the lock for the git process, or a lock released on abandon, is a store change. Otherwise a human must decide which rule gives way.

**Finding 2: no drive save while the agent runs while pushes keep the pusher busy.** DEC-0020: "A folder that changed and then stayed unchanged for five seconds is saved." `Recorder::scan` (`crates/minifactory-cli/src/run.rs`, the `push::Pusher::busy` gate) skips the save while a push runs or is requested. Each heartbeat requests a push. With `heartbeat_seconds = 1` (an allowed value, used by every `run` test) and a 6 s push, the pusher is never idle, so no save happens while the agent runs:

```
661a838: REPRO-B ... subjects: ["DRV-0001: SES-0001 at its end"]
b7fbd3a: REPRO-B ... subjects: ["DRV-0001: SES-0001 while running"]
```

The same happens with the default 300 s heartbeat once a push takes longer than the interval. A fix inside `touches` exists: while a save is due, request no heartbeat push, so the pusher drains and the save runs. It is listed for the human deciding finding 1, since both share the cause.

**Chores:** none.

## Commands

At `661a838`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 101, CLI end-to-end 260 passed and 1 ignored, model 236, store 0 and 150, doc tests 0, 1 and 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run`, 5 runs in a row | 76 passed, 1 ignored each run; 39.3, 39.7, 40.1, 39.7, 39.5 s |

## Checklist

P is `crates/minifactory-cli/src/run/push/tests.rs`, E is `crates/minifactory-cli/tests/cli/run_push.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Request never blocks, coalescing, `finish` limit, failure once | P: all five tests; they fail at `dac4320` (5 failed, checked) | yes |
| 6 s push, TERM within 3 s under `--timeout 2` | E `an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push`; old code `TERM after 13.016s` | yes |
| 6 s push, INT during a heartbeat push reaches the agent within 1 s | E `an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once`, with the push count asserted at 2; old code `INT after 5.56s` | yes |
| 60 s push, exit within 15 s, agent's code, end local, one sync warning | E `a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end`; old code `run took 240.07s` | yes |
| Reachable authority gets creation, heartbeats, end last | E `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last`; passes on the old code too, as the line asks no failure | yes |
| Launch failure prints the session's warnings | E `a_launch_failure_prints_the_push_warning_with_it`; old code fails (1 line) | yes |
| `minifactory()` removes `MINIFACTORY_SESSION` | `tests/cli/common.rs` lines 41-48 read at `661a838`; E `the_suite_helper_does_not_pass_an_inherited_session_on`, which fails on the old code | yes |
| Existing `run`, `run_sessions`, `run_questions` tests unchanged and passing | `git diff b7fbd3a 661a838` on `run.rs`, `run_sessions.rs`, `run_questions.rs` tests and `src/run/tests.rs` is empty; all pass | yes, but see findings 1 and 2: no existing test covers a drive save under a slow authority |
| fmt, clippy, tests, five runs | above | yes |
| Report maps each line | report's table | yes |

The checklist holds. The findings break DEC-0020, which the mission lists as decided, not a line of the checklist.

## What I tried to break

- **Timeout and signal during a slow push** (Review focus 1): covered by the two E tests above, which fail on the old code. I found no other path where the loop waits: `Recorder::write` now uses `Store::append` without the lock, and `scan` skips the save while the pusher is busy. That skip is finding 2.
- **Ordering of overlapping pushes** (focus 2): each push sends every ref as it is when it starts, and `finish` requests one more push after the end is written. The E reachable-authority test checks the order from the authority's pre-receive log. I found no reordering.
- **Hang at the end** (focus 3): a 60 s push gives about 10 s at the end. `Pusher::finish` never joins a running thread. The end save's lock wait (up to 10 s) counts against the same deadline, since `end` takes it before the save. Reproduction A, with a drive, took 12 s in all, 2 of them the agent's.
- **Warnings lost** (focus 4): exit, timeout, interrupt and launch failure each print the push warning in the E tests. The `deadline` failure path goes through the same `failed` closure, checked by reading.
- **Drive saves under a slow authority** (DEC-0020, decided): findings 1 and 2.
- **Store lock left by an abandoned push**: the coder reports and reproduced it. It falls under the accepted risk, so it is a note (note 1), not a block.

## Process checks

- Tests before code: `dac4320` (unit tests, empty items) before `835d810`; `56bb3c8` (end-to-end) before `b9134cc`. Both test commits compile alone. `5bc06b7` changes only how the INT test reads the sending time; the one-second assertion is unchanged.
- `touches`: every changed file is in `touches`, besides the mission's own folder. `common.rs` changed in the code commit `b9134cc`, and that is the NB-0089 fix the mission asks for.
- No dependency added: `Cargo.toml` and `Cargo.lock` are unchanged.
- No assertion weakened: the existing test files are unchanged.
- Old-code run: the new E file on `b7fbd3a`, in a worktree with its own target directory. 5 failed, 1 passed (reachable authority), 1 ignored helper.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 review 1, note 1 (report, assumption 1)"
file = "crates/minifactory-store/src/transport.rs"
commit = "661a838"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

When `run` gives up on a push at its end, `.git/minifactory.lock`, taken by `Store::push`, is never removed. Every later writer, `minifactory sync` included, then fails until a human removes the file. The mission's accepted risk says `sync` sends what was not pushed; read literally, that is false for this case. The coder reproduced it, and `run`'s warning now says so. It does not block because it falls under the accepted risk, but the human who accepted that risk should know.

A store push that can be abandoned, or a lock released on exit, in its own mission. The same change would settle finding 1 of this review.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0027 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "661a838"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Recorder::write` now appends heartbeats and the end with `Store::append`, without the store lock, so it never waits for a push. That fits `lock.rs`'s rule, which reserves the lock for writes of several refs and for sends. But `run` is now the only command that writes a record outside a `Writer`. A later rule that every write takes the lock would undo the fix for NB-0083 without a test failing on it.

If the convention should last, a decision on which writes need the lock; small.
```

## Notebook upkeep

- NB-0083: `fixed` by `b9134cc` (shown by the two E timing tests), but the merge waits on findings 1 and 2.
- NB-0089: `fixed` by `b9134cc`.
- NB-0092: `fixed` by `b9134cc`.
- NB-0086: stays `open`, as the mission says. The window shrank to the store write, since the creation push no longer runs before the handlers.
- NB-0065, NB-0091, NB-0093, NB-0095: untouched by this mission, still `open`.
