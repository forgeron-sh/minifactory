# milestone 1 notes
status: done
tests commit: 7de516d (18 new store tests, all failing on the stubs)
code commit: see git log (merge.rs)
counts: store 185 passed (18 new), clippy clean
ruling: guard test `nothing_writes_a_ref_but_the_one_transaction` (append.rs) forbids the text `update-ref` outside write.rs. Compare and swap is done with `git push --force-with-lease=<ref>:<tip> <git dir> <commit>:<ref>`. Cost if wrong: unusual mechanism; the guard should name merge.rs. Notebook candidate for the report.
ruling: private worktree helpers re-done in merge.rs (worktree.rs outside touches).
next: milestone 2 contract, cli tests
