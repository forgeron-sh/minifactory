+++
id = "MIS-0035"
title = "orchestrate: with no mission given, it carries every queued mission in turn and holds the ones it stops"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0017", "DEC-0021", "DEC-0025"]
context = ["CLAUDE.md", "work/decisions/DEC-0021-orchestrator-defaults.md", "work/decisions/DEC-0025-a-stopped-mission-is-held.md", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/mission.rs", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs"]
touches = ["crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/orchestrate/tests.rs", "crates/minifactory-cli/src/orchestrate/queue.rs", "crates/minifactory-cli/src/orchestrate/queue/tests.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs", "crates/minifactory-cli/tests/cli/orchestrate_queue.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

`minifactory orchestrate <MIS-ID>` (MIS-0032) carries one mission. DEC-0021 asks the orchestrator to carry the queue: the missions the human validated, in that order, one session at a time. A mission that waits on a question is left waiting, and the next one is taken. A mission stopped for any other reason that needs the human is held with an inbox item (DEC-0025, MIS-0034).

After this mission, `minifactory orchestrate` with no mission given:
- builds the queue;
- carries each queued mission with MIS-0032's loop;
- holds a mission at each stop of its own, except an interrupt, a question or `problem`;
- moves on to the next mission;
- ends when the queue is empty or on an interrupt, with a summary of what each mission became.

## Scope

**Out of scope.**
- Running two missions at once: DEC-0021 is one session at a time.
- Pushing to the authority: a later mission.
- The terminal view (DEC-0019).
- Re-reading the queue while it runs: a mission validated during the run waits for the next run. This keeps the order fixed and the run bounded.

**Accepted risks.**
- A mission the human holds or releases by hand during the run is seen only when its turn comes, from the store as it is then.

**Review focus.**
- The queue's order: validation time, with the mission number on a tie (milestone 1).
- A held, problem, draft, done, abandoned or question-waiting mission taken from the queue (milestone 1).
- A stop that should hold but does not, or holds on an interrupt, a question or `problem` (milestone 2).
- An interrupt that lets the next mission start (milestone 2).

## Milestones

1. **The queue, as a pure rule, tests first.** A new module `orchestrate/queue.rs`, declared in `orchestrate.rs` (exists), builds the queue with no I/O. Its input is each mission's snapshot, the time of its `Validated` event, and the open questions.
   - The queue holds the missions in state `ready`, `running`, `review` or `done`, in the order of their validation, oldest first, with the lower mission number on equal times.
   - A `done` mission is in the queue because its merge is still to do. Once merged, the mission branch is an ancestor of the base, and merge (MIS-0031) reports "already merged".
   - It leaves out missions that are `draft`, `problem`, `abandoned` or `held`, and missions with an open question asked by the role whose turn it is.

   The coder finds where the store keeps the validation time (the mission's event log, as `minifactory log` shows it) and says so in the report.

   Unit tests in `queue/tests.rs`, written first, cover:
   - three ready missions validated out of number order;
   - a tie on time;
   - each of the excluded states;
   - a question on the turn's role, which excludes the mission;
   - a question on another role, which leaves it in;
   - a done mission, which is kept.

2. **`orchestrate` with no mission, end to end, tests first.** In `cli.rs` and `main.rs` (exist), the `MIS-ID` of `orchestrate` becomes optional. With it, nothing changes. Without it, the command builds the queue once, then carries each mission with the loop of MIS-0032 (exists, reuse), and then:
   - **A merge:** next mission.
   - **A stop on a question or on `problem`:** nothing recorded, next mission. The inbox already shows both.
   - **An interrupt:** the run ends at once, and nothing is held.
   - **Any other stop of the loop:** the mission is held with the stop's reason and next command, through the hold of MIS-0034 (exists, reuse), recorded for the human the orchestrator acts for, then next mission.

   The run ends with one summary line per mission: merged, held (reason), waiting (question), problem, or not reached after an interrupt. The exit code is 0 when every mission merged, 1 otherwise. An empty queue prints "nothing to orchestrate" and exits 0.

   End-to-end tests in a new file `tests/cli/orchestrate_queue.rs`, written first, under `#[cfg(unix)]`, use the fake agent of `tests/cli/orchestrate.rs` (exists, reuse its helpers):
   - two ready missions, both merged in validation order;
   - a first mission whose coder does not move it: held with the reason; the second is merged; `inbox` lists the held one;
   - a first mission whose coder asks: left waiting, not held; the second is merged;
   - an INT during the first mission's coder: nothing held, the second not started, exit 1;
   - a held mission and a draft mission in the store: not taken;
   - an empty queue.

## Checklist

- [ ] The queue holds ready, running, review and done missions in validation order, with the lower number first on a tie, shown by unit tests that fail before the code.
- [ ] The queue leaves out draft, problem, abandoned and held missions, and a mission with an open question from the role whose turn it is, but keeps one with a question from another role, shown by unit tests.
- [ ] `orchestrate` with no mission carries two ready missions to merged, in validation order, exit 0, shown by an end-to-end test that fails before the change.
- [ ] A mission stopped because its coder did not move it is held with the stop's reason and next command, `inbox` lists it, and the next mission is still carried, shown by an end-to-end test.
- [ ] A mission whose agent asks a question is left waiting, not held, and the next mission is carried, shown by an end-to-end test.
- [ ] An interrupt during a mission ends the run with nothing held and no later mission started, exit 1, shown by an end-to-end test.
- [ ] Held and draft missions in the store are not taken, and an empty queue prints "nothing to orchestrate" and exits 0, shown by end-to-end tests.
- [ ] `orchestrate <MIS-ID>` behaves as before, shown by the existing `orchestrate` tests passing with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `orchestrate_queue` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0021 and DEC-0025 are the behaviour.
- `orchestrate.rs` holds the loop to reuse.
- `mission.rs` holds the hold.
- `inbox.rs` holds the open questions' reading.
- `tests/cli/orchestrate.rs` holds the fake agent.

**Choices made by the author.**
- The queue is built once per run, so its order and length are fixed and the run ends.
- A question and `problem` are not held: the inbox already shows them, and holding them would hide why they wait.
- An interrupt holds nothing: the human stopped the run, and the mission is as it was (DEC-0021).

**Notebook.** NB-0116 (signals left ignored after `spawn_and_wait`) matters more for a run that carries several missions: `orchestrate`'s own watch (MIS-0032) covers it for the queue too. Do not change `session.rs`; leave the note open.

**Stop conditions.**
- If the validation time cannot be read without a change to the store or the model, stop and say so in the report.
- If a change is needed outside `touches`, stop and say so.

**Existing entry points, at the base commit.** The hold is `mission::hold(input, reason, next)` in `cli/src/mission.rs`. A held mission's turn is `Turn::Held`, and its reason is `run::hold_reason`, both in `run.rs`. MIS-0032 and MIS-0034 are merged at the base commit.
