+++
id = "NB-0109"
status = "fixed"
source = "MIS-0030 review 1, note 2 (the coder's candidate)"
file = "crates/minifactory-cli/src/worktree.rs"
commit = "b6d69ed"
kind = "refactor"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`worktree` repeats the folder and marker logic of `drive restore` for a store opened in the mission's worktree. A shared function in `drive.rs` that takes the store would keep the two from drifting.

A shared restore function taking the store; small.

Fixed by MIS-0046 (`913ff2b`, valid at review 1, 2026-11-27).
