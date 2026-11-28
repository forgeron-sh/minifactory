+++
id = "NB-0176"
status = "open"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/init.rs"
commit = "d9bb6c2"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`init` excludes `/.minifactory/`, while `checks.toml` inside it must be tracked: it needs `git add -f`. `merge`'s error says so, `init` does not. Either `init` excludes only the store's own paths (worktrees, lock), or it prints the `git add -f` line.
