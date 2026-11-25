status: closed
tests commit: 94bd084   code commit: 6eb3a8d
counts: 3 end-to-end new tests, 2 fail on 94bd084; 1 unit test added with the code
surprise: `a_question_does_not_block_another_role_or_mission` passes on 94bd084: it guards that the block stays narrow
ruling: the refusal's fix is `minifactory question answer QST-… <TEXT>`; why: the command needs the answer text; if wrong: the reviewer may want the bare command
ruling: a store that cannot list questions refuses `run`; why: launching blind could run a role that waits; if wrong: an unrelated store fault blocks run
next: none
