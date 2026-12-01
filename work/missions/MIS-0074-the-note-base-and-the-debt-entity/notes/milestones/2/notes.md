status: closed
tests commit and code commit: the two "MIS-0074 milestone 2" commits
counts: 19 new tests (18 note, 1 id for EntityId serde); model suite passes
ruling: the tests commit does not compile alone (note.rs declared empty); why: as milestone 1
ruling: EntityId gains Serialize and Deserialize through its text (id.rs, in touches); why: NoteLink::Entity holds one and snapshots are JSON; if wrong: NoteLink would need its own text form
surprise: a model test forbids the word of the old notebook in library sources; the doc comment was reworded; evidence: drive/tests.rs no_library_source_names_the_notebook
next: milestone 3 tests
