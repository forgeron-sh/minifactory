+++
id = "NB-0218"
status = "fixed"
source = "test from scratch 2026-12-01, greet"
file = "crates/minifactory-store/src/merge.rs"
commit = "9d24088"
kind = "defect"
actor = "normal use"
evidence = "seen: two untracked plan files at the root of the base worktree stopped the merge of MIS-0001 (`the base worktree … holds uncommitted changes: p1.toml, p2.toml`)"
disposition = "fixed by MIS-0070 at 93e2cc7 and 6155b8e"
+++

The merge refuses a base worktree with untracked files, though the guide has the human write plan files there and they do not touch the merge. Only tracked changes, or untracked files the merge would overwrite, should stop it.
