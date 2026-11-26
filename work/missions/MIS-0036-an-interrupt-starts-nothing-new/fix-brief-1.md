# MIS-0036 fix brief 1

Mission MIS-0036, reviewed commit `6b377f0`, round 1 of 3. Review 1 is `not valid, needs a human`, with two findings. The supervisor, on the human's delegation, ruled for option (a) of finding 1, under DEC-0026: a write under way finishes. `run.rs` joins `touches` for this round.

Items in working order: 1.1, 1.2, 1.3.

Keep every existing assertion.

### Item 1.1: `run` finishes its closing writes whatever signal comes

- **Blocks because:** review 1, finding 1. One Ctrl-C on `orchestrate` loses the coder session's end record in 11 of 20 runs at `6b377f0`, and 0 of 20 at `243b0c7` (DEC-0016). The end save of DEC-0020 lies in the same window.
- **Evidence:** `orchestrate::review_ctrl_c_end_record` in `notes/reviews/round-1/stress.patch`.
- **Expected:**
  - `run` holds a `session::Watch` (exists) from before its spawn until it exits. A signal that arrives after the session ended, during the end save, the last push wait, the `Ended` record or the last push, is caught, not lethal.
  - `run` finishes those writes, prints its summary and exits with the code it would have had. It is 130 when the session itself was interrupted.
  - A signal caught only during the closing writes changes neither the session's ending nor the exit code. That is DEC-0026: a write under way finishes.
  - The watch also covers the time between the session's creation and the spawn: a signal there makes `run` record the session's end as `interrupted` and launch nothing.
- **Scope:** `crates/minifactory-cli/src/run.rs` and `run/tests.rs`, `tests/cli/run.rs`, `tests/cli/orchestrate.rs`.
- **Proof of done, tests first, each failing at `6b377f0`:**
  - The review's reproduction as a committed test: `orchestrate` in its own group, an agent that dies of INT at once, `kill -INT -- -<group>` after its start, 20 times. Every coder session has its end recorded.
  - A `run` end-to-end test with a drive and a slow authority (MIS-0027's setup). A TERM sent to `run` after its agent exits, during the last push wait, still leaves the end save and the `Ended` record.
  - The reviewer re-runs the stress driver on the queue, the merge and the single mission.

### Item 1.2: `checks` ends an interrupted run with its summary

- **Blocks because:** review 1, bypass note. `minifactory checks` holds no watch. A signal between two checks now ends it by the default action, with no summary and an exit by signal. DEC-0026 says no new step starts. It does not say the command dies silently.
- **Expected:** `checks` holds a `session::Watch` for its whole run. A signal between two checks starts no later check, and the run prints the results so far with `interrupted` for the run and exit 130.
- **Scope:** `crates/minifactory-cli/src/checks.rs` and its tests, `tests/cli/checks.rs`.
- **Proof of done:** an end-to-end test with two checks, where the first sleeps and an INT is sent to `checks` just after the first ends. The second does not start, the output names `interrupted`, and the exit code is 130. It fails at `6b377f0`.

### Item 1.3: the queue's interrupt test allows a late signal

- **Blocks because:** review 1, finding 2. `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` fails 10 times in 270 under stress. The code is right; the test does not allow for a hold already written before the signal.
- **Expected:** the test accepts both outcomes DEC-0026 allows, and nothing else:
  - nothing held;
  - `held, then interrupted`.
  In both, MIS-0002 never starts.
- **Scope:** `tests/cli/orchestrate_queue.rs`.
- **Proof of done:** under the stress driver, 270 runs with 0 failures. The reviewer checks it.

**Non-goals:**
- Telling a terminal's INT from a pid-only `kill`, which review 1 shows cannot be done from the signal.
- The lane of NB-0119.

**Depends on:** nothing.
