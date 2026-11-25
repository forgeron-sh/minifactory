status: done
tests commit: 50a336d (10 of 12 fail on stubs; the constants test and never-due test pass on stubs, guarding properties a stub holds)
code commit: see git log
tests: 12 unit tests in src/run/watch/tests.rs pass
ruling: a folder root that is not a directory lists as absent (None), as a save could not read it
ruling: an entry removed between read_dir and its metadata is skipped; the next scan tells
next: milestone 2 tests in tests/cli/run_sessions.rs
