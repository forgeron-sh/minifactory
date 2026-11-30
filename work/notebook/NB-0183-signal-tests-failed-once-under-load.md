+++
id = "NB-0183"
status = "open"
source = "MIS-0058 coder report and review 1, candidate 2"
file = "crates/minifactory-cli/tests/cli/run_detached.rs"
commit = "21241b9"
kind = "risk"
actor = "normal use"
evidence = "seen once"
disposition = "none"
+++

Five signal and hangup tests of `run` failed in one full workspace run under load and passed when rerun alone. The reviewer could not reproduce it (3 of 3 runs at base and head under 16 busy loops). No log of the failing run was kept, so the cause is unknown; the next failure should keep its output.
