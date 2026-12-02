# Milestone 1 contract

| requirement | variants | test |
|---|---|---|
| check_scope at Initiative(INI-0001): human accepted; agent accepted when place names it; else NotItsInitiative | human; 4 roles x (place names INI-0001 / INI-0002 / no initiative / no place) | model note/tests.rs `the_human_and_an_agent_at_its_missions_initiative_write_at_an_initiative` |
| project and mission answers unchanged | 5 authors x project / own mission / other mission, place with and without an initiative | note/tests.rs `check_scope_gives_each_author_the_answer_it_had...` |
| write of 6 types and Question::write accept at own initiative, refuse another | 6 types x 4 roles x {no initiative, other initiative}, human accepted | `writing_applies_the_scope_rules_of_the_note_base` in each type, question/tests.rs |
| validate of 6 types accepts a stored note at an initiative | 6 types | each type's stored tests |
| NoteScope::Initiative serializes `{"initiative":"INI-0001"}` | round trip | note/tests.rs scopes test |
| Question at initiative: initiative set, no mission key, round trip, scope(), never blocking, CannotBlock, TwoScopes, old shape reads | each | question/tests.rs |
| old question ref reads, verifies, is answered | store test | tests/store/questions.rs |
| parse_scope takes INI-ID, scope_text prints it | CLI | m2 e2e |
