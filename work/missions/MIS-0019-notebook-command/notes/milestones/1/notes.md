status: code committed
tests commit: a5187b9
counts: 11 new tests (2 model entity, 8 glob, 1 e2e); 10 fail on the tests commit, 1 e2e fails (plan refuses `touches`)
ruling: `show` prints `touches:` always (`none` when empty) and a top-level JSON `touches` array; the snapshot omits an empty list; why: one test reads both; if wrong: one line of output
ruling: the drive's `content:` label moved into its detail closure so the mission's detail carries its own `touches:` label; why: `output.rs` is outside touches; if wrong: none, same output
ruling: `a/**` does not match `a`; `***` reads as `**`
next: milestone 2 tests in tests/cli/notebook.rs
