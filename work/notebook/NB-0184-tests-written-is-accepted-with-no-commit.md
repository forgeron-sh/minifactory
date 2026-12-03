+++
id = "NB-0184"
status = "fixed"
source = "demo with real agents, 2026-11-30"
file = "crates/minifactory-cli/src/milestone.rs"
commit = "1638a04"
kind = "question"
actor = "agent"
evidence = "seen twice"
disposition = "fixed by MIS-0114, as DEC-0053 decided"
+++

`milestone tests-written` records the hash of the files it names and accepts them uncommitted. In the demo a coder whose `git commit` was refused declared MIL-0001 tests-written with the tests only in its worktree, and another declared MIL-0004 tests-written with no test file at all (the mission's touches held no test file). The record and the history then disagree. Whether the command should require the files to be committed, and what it means for a milestone with no test, is a decision to take.
