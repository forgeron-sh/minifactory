+++
id = "NB-0079"
status = "obsolete"
source = "MIS-0020 review 1, note 2"
file = "crates/minifactory-store/tests/store/sessions.rs"
commit = "da145e2"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A mission that adds an `EntityKind` variant in its model milestone and gives the arms to a later milestone leaves the store and the CLI without compiling between the two, so the later milestone's tests commit cannot be run red: `da145e2` fails with three E0004 in the store library. The same mission also missed one exhaustive match in an existing test (`tests/store/group.rs`), found by the coder and fixed by widening touches at `04f6810`.

The author of a mission adding a kind should put the variant and every arm in one milestone, and list the test files that match `EntityKind`/`EntityId` exhaustively in touches (today `tests/store/group.rs`). A line in the write-mission skill.


Second occurrence, MIS-0022 review 1, note 4 (commit 6fcca70): As in MIS-0020, the workspace does not build from the model milestone's code commit (`6dfcc33`) to the store milestone's (`3c7ff3c`): the store library lacks the new arms (`E0004` ×3 at `6fcca70`). Each tests commit still runs red as intended, at the crate level. A second occurrence of NB-0079.

The authoring rule NB-0079 suggests (the variant and every arm in one milestone) would remove it; a change to the write-mission skill.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: in `.claude/skills/write-mission/SKILL.md:72` and `.claude/skills/write-milestone/SKILL.md:25`
