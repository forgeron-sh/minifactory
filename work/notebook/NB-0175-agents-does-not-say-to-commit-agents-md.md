+++
id = "NB-0175"
status = "open"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/agents.rs"
commit = "d9bb6c2"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`agents` writes `AGENTS.md` in the main tree, but a mission worktree sees it only once it is committed on the base. `agents` does not say so, so the first sessions run without it.
