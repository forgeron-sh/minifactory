+++
id = "NB-0335"
status = "open"
source = "MIS-0113 review 1"
file = "crates/minifactory-cli/tests/cli/checks.rs"
commit = "88c1798"
kind = "risk"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

Three shell loops of the test stand-ins have no bound of their own: `run_detached.rs:45`, `checks.rs:165` and `checks.rs:215`. In a passing run something else ends them (`--timeout 1`, or the INT the test sends); if a test fails first they can outlive it. Bounding them as `run_push.rs` does (60 s) closes it.
