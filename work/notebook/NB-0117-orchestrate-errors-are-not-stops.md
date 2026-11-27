+++
id = "NB-0117"
status = "fixed"
source = "MIS-0032 review 1, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "35f8734"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

A refused worktree add (`worktree::run(...)?` in `Live::launch`) and a store that cannot be read end `orchestrate` with the command's error, not with a `stopped:` line and the `--json` value with `stop`. The error carries its own fix when it has one. Milestone 2 lists the stops; this one is not among them.

Turn these errors into stops with a next command, as the merge's are. Small.

Fixed by MIS-0047 (`e5e463c`, valid at review 1, 2026-11-27).
