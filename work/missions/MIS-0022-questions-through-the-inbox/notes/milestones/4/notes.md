status: closed
tests commit: 75d6fbc   code commit: b7ea4a5
counts: 9 new tests (5 questions.rs, 4 inbox.rs); 6 failed on 75d6fbc, 23/23 questions+inbox pass on b7ea4a5
surprise: 3 pass on the tests commit: an_answered_question_leaves_the_inbox and inbox_with_questions_writes_nothing (no question was listed yet: they guard the drop and the read-only behaviour), log_gives_the_question_and_its_answer (log got its arm in milestone 2)
ruling: `--where mission=` is accepted for questions only; why: the mission asks it for `list questions`; if wrong: other kinds lack it
ruling: `search` without --type still reads five kinds, questions only with --type questions; why: sessions were left out the same way and the mission does not ask for search
next: none
