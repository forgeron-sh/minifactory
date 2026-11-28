+++
id = "NB-0176"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/init.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`init` excludes `/.minifactory/`, while `checks.toml` inside it must be tracked: it needs `git add -f`. `merge`'s error says so, `init` does not. Either `init` excludes only the store's own paths (worktrees, lock), or it prints the `git add -f` line.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
