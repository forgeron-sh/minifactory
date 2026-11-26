+++
id = "NB-0134"
status = "fixed"
source = "MIS-0036 review 2, item 1.1"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "0d6c92d"
kind = "test"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Fix brief 1 asked for a `run` test with a drive and a slow authority, checking the end save as well as the `Ended` record after a TERM in the last push wait. `a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` has no drive. The behaviour holds: a reviewer's scratch test with `DRV-0001`, a hook that sleeps 2 s and a TERM 500 ms after the agent exits gave the end save and `Exited { code: 5 }` in 5 of 5 rounds.

Add the drive to that test, or a sibling test in `run_sessions.rs`: cheap.

Fixed by MIS-0039 (valid at review 1, 2026-11-26).
