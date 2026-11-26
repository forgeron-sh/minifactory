+++
id = "MIS-0027"
title = "run: pushes to the authority leave the poll loop, so a slow authority delays neither the timeout nor a signal"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0016", "DEC-0020"]
context = ["CLAUDE.md", "work/notebook/NB-0083-pushes-on-the-poll-loop-delay-the-timeout-and-signals.md", "work/notebook/NB-0092-a-launch-failure-drops-run-s-warnings.md", "work/notebook/NB-0089-the-test-helper-keeps-minifactory-session.md", "work/missions/MIS-0021-run-writes-sessions/review-2.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs"]
touches = ["crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/src/run/push.rs", "crates/minifactory-cli/src/run/push/tests.rs", "crates/minifactory-cli/tests/cli/run_push.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/tests/store/sync.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs"]
drives = []
+++

## Objective

`run` pushes to the authority on its poll loop. These are the pushes after the session's creation, after each heartbeat and after each drive save: MIS-0021, MIS-0024. With an authority that takes seconds to answer, each push holds the loop, which has two effects (NB-0083, reproduced in MIS-0021's review 2):
- the timeout is judged only after the push in progress, so a hanging agent is stopped late;
- a signal `run` caught reaches the agent only after the push returns.

After this mission:
- every push runs off the poll loop, so the loop goes on checking the agent, the deadline and the signals at its usual pace while a push is in progress;
- at the end, `run` waits for the last push for at most ten seconds, then exits with a warning that `minifactory sync` sends what was not pushed.

Two small faults on the same path are settled with it:
- the warnings dropped when the launch fails after the session was created (NB-0092);
- `MINIFACTORY_SESSION` inherited by the end-to-end tests (NB-0089).

## Scope

**Out of scope.**
- What a push sends: it stays `Store::push`, every Minifactory ref in one atomic push (NB-0084, a store question, a later mission).
- Signals arriving before the handlers are installed (NB-0086): the creation push no longer holds `run` before the handlers, which shrinks the window to the store write, but the order of creation and handlers is unchanged; NB-0086 stays open.
- Showing warnings while the session runs (NB-0095).
- Any change to when a heartbeat or a drive save is due: MIS-0021 and MIS-0024.

**Accepted risks.**
- When the final wait ends, a push still in progress is abandoned when `run` exits. The git process it started may finish or fail on its own. Everything is recorded locally, and `minifactory sync` sends it.
- A push requested while another runs is coalesced into one push after it. Each push sends every ref as it is at that moment, so no record is lost; there are only fewer pushes.

**Review focus.**
- The timeout and a forwarded signal while a push to a slow authority is in progress (milestone 2).
- A record pushed in the wrong order, or never pushed, when pushes overlap. The case that matters is the session's end reaching the authority after an earlier heartbeat push (milestones 1 and 2).
- `run` hanging at the end on an authority that does not answer (milestone 2).
- A warning lost on any of the ways `run` ends: exit, timeout, interrupt, launch failure (milestone 2).

## Milestones

1. **A pusher off the loop, tests first.** A new module `crates/minifactory-cli/src/run/push.rs`, declared in `run.rs` (exists), runs pushes on a thread of its own. Its interface has four operations:
   - **request a push**: never blocks the caller;
   - **at most one push at a time**: a request made while a push runs gives exactly one more push after it, however many requests came in;
   - **report failures**: each failed push is reported once to the caller, as a warning, the next time the caller asks;
   - **finish**: requests a last push, waits for every requested push up to a limit, and reports whether all of them completed.

   The thread works on a store handle it can use from its own thread (the coder chooses how, and names it in the report). Unit tests in `crates/minifactory-cli/src/run/push/tests.rs`, written first, use a fake push that sleeps and counts. They cover:
   - a request returns at once while a push sleeps;
   - five requests during one push give exactly one more push;
   - `finish` waits for a push in progress and the last one;
   - `finish` with a push that sleeps past the limit returns at the limit and reports it incomplete;
   - a failed push is reported once.

   Leaves the wiring to milestone 2.

