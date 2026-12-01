status: closed
tests commit and code commit: the two "MIS-0074 milestone 4" commits
counts: 12 new tests, all pass; debt module 28 tests; clippy clean on the workspace
ruling: check order in apply is time, role, status, then the event's own rules; why: the mission fixes none; if wrong: a case with two faults names a different one first
surprise: the stub apply of milestone 3 compiled, so the milestone 4 tests failed only on the missing Refusal variants; evidence: the compile errors before the code commit
next: final verification and report
