+++
id = "NB-0085"
status = "fixed"
source = "MIS-0021 review 1, note 3"
file = "crates/minifactory-model/src/session.rs"
commit = "dae99e1"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The model's `Ending` has no case for an agent that never launched, so `run` records a spawn failure as `Exited { code: 1 }` (`run.rs`, `LAUNCH_FAILED`). A reader cannot tell a missing program from an agent that exited 1. The coder's report names this too.

A model variant and its arms; small.

Fixed by MIS-0028 (valid at review 1, 2026-11-26), commit 62cd884.
