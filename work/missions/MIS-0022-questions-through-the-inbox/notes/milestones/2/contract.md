# Milestone 2 contract: the store keeps questions

| Requirement | Variants | Test (crates/minifactory-store/tests/store/questions.rs) |
| --- | --- | --- |
| `refs/minifactory/questions/QST-NNNN` and a counter | ref name, counter name, `named` both ways, misplaced ids | `a_question_lives_at_its_ref_and_its_counter` |
| allocate, create, answer; list, read, history, log, replay, verify | each call | `allocate_create_answer` |
| snapshot equals the replay | after create and after answer | `allocate_create_answer` |
| creation is the asking (no answer on creation) | created with an answer stored as open | `a_creation_is_an_asking` |
| strays | misnamed, other entity | `questions_are_listed_with_their_strays` |
| a second answer is refused and writes nothing; also earlier answer, blank, no creation, human creation | each | `a_refused_answer_writes_nothing` |
| sync carries question refs | ref and counter | `a_question_reaches_a_second_clone_through_sync` |
| Every exhaustive match gets its `Question` arm, `group.rs` arm added, no assertion changed | existing tests | whole suite |
