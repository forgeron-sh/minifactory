+++
id = "NB-0158"
status = "fixed"
source = "MIS-0046 review 1, note 2"
file = "crates/minifactory-cli/src/worktree.rs"
commit = "03a76d2"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "MIS-0095, DEC-0053"
+++

`has_entry` calls `read_dir` on a path that exists. If the drive's path in the worktree is a regular file, not a folder, `worktree` now fails with "cannot read <path>" where it printed "kept in" before. A human who left a file named like the drive folder is the only producer. Read only: not run.

A later mission could treat a non-directory as an entry (kept, with the warning). One line.
