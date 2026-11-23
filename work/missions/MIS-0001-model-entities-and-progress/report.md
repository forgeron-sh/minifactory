# MIS-0001 report

## What was built

`minifactory-model` now holds the entities, the drive and the progress rules, with `thiserror` as its only dependency and no I/O. Each milestone has a tests commit followed by a code commit.

- **Entities and identifiers** (`id`, `role`, `entity`). `MissionId` and `DecisionId` print `MIS-0001` and `DEC-0001`. Parsing accepts only the canonical text, so `MIS-00001` is refused and every identifier prints back what it parsed. `DriveId` is text made of letters, digits and `-`. `Role` has `author`, `coder`, `reviewer`, `fixer`, `human` and `human via mcp`. `Mission` and `Decision` carry the links (decided decisions, declared drives) and `Decision::is_settled` is true only for `accepted`.
- **Drive** (`drive`). The fields of DEC-0004, with `Readers::Everyone` or `Readers::Only(roles)` and no writer by default. `may_read` and `may_write` are the whole access rule. `Drive::for_mission` builds the automatic mission drive through the same constructor as any other drive. The notebook is built only in a test. A test scans the library sources and fails if any of them contains the word.
- **Progress** (`progress`). `Event` is the step type and `Progress::apply(&self, &Event)` returns a new state or a `Refusal`. A milestone goes through started, tests written, implementation done and done. A round of fix opens with its items, handles them one at a time and closes only when all are treated. `ProblemDeclared` is accepted only after the third closed round and puts an item of that round in `WorkState::Problem`.

## Decisions where the mission left room

- Out-of-order steps share one refusal, `OutOfOrder { item, got, expected }`. A second open milestone, a skipped close, a step before the tests and an item done before it started all say which step was expected. Declaring a step on a milestone other than the open one gives `WrongItem`, which also names the expected step.
- The hash of the tests and of the tree are fields of the work item, not of its state. My first version kept them in the state and lost the test hash when the milestone closed, which a test caught. The state assertions in the milestone 3 tests were adjusted in the code commit for that reason.
- The caller supplies the clock and the hashes (`Timestamp`, `ContentHash`), so the model stays pure. `Progress::tests_changed` compares a current hash to the recorded one.
- Roles are compared exactly: a drive that lists `human` in its writers does not admit `human via mcp`.
- The mission does not model the planned list of milestones, so the order of milestones is the order of their starts. Nothing checks that every planned milestone ran before a round opens, only that none is open.
- After the third round, a problem is declared on an item of that round, moving it from done to `Problem`. The mission left the exact shape open and this is the smallest one that fits "a work item in a problem state after the third fix round".

## Not done

- The reviewer's verdict (valid or not) and the landing of a mission are not events. DEC-0003 lists no step for them, so I left them out.
- `Mission` has no status, difficulty or model field, since nothing in this mission uses them.

## Findings worth keeping

- `Cargo.lock` changed only to add `thiserror` and its three dependencies.
- The rule "no `_` in matches on project enums" rules out `matches!` on them, so small helpers on `WorkState` list every variant.
