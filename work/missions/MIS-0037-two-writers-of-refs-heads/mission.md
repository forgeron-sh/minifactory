+++
id = "MIS-0037"
title = "store: the base moves by a compare-and-swap with hooks off, the ref guard names the two writers of refs/heads, and tests ignore the machine's commit signing"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0022", "DEC-0024", "DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md", "work/notebook/NB-0111-the-ref-guard-test-says-nothing-of-refs-heads.md", "work/notebook/NB-0124-test-commits-read-the-global-git-config.md", "crates/minifactory-store/src/merge.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/tests/store/append.rs"]
touches = ["crates/minifactory-store/src/merge.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/tests/store/append.rs", "crates/minifactory-store/tests/store/merge.rs", "crates/minifactory-store/tests/store/worktree.rs", "crates/minifactory-store/tests/store/common.rs", "crates/minifactory-cli/tests/cli/common.rs", "crates/minifactory-cli/tests/cli/drive.rs", "crates/minifactory-cli/tests/cli/merge.rs", "crates/minifactory-cli/tests/cli/orchestrate.rs"]
drives = []
+++

## Objective

DEC-0026 names the only two writers of `refs/heads/` in the store:
- the creation of a mission's branch, in `worktree.rs`;
- the move of the base, in `merge.rs`.

The base must move by a compare-and-swap of the ref, with every hook off. Today two things fall short of that (NB-0111):
- `merge.rs` moves the base with a `git push --force-with-lease` from the repository to itself, because the store's ref guard test bans the text `update-ref`;
- the guard does not say that it covers only `refs/minifactory/`.

Separately, the test fixtures' `git commit` reads the machine's global git configuration. A machine that signs commits, and whose signing fails, fails tests before the code under test runs (NB-0124).

After this mission:
- the base moves with `git update-ref <ref> <new> <old>`, through the store's git helper, hooks off, when it is checked out nowhere; the fast-forward path of DEC-0024 is unchanged;
- the guard test says that it covers `refs/minifactory/`, and allows `update-ref` on `refs/heads/` only in `merge.rs`;
- every fixture commit runs with `commit.gpgsign=false`.

## Scope

**Out of scope.**
- Signals and interrupts: MIS-0036, in parallel.
- Branch creation in `worktree.rs`: it already writes through `git worktree add -b`, which DEC-0026 names; unchanged.
- Any other global git setting of the fixtures.

**Accepted risks.** None beyond those of DEC-0024.

**Review focus.**
- A base move that is no longer a compare-and-swap, or that runs a hook (milestone 1).
- A guard that lets a write to `refs/minifactory/` outside the one transaction through (milestone 1).
- A fixture commit still signed under a global `commit.gpgsign=true` (milestone 2).

## Milestones

1. **The base moves by `update-ref`, and the guard says what it covers, tests first.** In the store's `merge.rs` (exists), the move of a base checked out nowhere becomes `git update-ref refs/heads/<base> <merge commit> <tip it started from>`, run through the store's helper in `transport.rs` (exists, reuse; it already turns hooks off). The push to itself is removed.

   A tip that moved is refused as before, with the same error variant. This holds:
   - with a failing `pre-receive` in the repository, which never ran in this path;
   - with a failing `reference-transaction` hook, which `update-ref` would run without the helper's isolation.

   In `tests/store/append.rs` (exists), `nothing_writes_a_ref_but_the_one_transaction`:
   - says in its comment that it covers `refs/minifactory/`;
   - allows the text `update-ref` in `merge.rs` only.

   Store tests in `tests/store/merge.rs`, written first, cover:
   - a move with a failing `reference-transaction` hook, which succeeds and leaves no trace of the hook;
   - a move after the tip moved, which is refused;
   - the existing move tests, which keep their assertions.

2. **Fixture commits ignore commit signing, tests first.** Every `git commit` made by a test fixture runs with `-c commit.gpgsign=false`, or with the same setting in the fixture's environment. This covers the shared helpers in `tests/cli/common.rs` and `tests/store/common.rs`, and the files of `touches` that run `git commit` themselves.

   The proof is a test, in the store and in the CLI suites, that sets `GIT_CONFIG_GLOBAL` to a file with `commit.gpgsign=true` and `gpg.program=false`, then makes a fixture commit, which succeeds.

## Checklist

- [ ] A base checked out nowhere moves through `git update-ref` with the old value, and a moved tip is refused, shown by store tests.
- [ ] The move succeeds with a failing `reference-transaction` hook and a failing `pre-receive` hook in the repository, neither running, shown by a store test that fails before the change for the first.
- [ ] `merge.rs` has no `push` to the repository itself, shown by reading the code at the reviewed head.
- [ ] The guard test's comment names `refs/minifactory/` as its scope, and `update-ref` is allowed in `merge.rs` only, shown by reading the test and by its passing.
- [ ] A fixture commit succeeds under a global configuration that signs commits with a failing program, in the store and CLI suites, shown by tests that fail before the change.
- [ ] Preserved behaviour: the existing tests of `merge`, `worktree` and the store pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the store `merge::` tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0026 names the writers. NB-0111 and NB-0124 are the defects. `merge.rs` holds the move, `transport.rs` the helper, and `append.rs` the guard.

**Choices made by the author.** `update-ref` with the old value is the compare-and-swap git offers for a local ref. Through the store's helper, it runs with the same isolated configuration as every other git command of the store.

**Stop conditions.**
- If a file running `git commit` in a test is outside `touches`, add the setting through the shared helper if it uses one; otherwise stop and say so in the report.
- If a change is needed outside `touches`, stop and say so.

**Notebook.** NB-0111 and NB-0124 are settled here; the reviewer proposes them fixed.

**Parallel work.** MIS-0036 changes `tests/cli/merge.rs` and `tests/cli/orchestrate.rs` for signals. This mission only changes their commit lines. The merge keeps both.
