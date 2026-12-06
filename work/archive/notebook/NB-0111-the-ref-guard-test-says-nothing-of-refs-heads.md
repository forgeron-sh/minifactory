+++
id = "NB-0111"
status = "fixed"
source = "MIS-0031 review 1, note 2"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "a441367"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`nothing_writes_a_ref_but_the_one_transaction` matches the text `update-ref` and gix calls, so `merge.rs` moves the base with a push to itself, and `worktree.rs` creates branches with `worktree add -b`: both write refs outside `write.rs` and pass the guard by their wording. The guard's intent is the store's own `refs/minifactory/` refs, which neither touches, but nothing says so.

A later mission, or a decision for the human: say that the guard covers `refs/minifactory/` only, and name the places that may write `refs/heads/` (worktree creation, the base move), so `merge.rs` can use `git update-ref <ref> <new> <old>` with hooks off. Small.

Fixed by MIS-0037 (valid at review 1, 2026-11-26).
