status: closed
tests commit and code commit: the two "MIS-0074 milestone 1" commits
counts: 11 new tests, all pass; clippy clean on the three crates
ruling: the tests commit does not compile alone; why: the tests name DebtId and EntityKind::Debt, the subject of the milestone; if wrong: a reviewer wants stubs, whose bodies would be the code
surprise: my first `show --json` test asserted empty stdout; --json prints the error as JSON on stdout; evidence: the code commit fixes the assertion of my own new test
next: milestone 2 tests
