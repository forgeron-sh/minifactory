+++
id = "NB-0330"
status = "open"
source = "MIS-0092 review 1"
file = "crates/minifactory-cli/tests/cli/orchestrate_steward.rs"
commit = "726c6b4"
kind = "defect"
actor = "normal use"
evidence = "shown by a scratch change"
disposition = "none"
+++

`the_timeout_is_passed_on_to_the_steward_run` still passes with `--timeout` removed from the steward launch. The code passes it on, but no test shows it: `--timeout 1` with a hanging steward that must end `timed_out` would.
