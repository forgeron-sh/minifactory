+++
id = "NB-0079"
status = "open"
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
