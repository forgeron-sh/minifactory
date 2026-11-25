status: closed
tests commit: 4c393d7   code commit: 4edba49
counts: 7 new unit tests; 6 fail on the empty stubs, 7 pass after the code
surprise: `no_match_gives_no_hit` passes on the stub returning no hit; expected, it guards the empty result; evidence: tests commit run
ruling: the test compares the query's Debug form with whitespace runs collapsed; why: `Failure::new` makes every field one line, so "   " is printed as `" "`; if wrong: a whitespace query is named with fewer spaces than typed
next: milestone 2, end-to-end tests in tests/cli/search.rs
