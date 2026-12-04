+++
id = "NB-0346"
status = "open"
source = "MIS-0119 review"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "aca95d8"
kind = "trap"
+++

`common::deadline_tests::a_child_that_never_ends_is_killed_...` gives its child a 1-second deadline. Under the load of three agents building at once it failed once in a full run and passed alone. A deadline test that measures wall time under load needs a margin, or it fails a mission's full run for nothing.
