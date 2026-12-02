+++
id = "NB-0244"
status = "obsolete"
source = "MIS-0080 review 1, note 5 (from the coder's report)"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "3483f63"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093"
+++

The orchestrator's stop names the question through `waiting_on`, which now keeps blocking questions only. A non-blocking question is never named there. That is correct, since it stops nothing, but it leaves the `None` branch ("the role waits for an answer") reachable only if a session ended `Waiting` without an open blocking question of its role and mission. Under this mission's rules that cannot happen.

Nothing to do now; a later mission that lets a question change `blocking` should revisit the branch.
