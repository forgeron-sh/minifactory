+++
id = "NB-0112"
status = "fixed"
source = "MIS-0031 review 1, note 3"
file = "crates/minifactory-store/src/merge.rs"
commit = "a441367"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Helpers are written twice because the originals were outside `touches`: `merge_path` repeats `main_root` and `mission_path`, `listed` repeats `worktrees` and `uncommitted` repeats the one of store `worktree.rs`; `CHECKS_FILE` and the log tail of cli `merge.rs` repeat `checks.rs`. `run_in` adds a second git runner beside the store's helper, with a subset of its options. A change to one copy (porcelain parsing, the hardening flags) can miss the other.

A later mission with both files in `touches`: make the store helpers `pub(crate)` and take a working directory in the git helper; share the checks file name and the tail in the cli. Small.

Fixed by MIS-0033 (valid at review 1, 2026-11-26), commit 5ca98c6.
