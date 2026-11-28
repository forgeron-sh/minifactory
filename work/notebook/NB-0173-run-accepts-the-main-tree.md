+++
id = "NB-0173"
status = "open"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/run.rs"
commit = "d9bb6c2"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`run` launched from the main tree runs the agent on the base branch itself, and `run --dry-run` says nothing. DEC-0022 puts each mission in its own worktree; `run` of a mission role (coder, reviewer, fixer) could refuse outside the mission's worktree, with the `worktree` command as the fix.
