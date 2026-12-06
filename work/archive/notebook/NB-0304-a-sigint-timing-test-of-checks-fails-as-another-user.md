+++
id = "NB-0304"
status = "fixed"
source = "MIS-0101 review 1, unprivileged run"
file = "crates/minifactory-cli/tests/cli/checks.rs"
commit = "933e05e"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0108, e092c34"
+++

`checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` races a SIGINT against the end of a check over several rounds. As uid 65534 it failed in two of three runs (once in the whole binary, once with the `checks::` filter, on a loaded machine) and passed alone. It is not in MIS-0101's diff. It may be a flake that depends on load and not on privilege.

A later mission reruns it ten times as root and as uid 65534 to see which, then widens the window or the deadline; small.
