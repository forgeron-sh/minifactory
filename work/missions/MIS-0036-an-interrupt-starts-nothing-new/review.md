# MIS-0036 review 1

- **Reviewed head:** `6b377f0` (branch `claude/mis-0036-signals`), lane `full`.
- **Verdict:** `not valid, needs a human`.
- **Blocking findings:**
  1. One Ctrl-C on `minifactory orchestrate` in a terminal now kills the coder's `run` during its closing writes, and the session's end record is lost (11 of 20 runs; 0 of 20 before the mission). The fix needs `run.rs`, outside `touches`, or a new choice on how the orchestrator relays signals. Details below.
  2. `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` is flaky: it failed in my `cargo test --workspace` run, and 10 times in 270 under the stress driver. The code is right; the test does not allow a helper that is late. This fix fits inside `touches`, but it waits for the human's answer on finding 1, so there is no fix brief for this round.
- **Chores:** none.

## Commands at `6b377f0`

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 101: cli unit 169 passed; cli end-to-end 349 passed, **1 failed** (`orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted`, line 315: `INT as the coder ends: MIS-0001  held (the coder ended without moving the mission)`), 1 ignored. Later binaries did not run after the failure. |
| `cargo test -p minifactory-cli --test cli -- orchestrate merge checks`, five times in a row, run alone | 60 passed each time; 11 s, 13 s, 12 s, 12 s, 13 s |

## Finding 1: a single Ctrl-C loses the coder session's end record

**What happens.** `orchestrate` spawns `run` with no deadline, so `run` shares the orchestrator's process group, which is the terminal's foreground group. On Ctrl-C the terminal sends INT to the orchestrator, `run` and the agent together. The orchestrator now relays every signal it catches to `run` as TERM (`Relay { all: true }`, `orchestrate.rs`, `Live::launch`). An agent that dies of the INT at once ends `run`'s wait. If the relayed TERM arrives after that, `run` no longer holds a `Listener`. The conditional default action that `session.rs` now installs then ends `run` by TERM, in the middle of `Recorder::end` (the end save, the push wait of up to `LAST_PUSH`, the `Ended` record, the last push). Before the mission, signal-hook's leftover handler swallowed that TERM and `run` finished its writes.

**Reproduction** (scratch test `orchestrate::review_ctrl_c_end_record`, in `notes/reviews/round-1/stress.patch`). `orchestrate MIS-0001` runs in its own process group with `AGENT_CODER=sleep`. The test waits for the coder's start, waits 300 ms more, then runs `kill -INT -- -<group>`, as a terminal does. Repeated 20 times:

```
6b377f0: REPRO missing end records: 11/20; codes [1, 1, ...]
         stdout="coder SES-0001 has no end recorded | stopped: interrupted; next: minifactory orchestrate MIS-0001"
243b0c7: REPRO missing end records: 0/20
```

**Blocking tests.**
- *Category.* It loses data on normal use: the session's end record (DEC-0016). With drives, the end save is lost too (DEC-0020): `Recorder::end` saves before it writes the end, in the same window, and the push wait makes the window longer. That part is deduced from reading, not reproduced; the fixture has no drive. It also makes false the line "`run` and `checks` behave as before" and the Scope's "Any change to what a session records" (out of scope). A `run` killed by TERM prints no summary and exits by signal, where it used to print its status and exit 130.
- *Evidence.* The reproduction above, at the reviewed commit and at the commit before the mission.
- *Realistic actor.* A human presses Ctrl-C once on `minifactory orchestrate` in a terminal, with an agent that stops on INT without delay. The committed `hang` fixture sleeps 1 s in its trap, which hides the race.
- *In scope.* The mission introduced it: the restored default action (milestone 1) together with the relay to a session that has no group of its own (milestone 2).

