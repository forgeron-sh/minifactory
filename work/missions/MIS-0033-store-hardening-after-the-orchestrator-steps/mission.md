+++
id = "MIS-0033"
title = "store: every push removes cleaned content from the authority, the base move runs no hook, and the worktree helpers are shared"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0014", "DEC-0022", "DEC-0024"]
context = ["CLAUDE.md", "work/notebook/NB-0074-push-clean-deletes-the-content-ref-on-the-authorit.md", "work/notebook/NB-0105-an-abandoned-push-can-land-cleaned-content.md", "work/notebook/NB-0107-a-failed-deletion-after-a-push-is-not-retried.md", "work/notebook/NB-0110-the-base-move-runs-the-repository-s-receive-hooks.md", "work/notebook/NB-0112-merge-repeats-helpers-of-worktree-and-checks.md", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/src/merge.rs", "crates/minifactory-store/src/worktree.rs"]
touches = ["crates/minifactory-store/src/transport.rs", "crates/minifactory-store/src/merge.rs", "crates/minifactory-store/src/worktree.rs", "crates/minifactory-store/tests/store/sync.rs", "crates/minifactory-store/tests/store/clean.rs", "crates/minifactory-store/tests/store/merge.rs", "crates/minifactory-cli/src/checks.rs", "crates/minifactory-cli/src/merge.rs"]
drives = []
+++

## Objective

Four notebook notes from MIS-0027 and MIS-0031 share one cause each, and each has a small fix.

**Cleaned content.** DEC-0014 says a clean deletes a drive's content "here and on the authority". Three paths leave the content on the authority after a clean that reported success:
- another clone pushes the content between the clean's fetch and its push (NB-0074);
- the `git push` that `run` abandons at its exit lands after the clean (NB-0105);
- a deletion after a push fails, and no later push retries it (NB-0107).

Today only a `sync` after a fetch repairs this.

**The base move.** When the base is checked out nowhere, `merge` moves it with a push from the repository to itself. That push runs the repository's receive hooks, while the rest of the store runs none (NB-0110).

**Duplicated helpers.** `merge.rs` in the store, and `merge.rs` and `checks.rs` in the CLI, repeat helpers of `worktree.rs` and `checks.rs`, because those files were outside MIS-0031's `touches` (NB-0112).

After this mission:
- Every `Store::push` and every `push_clean` ends with the authority holding no content ref of a drive cleaned in the local store, whatever path put it there.
- The base move runs no hook.
- Each helper exists once.

## Scope

**Out of scope.**
- NB-0111 (the wording of the ref guard test): a question of which places may write `refs/heads/`, left to the human.
- The abandoned `git push` itself (NB-0105): it still runs after `run` exits. This mission makes the next push or clean remove what it lands, instead of stopping it.
- `sync`: it already deletes the authority's cleaned content after its fetch, and stays unchanged.
- Any change to what a push sends: the snapshot, compare-and-swap, atomicity and the lock rule of MIS-0027 stay.

**Accepted risks.**
- Between a leak and the next push, clean or sync of this clone, the authority holds content that is cleaned here. The window is bounded by the clone's next push. `run` pushes at each heartbeat and at its end.

**Review focus.**
- Content of a drive that is not cleaned deleted on the authority (milestone 1).
- A deletion that runs while a clean is in progress, or that hides the push's own error (milestone 1).
- A hook of the repository still run by the base move, or the fast-forward path changed (milestone 2).
- A behaviour change hidden in the sharing of helpers (milestone 2).

## Milestones

1. **Every push removes the authority's cleaned content, tests first.** In `transport.rs` (exists), the deletion after a push changes rule. Today `delete_cleaned_sent` deletes on the authority only the cleaned content refs among those the push sent. Now it covers the content ref of every drive cleaned in the local store that the authority holds, whatever this push sent. It keeps its one `ls-remote` and its one atomic deleting push, under the store lock, as today.
   - `Store::push` runs it after its push, whether the push succeeded or failed.
   - `push_clean` runs it after its event push, in place of its deletion conditioned on the fetch's tracking ref (`tracking_ref`).
   - When the push and the deletion both fail, the error returned is the push's, and the deletion's reason is appended to it.
   - When only the deletion fails, its error is returned as today.

   Store tests, written first, in `tests/store/sync.rs` and `tests/store/clean.rs`:
   - **NB-0074's race:** a drive's content pushed by another clone after the clean's fetch. After `push_clean` the authority has no content ref. The window is forced by a `pre-receive` hook on the authority that sleeps, as MIS-0027's tests do.
   - **NB-0107:** a deletion that fails once (the authority refuses it through a hook), then a later `Store::push` with nothing new, which deletes the content.
   - **NB-0105's leak, in effect:** content of a drive cleaned locally, created on the authority behind the store's back with plain `git push`, is gone after the next `Store::push`.
   - A drive that is not cleaned keeps its content on the authority.
   - Both errors in one message when the push and the deletion fail.

   Every existing assertion of `sync.rs` and `clean.rs` holds.

2. **The base move runs no hook, and the helpers are shared, tests first.**
   - **No hook.** In the store's `merge.rs` (exists), the push to itself that moves a base checked out nowhere runs `receive-pack` with `core.hooksPath=/dev/null`, as NB-0110 verified with `--receive-pack`.
   - **Shared store helpers.** The main worktree root, the mission worktree path, the worktree listing and the uncommitted-changes check exist once, in the store's `worktree.rs` (exists), `pub(crate)`, and `merge.rs` uses them. The second git runner of `merge.rs` (`run_in`) is replaced by the store's helper of `transport.rs` given a working directory, with the same isolated configuration as every other git command of the store.
   - **Shared CLI helpers.** In the CLI, the checks file's path and the log tail exist once, in `checks.rs` (exists), `pub(crate)`, and `merge.rs` uses them.

   Tests, written first:
   - a store test in `tests/store/merge.rs` with a failing `pre-receive` in the repository: the base move succeeds and the hook leaves no trace;
   - the same with a failing `post-merge` hook on the fast-forward path: it succeeds too.

   The existing `merge`, `worktree` and `checks` tests keep their assertions.

## Checklist

- [ ] After `push_clean`, the authority holds no content ref of the cleaned drive when another clone pushed that content between the clean's fetch and its push (NB-0074), shown by a store test that fails before the change.
- [ ] A deletion that failed once is done by the next `Store::push` of this clone, even with nothing new to send (NB-0107), shown by a store test that fails before the change.
- [ ] Content of a locally cleaned drive placed on the authority outside the store is removed by the next `Store::push` (NB-0105), shown by a store test that fails before the change.
- [ ] Content of a drive that is not cleaned is never deleted on the authority by a push or a clean, shown by a store test.
- [ ] When the push and the deletion both fail, the error is the push's, with the deletion's reason added, shown by a store test.
- [ ] The base move to a base checked out nowhere succeeds with a failing `pre-receive` hook in the repository, which does not run, shown by a store test that fails before the change.
- [ ] The fast-forward path succeeds with a failing `post-merge` hook in the repository, shown by a store test.
- [ ] The main root, the mission worktree path, the worktree listing, the uncommitted check, the checks file path and the log tail each have one definition, and `merge.rs` has no git runner of its own, shown by reading the code at the reviewed head.
- [ ] Preserved behaviour: the existing tests of `sync`, `clean`, `merge`, `worktree`, `checks` and `run` pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the store `sync::`, `clean::` and `merge::` tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** The five notes are the defects and their proposed fixes. `transport.rs` holds `Store::push`, `push_clean`, `delete_cleaned_sent` and the git helper. `merge.rs` and `worktree.rs` hold the duplicated helpers.

**Choices made by the author.**
- One rule at every push and every clean, rather than a fix per path: it covers the three leaks and any other path that lands cleaned content, at the cost of one `ls-remote` per push. MIS-0027 already pays that cost after a push that sent cleaned content.
- The push's error comes first: it is the one `run`'s warning is about.

**Stop conditions.**
- If the deletion cannot run in `push_clean` without changing what `clean` reports to the CLI, stop and say so in the report.
- If a change is needed outside `touches`, stop and say so.

**Notebook.** NB-0074, NB-0105, NB-0107, NB-0110 and NB-0112 are settled here; the reviewer proposes them `fixed`. NB-0111 stays open.
