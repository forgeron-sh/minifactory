+++
id = "NB-0220"
status = "fixed"
source = "test from scratch 2026-12-01, greet"
file = "crates/minifactory-cli/src/merge.rs"
commit = "9d24088"
kind = "defect"
actor = "normal use"
evidence = "seen: `! MIS-0001 worktree kept: … holds uncommitted changes: Cargo.lock` after a merge; the base had no Cargo.lock committed and the checks generated one"
disposition = "fixed by MIS-0070 at 93e2cc7 and 6155b8e"
+++

A file the build generates in the mission's worktree, untracked and ignored by nothing, keeps the worktree after the merge. Removing it should ignore untracked files once the branch is merged, or the guide should say to commit lock files before the first mission.