**Why this needs a human.** The two causes are lines of the mission's checklist: the disposition is restored on return, and a signal sent to the orchestrator alone reaches the session. The orchestrator cannot tell a terminal's INT, which `run` already got, from a `kill` aimed at its own pid. A group `kill` is `SI_USER` for every member, so the signal's origin does not separate the two cases either. Neither `session.rs` nor `orchestrate.rs` can close the window alone. The options I see:
- (a) Add `crates/minifactory-cli/src/run.rs` to `touches` and have `run` hold a `session::Watch` from before its spawn to its exit, as the coder proposes (report, "Stops"). `run` then keeps today's behaviour: a signal during its closing writes is swallowed and the writes finish.
- (b) Accept the risk: one Ctrl-C can leave the coder's session with no end record. A later `run` then records that session as lost.
- (c) Choose another relay rule (for example, relay only when the orchestrator was signalled alone), which DEC-0026 does not settle today.

With (a), a fix brief can carry this finding and finding 2 in one round.

## Finding 2: the new queue interrupt test is flaky

The helper sends the signal once the coder's `run` is gone. Under load, the orchestrator can write the hold, print `carrying MIS-0002` and start MIS-0002's steps before the signal arrives. The run then ends `MIS-0001  held (...)` and `MIS-0002  interrupted`, with no coder for MIS-0002. That is correct under DEC-0026: the hold was written before the signal, and nothing started after it. The test, though, requires `held, then interrupted` and `not reached (interrupted)`. Observed in the workspace run above, and 10 of 270 times under the driver (see below), for example:

```
RQ INT FAIL[held but line "MIS-0001  held (the coder ended without moving the mission)"] :: carrying MIS-0001 | coder SES-0001 exited 0 | carrying MIS-0002 | MIS-0001  held (the coder ended without moving the mission) | MIS-0002  interrupted
```

It makes false the checklist line "the `orchestrate`, `merge` and `checks` end-to-end tests pass five times in a row", for a normal run under load (CI). The test file is in `touches`. A fix would accept the late case, as `a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing` does: when MIS-0001 is plainly `held`, MIS-0002 may be `interrupted` but gets no coder, and stays `ready` and not held.

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| Disposition restored after `spawn_and_wait` | `session::tests::children::a_second_interrupt_ends_a_caller_that_has_waited_for_two_sessions`. It covers the normal end; error and timeout go through the same `Listener` drop. | yes; fails at `2d01f02` |
| Signal after the last poll gives `Interrupted` | `...::a_signal_caught_after_the_last_poll_gives_interrupted` | yes; fails at `2d01f02` |
| Pre-raised signal reaches the child | `...::a_signal_raised_before_the_spawn_reaches_the_child` | yes; fails at `2d01f02` |
| `run` and `checks` behave as before | existing tests unchanged and passing | **no**: finding 1 |
| INT to `orchestrate`'s pid alone reaches the session, nothing after | `orchestrate::a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after` | yes; times out and fails at `243b0c7` with the new tests |
| No hold once the watch is raised | `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted`; the code check is `carry`'s `Disposition::Hold if watch.raised()` | code yes; test flaky (finding 2); fails at `243b0c7` |
| Merge interrupted before the move: base unchanged, "interrupted", next `minifactory merge` | `merge::an_interrupt_that_comes_with_a_check_stops_the_next_check_and_the_move` and `..._with_the_last_check_leaves_the_base_unchanged` (fail at `243b0c7`); `an_interrupt_during_a_check_...` (passes there, a guard); `merge::tests` | yes |
| Move under way finishes, "merged, then interrupted", exit 1 | `merge::tests::an_interrupt_once_the_move_has_started_lets_it_finish_and_is_reported_after` | yes; fails at `daca92d` |
| Existing tests, assertions unchanged | one fixture line (the `hang` trap) changed, no assertion | yes |
| fmt, clippy, tests, five runs | above | **no**: one failure in the workspace run (finding 2) |
| Report maps each line | `report.md` table | yes |

## Tests against the code before the change

Separate worktrees and build directory under the scratchpad.
- At `2d01f02` (milestone 1 tests on the old code), all three `session::tests::children` tests fail.
- At `daca92d` (milestone 2 tests, milestone 1 code), the four `merge::tests` and the `checks::tests` stop test fail. The merge end-to-end tests already pass there, because the last-poll read of milestone 1 suffices.
- At `243b0c7` with the end-to-end test files of `daca92d`, these four fail: `an_interrupt_that_comes_with_a_check_...`, `..._with_the_last_check_...`, the queue test and the pid-alone test (300 s timeout). `an_interrupt_during_a_check_...` passes there.
- Each tests commit compiles alone.

