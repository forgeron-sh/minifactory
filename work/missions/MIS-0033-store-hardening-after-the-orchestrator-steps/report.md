# MIS-0033 report

Complete: 11 of 11 checklist lines covered; format, lint and tests pass on the code commit 5ca98c6 (this report is committed after it).

## What was built

**Milestone 1** (`transport.rs`). `delete_cleaned_sent` is now `delete_cleaned_locked`: it takes no list of sent drives and covers the content ref of every drive cleaned in the local store that the authority holds, with one `ls-remote` and one atomic deleting push. `Store::push` runs it after its push, success or failure, through `delete_cleaned`, which takes the store lock; it also runs when there is nothing to send. `push_clean` calls the `_locked` form (`clean_drive` already holds the lock) in place of the deletion conditioned on `tracking_ref`. `snapshot_refspecs` no longer returns the drives it sent. When both fail, `both_failed` returns the push's error with `; the deletion of cleaned content on the authority also failed: <reason>` appended; when only the deletion fails, its error is returned as before.

**Milestone 2.** `move_base` pushes to itself with `--receive-pack=git -c core.hooksPath=/dev/null receive-pack`. The git runner of `transport.rs` takes a working directory (`git_output_in`, with extra `-c` pairs), so `run_in` and `Ran` are gone from the store's `merge.rs`. `worktree.rs` owns `main_root`, `worktree_path(name)` (the mission path and `merge-<MIS>` both use it), `worktrees`, `worktree_at`, `uncommitted` and `NAMED`, all `pub(crate)`. In the CLI, `checks::FILE` and `checks::tail` are `pub(crate)` and `merge.rs` uses them.

## Checklist

| Line | Test | Evidence |
| --- | --- | --- |
| NB-0074 race | `clean::content_another_clone_pushes_after_the_clean_fetched_is_deleted_by_the_clean` (pre-receive hook sleeps on the clean's event push; another clone pushes the content meanwhile) | fails on old code, passes |
| NB-0107 retry | `sync::a_deletion_that_failed_once_is_done_by_the_next_push_with_nothing_new` | fails on old code, passes |
| NB-0105 leak | `sync::a_push_deletes_content_put_on_the_authority_behind_the_stores_back` (plain `git push` of the cleaned content) | fails on old code, passes |
| Uncleaned content kept | `sync::a_push_keeps_the_content_of_a_drive_that_is_not_cleaned`, `clean::a_clean_keeps_the_content_of_the_drives_that_are_not_cleaned` (two drives, one cleaned, through a clean and a later push) | pass on old and new code: they guard preserved behaviour |
| Both errors | `sync::a_push_and_a_deletion_that_both_fail_report_the_push_first_and_the_deletion_after` | fails on old code, passes |
| Base move, no hook | `merge::the_base_move_runs_no_hook_of_the_repository` (failing pre-receive, update, post-receive, post-update, each leaving a trace file) | fails on old code, passes |
| Fast-forward, no hook | `merge::the_fast_forward_runs_no_hook_of_the_repository` (post-merge, pre-merge-commit, reference-transaction) | passes on old code too: guards preserved behaviour |
| One definition of each helper | read the diff: `main_root`, `worktree_path`, `worktrees`, `uncommitted` in `worktree.rs`; `FILE`, `tail` in `checks.rs`; `grep -n "Command::new" crates/minifactory-store/src/merge.rs` finds nothing | read at 5ca98c6 |
| Preserved behaviour | existing `sync`, `clean`, `merge`, `worktree`, `checks`, `run` tests, no assertion changed | workspace run below |
| fmt, clippy, test | commands below | `sync::`, `clean::`, `merge::` 52 tests, five runs in a row, all pass |
| Report | this table | |

## Commands on 5ca98c6

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli unit 117, cli integration 308 (1 ignored, as before), model 237, store 193, store extra tests 3, all passed.
- `cargo test -p minifactory-store --test store -- sync:: clean:: merge::` five times: 52 passed each time.

## Tests against the code before the change

Worktree outside the repository, tests commit 4a75527 with the store sources of 51733b0, own build directory. Failed there: the five tests marked "fails on old code" above. Passed there: the two tests marked "guard preserved behaviour". The both-errors test was reworded after that commit (0e1de00): git's stderr carries no ref names, so it judges the sentence, not the refs. Its first version also failed on old code.

## Commits that changed tests

None of the existing tests changed. 0e1de00 changed my own new test, as said above.

## Decisions where the mission left room

- A push or deletion error that is not a `Rejected` (a spawn failure) is turned into a `Rejected` for the "both failed" message, so the deletion's reason has somewhere to go. Cost if wrong: the variant of a double failure is `Rejected` instead of `Transport`.
- `--no-optional-locks` is added only to commands run in a worktree (`git_output_in`), where it was already used, not to the store's other commands.
- The merge's own reason, and the `diff` fallback: a failed `git merge` now reports git's `error:`/`fatal:` lines of stderr (the store's `reason`), not the last line of stderr or stdout; a `diff` that fails is treated as no conflict list, as before. Cost if wrong: a different wording of an unusual merge failure; the conflict path is unchanged and tested.
- `crates/minifactory-cli/src/merge.rs` keeps a `#[cfg(test)] use std::path::Path;`: its tests (`merge/tests.rs`, outside `touches`) get `Path` through `super::*`. Editing that file would have left `touches`.

## Assumptions that turned out false

None.

## Not done

NB-0111 and the abandoned `git push` of NB-0105 itself, as the mission says. No contract or notes files were written in the mission folder: this report carries the mapping.

## Notebook candidates

None.
