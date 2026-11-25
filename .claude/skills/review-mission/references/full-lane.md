# Full lane: additional checks

Used only when the mission's `lane` is `full`. Everything in the main skill still applies, including the blocking tests.

1. Attack the invariants the mission names from a scratch crate outside the repository, depending on the crates by path, with real threads and real clones. Report each attempt and its result. Stay within the input classes the mission names, normal use and plausible misuse. One attempt per invariant and per class is enough.
2. Run every new test against the code before the change, in a worktree outside the repository with its own build directory. A shared build directory runs a stale binary. List which new tests fail there. A new test that passes on the old code proves nothing.
3. Read every changed existing test and say whether an assertion was weakened or only the setup changed. Check that each tests commit compiles alone.
4. Read the public API the mission touches for a path that bypasses a rule the mission says it enforces: an open trait, a caller-supplied closure, a second function reaching the same data.
5. Run the concurrency tests five times in a row and record the times.

A bypass found in step 4 is judged by the same four tests as any other finding. A path that only a caller written to defeat its own gate can take is a note, unless the mission names that caller.
