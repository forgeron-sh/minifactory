# Notes

milestone 1: tests ffd320d, code 6c0255c; 2 new tests, 2 pass; `a_record_outside_the_next_set...` passes on the empty stub (preserved behaviour).
milestone 2: tests 452120c, code d9a5533; 11 new tests, 11 pass; 3 pass before the code by design (the Inbox moves one record at a time, a ready mission's ticket and the key line outside the set show none).
milestone 3: tests 64ff291 + ec443ac (fixtures fixed after a first run), code 188487e, extra tests bf4ad7e; 9 new tests and 3 changed, all pass.
ruling: the key line's next is a hint pair placed after the act keys; why: `put_hints` already leaves out a hint that does not fit and keeps the way out; if wrong: a later short screen key can still show after a skipped long next.
ruling: the panel is drawn inside the ticket's card above its key line when a ticket is open; why: the key line is inside the card there; if wrong: the panel would hide the card's key line.
surprise: `Store` reads its config when opened, so a fixture adds the remote and sets the authority and then opens the store again; evidence: `act_tests::with_authority`.
surprise: `ledger_draw_tests::an_act_key_binds_only_the_record_it_names_on_each_ledger_page` asserted `!contains("answer QST")` after a key on an open question; the row and the key line now carry `answer QST-0004`; it asserts that no input line is open instead (`Enter submits`); the file is not in `touches` (see report).
next: none.
