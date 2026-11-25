status: tests committed
counts: 12 new end-to-end tests; 12 fail on the stub (one strengthened before the commit, as it passed on an empty output)
surprise: a non-UTF-8 file can never be in a save the store accepts; evidence: ContentIssue::NotUtf8 in crates/minifactory-model/src/drive/content.rs:185, applied by checked_files
next: write diff::run, remove the dead_code expectation, run diff:: then the crate
status: closed
tests commit: 219124b   code commit: e2df66f
counts: 12 new tests pass; cli end-to-end 136 pass
next: none
