+++
id = "NB-0193"
status = "fixed"
source = "MIS-0061 review 1"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "bb2c1a2"
kind = "risk"
actor = "normal use"
evidence = "read the code"
disposition = "MIS-0113 (DEC-0053)"
+++

`a_mission_validated_while_the_run_goes_is_carried_too` waits on `wait_with_output` with no deadline, and its `gate` stand-in loops with no deadline: a regression would hang the test and leak processes. Bound both, as the `logs -f` test does.
