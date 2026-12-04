+++
id = "NB-0183"
status = "fixed"
source = "MIS-0058 coder report and review 1, candidate 2"
file = "crates/minifactory-cli/tests/cli/run_detached.rs"
commit = "21241b9"
kind = "risk"
actor = "normal use"
evidence = "seen three times"
disposition = "MIS-0113 (DEC-0053)"
+++

Five signal and hangup tests of `run` failed in one full workspace run under load and passed when rerun alone. The reviewer could not reproduce it (3 of 3 runs at base and head under 16 busy loops). No log of the failing run was kept, so the cause is unknown; the next failure should keep its output.

Seen again on 2026-11-30 in MIS-0061 and MIS-0063 coder runs: an orchestrate_queue signal test failed once under full-suite load and passed on rerun.
