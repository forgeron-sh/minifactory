+++
id = "NB-0108"
status = "fixed"
source = "MIS-0030 review 1, note 1"
file = "crates/minifactory-cli/src/worktree.rs"
commit = "5098913"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`worktree` keeps a drive folder that already exists in the mission's worktree, whatever it holds, so unsaved files are never overwritten. A folder left half restored (a crash between its creation and its marker) is never repaired by a later `worktree`. Not reproduced.

Restore a folder that has no marker and no file, or say in `drive status` that the folder was never restored; small.

Fixed by MIS-0046 (`913ff2b`, valid at review 1, 2026-11-27).