2. **run pushes through it, end to end, tests first.** In `run.rs` (exists), every push `run` makes goes through the pusher: after the session's creation, after a heartbeat, after a drive save, and at the end. The pushes after a heartbeat and after a drive save are those of `Recorder`, which exists.
   - At the end, after the session's end is written, `run` calls `finish` with a limit of ten seconds. If it is incomplete, `run` prints one warning: what was not pushed, and that `minifactory sync` sends it.
   - The poll loop never waits for a push.
   - When the spawn fails after the session was created, the launch failure is printed with the session's warnings, which today are dropped (NB-0092).
   - In `tests/cli/common.rs` (exists), `minifactory()` removes `MINIFACTORY_SESSION` from the binary's environment as it removes `MINIFACTORY_ROLE` (NB-0089).

   End-to-end tests in a new file `tests/cli/run_push.rs`, written first. They use an ssh authority whose transport sleeps and then fails, as `notes/review-1/slow_authority.sh` of MIS-0021 does, and `heartbeat_seconds = 1`:
   - with a push that sleeps 6 s, an agent that hangs under `--timeout 2` receives TERM within 3 s of its start; its trap writes the time;
   - with a push that sleeps 6 s, an INT sent to `run` 1.5 s after the start, while a heartbeat push is in progress, reaches the agent within 1 s; the agent's trap writes the time;
   - with a push that sleeps 60 s, an agent that exits at once gives a `run` that exits within 15 s, with the agent's code, the session ended in the local store, and one warning naming `minifactory sync`;
   - with a reachable authority, the session's creation, heartbeats and end all reach it, and the last record on the authority is the end;
   - a launch failure (a command that does not exist) prints the launch failure and, when a push failed, its warning.

   The existing tests of `run`, `run_sessions` and `run_questions` keep their assertions.

## Checklist

- [ ] A push request never blocks the caller, overlapping requests give exactly one more push, `finish` waits for the pushes up to its limit and reports an incomplete wait, and a failed push is reported once, shown by unit tests in `run/push/tests.rs` that fail before the code.
- [ ] With an authority whose push takes 6 s, an agent hanging under `--timeout 2` receives TERM within 3 s of its start, shown by an end-to-end test that fails before the change.
- [ ] With an authority whose push takes 6 s, an INT sent to `run` during a heartbeat push reaches the agent within 1 s, shown by an end-to-end test that fails before the change.
- [ ] With an authority whose push takes 60 s, `run` exits within 15 s with the agent's code, the session's end recorded locally, and one warning naming `minifactory sync`, shown by an end-to-end test that fails before the change.
- [ ] With a reachable authority, the session's creation, heartbeats and end reach it, and the end is its last record there, shown by an end-to-end test.
- [ ] When the launch fails after the session was created, the session's warnings are printed with the launch failure, shown by an end-to-end test that fails before the change.
- [ ] The end-to-end tests do not see an inherited `MINIFACTORY_SESSION`: `minifactory()` removes it, shown by reading `tests/cli/common.rs` at the reviewed head and by a test that runs the suite helper with the variable set.
- [ ] Preserved behaviour: the existing tests of `run`, `run_sessions`, `run_questions`, drive saves and heartbeats pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `run` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- NB-0083 is the defect. MIS-0021's review 2 holds its reproduction.
- NB-0092 and NB-0089 are the two small faults settled with it.
- `run.rs` holds `Recorder` and its pushes. `session.rs` holds the poll loop, which this mission does not change.
- `run_sessions.rs` shows the slow-authority setup to follow.

**Choices made by the author.**
- A thread of its own, not a push with a timeout: a timeout still holds the loop for its whole length.
- Coalescing: each push sends every ref, so one push after a burst sends all of it.
- Ten seconds at the end: long enough for a normal push, short enough that a human at the terminal is not left waiting on a dead network. `sync` sends the rest.

**Notebook.** NB-0083, NB-0089 and NB-0092 are settled here; the reviewer proposes them `fixed`. NB-0084, NB-0086 and NB-0095 stay open.

**Stop condition.** If the store cannot be used from a second thread without a change to `minifactory-store`, stop and say so in the report: a store change needs its own mission. If a change is needed outside `touches`, stop and say so. No new dependency.

Widened on 2026-11-26 after review 1 (`not valid, needs a human`): the human ruled that the store's push changes rather than DEC-0020. `crates/minifactory-store/src/transport.rs` and `tests/store/sync.rs` join `touches` for `Store::push` only, and `tests/cli/run_sessions.rs` for new drive-save tests under a slow authority, with no existing assertion changed. See `fix-brief-1.md`.
