status: closed
tests commits: "M4 tests" x2   code commit: "M4:"
counts: 5 model tests (flow/tests.rs), 7 cli tests (abandon.rs), 4 cli tests (agents.rs); workspace green on the M4 tree (352 unit, 528 cli, 283 model, 277 store)
ruling: a board whose mission is Abandoned has no flow issue (the mission stopped wherever it was); why: abandon from running leaves milestones undone and the board must read back; if wrong: abandon from running could not be read back
ruling: "live" is Session::state == Running (no end recorded, heartbeat younger than 3 x the interval the session recorded from the configured heartbeat); stale, ended and lost sessions do not refuse
ruling: accept prints the existing "AGENTS.md is not committed: ..." note, only when HEAD does not hold the file as written; a failed write is a warning on stderr
changed test: agents.rs check_fails_after_a_decision_is_accepted now accepts through the store, since `decision accept` writes the file; assertions unchanged
next: M5 code (list --state/--mission, JSON lines)
