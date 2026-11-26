+++
id = "MIS-0034"
title = "held: a mission can be held with a reason and released by the human; the inbox shows it and run refuses it"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0010", "DEC-0021", "DEC-0025"]
context = ["CLAUDE.md", "work/decisions/DEC-0025-a-stopped-mission-is-held.md", "crates/minifactory-model/src/flow.rs", "crates/minifactory-cli/src/mission.rs", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/inbox.rs"]
touches = ["crates/minifactory-model/src/flow.rs", "crates/minifactory-model/src/flow/tests.rs", "crates/minifactory-model/src/drive.rs", "crates/minifactory-model/src/drive/tests.rs", "crates/minifactory-store/src/group.rs", "crates/minifactory-store/tests/store/clean.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/mission.rs", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/orchestrate/tests.rs", "crates/minifactory-cli/src/shown.rs", "crates/minifactory-cli/tests/cli/held.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs", "crates/minifactory-cli/tests/cli/main.rs"]
drives = []
+++

## Objective

DEC-0025 adds a state `held` for a mission stopped for a reason only a human can clear:
- an agent ended without moving the mission;
- a check failed at the merge;
- the merge had a conflict.

The held state records the reason and the next command. The inbox shows the held mission, `run` refuses it, and `minifactory mission release` returns it to the state it was held in. Today none of this exists: a stopped mission stays in its state, unseen.

After this mission:
- the model has the state and its two events;
- `minifactory mission hold <MIS-ID> <REASON> --next <COMMAND>` and `minifactory mission release <MIS-ID>` exist as human gates;
- the inbox lists held missions;
- `run` and `orchestrate` treat a held mission as the human's turn.

The orchestrator's queue, which records `held` on its own stops, is the next mission.

## Scope

**Out of scope.**
- The queue of missions and the orchestrator holding a mission on its own: the next mission. Here `orchestrate` only reads a held mission and stops on it.
- Holding a `draft`, `problem`, `abandoned` or already `held` mission: refused by DEC-0025.
- A reason or a next command longer than one line: refused.

**Accepted risks.**
- A held mission's drives cannot be cleaned, as for any mission not finished. Accepted: holding is a pause, not an end.

**Review focus.**
- A mission released to a state other than the one it was held in, with the fix round lost included (milestone 1).
- An exhaustive match on the mission's state, events or turn left with a catch-all, or missed (milestone 1).
- An agent role able to hold or release (milestone 2).
- A held mission launched by `run` or `orchestrate` (milestone 2).

## Milestones

1. **The state and its events in the model, every match, tests first.** In `crates/minifactory-model/src/flow.rs` (exists):
   - `MissionState` gains `Held`, shown `held`.
   - `MissionEvent` gains `Held { mission, reason, next }` and `Released { mission }`, and `MissionStep` gains their steps.
   - `MissionSnapshot` keeps what a hold needs to undo: the state and round it was held from. It is a new optional field, read back as absent from snapshots written before this mission, as `Mission`'s optional fields are.

   `Held` is accepted from `ready`, `running`, `review` and `done`, and refused from the four other states. `Released` is accepted only from `held`, and returns the state and round recorded at the hold. While held, every other event is refused.

   A search for exhaustive matches on `MissionState`, `MissionEvent`, `MissionStep` and `Turn`, at the base commit, found them in these files, and each gains its arms in this milestone so the tree builds:
   - `flow.rs` and its tests;
   - `drive.rs` (model), where held is not closed, as running is;
   - `store/src/group.rs`;
   - `cli/src/inbox.rs`, where held waits on "release";
   - `cli/src/run.rs`, where the turn becomes a new `Turn::Held`;
   - `cli/src/orchestrate.rs`, where `Turn::Held` stops with the hold's reason and `minifactory mission release`;
   - `cli/src/shown.rs`, if it matches the state.

   Re-run the search at the base commit. A match found outside `touches` is a stop condition.

   Unit tests in `flow/tests.rs`, written first, cover:
   - a hold from each of the four accepted states, then a release, giving back the state and round;
   - a hold refused from each of the four other states;
   - every other event refused while held;
   - a release refused when the mission is not held;
   - an old snapshot without the new field read back.

2. **The commands, the inbox and the refusals, end to end, tests first.** In `cli.rs`, `main.rs` and `mission.rs` (exist), `mission hold <MIS-ID> <REASON> --next <COMMAND>` and `mission release <MIS-ID>` are human gates through `require_human` (exists), as `mission resolve` is. They record the events through the board pattern of `mission.rs` (exists, reuse).

   - The inbox (`inbox.rs`, exists) lists each held mission, with its reason and next command, ordered with the other items by when it began to wait.
   - `run` on a held mission is refused for every agent role, naming the reason and `minifactory mission release <MIS-ID>`.
   - `orchestrate` on a held mission stops before any session, with the same reason and command.

   End-to-end tests in a new file `tests/cli/held.rs`, written first, cover:
   - hold a review mission, then `inbox` shows it, then `run` as reviewer is refused, then release, then `run --dry-run` as reviewer is accepted;
   - hold a done mission, then release, giving done again;
   - hold refused on a draft mission;
   - hold and release by an agent role, refused;
   - a reason of two lines, refused;
   - `orchestrate` on a held mission, stopping with no session launched;
   - `--json` of hold, release and the inbox item.

## Checklist

- [ ] `held` is entered from `ready`, `running`, `review` and `done`, and release gives back the state and fix round it was held from, shown by model unit tests that fail before the code.
- [ ] A hold from `draft`, `problem`, `abandoned` or `held`, a release of a mission not held, and every other event on a held mission are refused, shown by model unit tests.
- [ ] A snapshot written before this mission reads back with no hold, shown by a model unit test.
- [ ] Every exhaustive match on `MissionState`, `MissionEvent`, `MissionStep` and `Turn` has its new arm, with no `_` added, shown by reading the files of milestone 1 at the reviewed head and by the tree building.
- [ ] `mission hold` and `mission release` record the events for the human, and are refused for each agent role (author, coder, reviewer, fixer), shown by end-to-end tests that fail before the change.
- [ ] `inbox` lists a held mission with its reason and next command, in text and JSON, shown by an end-to-end test.
- [ ] `run` is refused on a held mission for every agent role, naming the reason and `mission release`, and accepted again after the release, shown by an end-to-end test.
- [ ] `orchestrate` on a held mission stops before any session with the reason and `mission release`, shown by an end-to-end test.
- [ ] A reason or next command of more than one line is refused with nothing recorded, shown by an end-to-end test.
- [ ] Preserved behaviour: the existing tests of the model, `mission`, `inbox`, `run`, `orchestrate` and the store pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `held` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0025 is the design.
- `flow.rs` holds the mission's states, events and their rules.
- `mission.rs` holds `resolve` and `ready`, the pattern for the two new commands.
- `inbox.rs` and `run.rs` hold the other matches and the refusal to follow.
- `tests/cli/inbox.rs` shows the inbox tests.

**Choices made by the author.**
- `Turn::Held`, a turn of its own: `Turn::Human` points at `mission resolve`, which is wrong for a held mission.
- The state and round held from are kept in the snapshot, so a release needs no replay of the history.
- `--next` is required: DEC-0025 says the hold names the command the human runs next.

**Stop conditions.**
- If an exhaustive match on one of the four enums is in a file outside `touches`, stop and say so in the report.
- If a change is needed outside `touches`, stop and say so.

This mission depends on MIS-0032 (`orchestrate.rs`), merged at its base commit. `tests/cli/orchestrate.rs` is in `touches` only for an arm, if an exhaustive match there needs one.
