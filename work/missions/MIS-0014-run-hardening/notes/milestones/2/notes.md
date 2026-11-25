status: closed
tests commit: 1d4fce8   code commit: eeb1c49
counts: 4 new e2e tests, all 4 fail at 1d4fce8 (worktree, own target dir), all pass at eeb1c49
ruling: the /proc read sits between the plan and the timeout; why: it is a launch precondition and the deadline must be just before the spawn; if wrong: on a system without /proc an absurd timeout gets the /proc refusal first
surprise: no existing assertion names "centuries"; evidence: grep in tests/cli/run.rs
next: none