## What I tried to break

The stress method of MIS-0032 round 4: the test binary is started by `drive.py` (in `notes/reviews/round-1/`), which resets INT, TERM, HUP and QUIT to default, with 6 copies in parallel. The scratch tests are in `stress.patch` and the raw lines in `stress.txt`.

- **Queue** (`review_queue_stress`: the body of the new queue test, INT/TERM/HUP × 15 × 6 copies, 270 runs; it also checks that every session has an end). 260 OK: 131 nothing held, 129 `held, then interrupted`. 10 failures, all of finding 2's kind. No second coder and no session without an end in any run.
- **Merge** (`review_merge_stress`: the three new merge cases × 10 × 6 copies, 180 runs). 180 OK: exit non-zero and not by signal, "interrupted", next `minifactory merge MIS-0001`, base unchanged, temporary worktree kept, no later check run.
- **Single mission** (MIS-0032's `review4_stress` unchanged, 270 runs). 270 OK: no `run` forked after the kill, no merge, base unchanged.
- **Ctrl-C on `orchestrate` with an agent that dies at once.** Finding 1.

**Bypass (full lane, step 4).** `minifactory checks` holds no `Watch`. A signal between two of its checks now ends it by the default action, where the old code swallowed the signal and started the next check. That fits DEC-0026's "no new step starts", but the command now dies by signal with no summary. This is a note, not reproduced.

## Process checks

- Tests committed before code: `2d01f02` before `a7ac07d`; `daca92d` before `8edca45`.
- Every changed file is inside `touches`, apart from the mission's own notes and report.
- No dependency was added (no `Cargo.toml` or `Cargo.lock` change).
- No assertion was removed; the only removed test line is the `hang` trap of the fixture.
- Code rules: no `unwrap`, `panic`, `let _ =`, `#[allow]` or `unsafe` outside tests in the diff; the new matches on `Verdict` and `Fate` are exhaustive.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0036 review 1, finding 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "6b377f0"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

One Ctrl-C on `minifactory orchestrate` in a terminal kills the coder's `run` with the TERM that the orchestrator relays, once the agent has died of the INT and `run`'s wait has returned. `Recorder::end` is cut, so the session has no end record (and, with drives, no end save). Scratch test `review_ctrl_c_end_record`: 11 of 20 runs at `6b377f0`, 0 of 20 at `243b0c7`.

A `session::Watch` held by `run` from before its spawn to its exit, in `run.rs`: small, once `run.rs` is in a mission's touches.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0036 review 1, finding 2"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "6b377f0"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` fails when the helper's signal lands after the hold is written and MIS-0002 has started: the output (`held`, then `MIS-0002  interrupted`) is correct, but the test requires `held, then interrupted` and `not reached`. 10 of 270 under the driver, and once in a plain `cargo test --workspace`.

Accept the late case in the test, as the single-mission test does. A few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0036 review 1, bypass check"
file = "crates/minifactory-cli/src/checks.rs"
commit = "6b377f0"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`minifactory checks` holds no `Watch`. Since `spawn_and_wait` restores the default action, a signal between two checks ends the command by signal, with no summary of the checks already run, where it used to be swallowed and the next check started. No new step starts, as DEC-0026 wants, but the output is lost.

A `Watch` in the `checks` command and a stop passed to `run_all`, as `merge` does: small, inside `checks.rs`.
```

The coder's two candidates stand: `run` should hold a `Watch` across its final writes (the same as the first note above), and `Fate` should carry "then interrupted" itself (`queue.rs`).

## Notebook upkeep

These are proposals; the verdict is not valid, so nothing is settled yet.
- NB-0100 (last poll): `fixed` by `a7ac07d`, once the mission is valid.
- NB-0116 (signals left ignored): `fixed` by `a7ac07d`, once the mission is valid. Finding 1 is the cost of this fix for `run`.
- NB-0122 (signal before the fork): `fixed` by `a7ac07d` and `8edca45`.
- NB-0120 (interrupt during the merge): `fixed` by `8edca45`.
- NB-0128 (hold after a signal): `fixed` by `8edca45`.
- NB-0119: stays open for the lane; its pid-only signal part is `fixed` by `8edca45`.
