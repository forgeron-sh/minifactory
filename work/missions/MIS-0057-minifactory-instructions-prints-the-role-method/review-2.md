# Review of MIS-0057, round 2

- Reviewed head: `3ef8dee080b2d16570011e595d255d5a5892db5a`; fix diff `e2ee924..3ef8dee` (commits 8ca313d tests, 3ef8dee fix; 9f6a966 is my round-1 review).
- Verdict: **valid**. No blocking finding.

## Item 1.1: fixed

`coder.md` Phase 0 step 2 now says `board` prints titles only and sends the coder to `minifactory show <MIL-ID>` for each milestone body; step 5 does the same for the milestone being resumed. I confirmed on the scratch project that `show MIL-0001` prints the body and `board` does not. The unit test requires `minifactory show <MIL-ID>` in the coder text; at `e2ee924` the coder text holds 0 matches, so it fails there and passes now. Existing assertions are untouched (4 added strings, none removed). Fix commits stay inside the item's scope (`coder.md`, `instructions.rs`).

## Supervisor additions

- (a) Fixer and reviewer `log` wording: now says a verdict lists the identifiers of the fix items and the findings are in `show <FIX-ID>`. Correct against the binary (verified in round 1). The new required string `minifactory show <FIX-ID>` already held in the fixer text at `e2ee924`, so that one assertion guards preserved behaviour; the reviewer's copy of it fails on the old text.
- (b) Base of the diff: coder gate and reviewer step 5 say the base is the branch checked out in the main working tree, first line of `git worktree list`, and the branch is `minifactory/<MIS-ID>`. Correct: `add_mission_worktree` starts `minifactory/<MIS-ID>` from the branch of the tree `worktree` ran in, and the first `git worktree list` line shows `[branch]`. One limit, a note: if `worktree` was run from a tree that is not the main one, the base differs.
- (c) `docs/getting-started.md` example now allows `Bash(cargo *)`, `Edit` and `Write`, and says that `Write` and the sufficiency of the list are assumptions to check. Honest and in the two passages the mission opened. `cargo` is in a doc, not in an embedded text, so the forbidden-string test is not affected.

## Commands

`cargo test -p minifactory-cli --bin minifactory instructions`: 8 passed. `cargo test -p minifactory-cli --test cli instructions`: 7 passed. `cargo clippy -p minifactory-cli --all-targets -- -D warnings`: clean. I did not re-run the full suite; the fix diff touches texts and one test list.

## Notes

- The `sync` rule for coder and fixer is still a text rule only (round 1 note, unchanged).
