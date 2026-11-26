# Review of MIS-0031

**Reviewed head:** `a441367` (branch `claude/mis-0031-merge`, code at `5184657`). Lane: full. First review.

**Verdict: valid.** No blocking finding. No chores.

The two rulings the coder names are accepted:

1. **Compare and swap by `git push --force-with-lease` to the repository itself.** It is atomic (receive-pack checks the old value under the ref lock; 20 rounds of two concurrent moves gave exactly one winner and one `BaseMoved` each), and it writes only `refs/heads/<base>` (with `push.followTags`, `remote.pushDefault=origin` and `push.default=matching` set, no other ref of the repository and no ref of the authority changed). It does **not** fully honour the isolation of the store's git helper: the local transport drops the `-c` options before it starts `receive-pack`, so the repository's receive-side hooks (`pre-receive`, `update`, `reference-transaction`, `post-receive`, `post-update`) run during the move. A refusing hook makes the move fail with nothing changed, so no mission line is false and nothing is lost: a note (N1), with a one-line fix verified below. The guard test the push sidesteps matches text, and `worktree.rs` (MIS-0030) already writes branches outside `write.rs`; the guard is about the store's own refs, so the base move does not break its intent (N2).
2. **Private helpers duplicated.** `main_root`, `mission_path`, `worktrees` and `uncommitted` of store `worktree.rs` are private to that module, and `checks.rs` keeps its file name and log tail private; sharing them needs edits outside `touches`, which CLAUDE.md forbids. Duplication is the smaller cost. A note for a later mission (N3).

## Commands at `a441367`

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 237, store 185, cli unit 117, cli end to end 308 passed and 1 ignored, others 1 and 2; 0 failed.
- Five runs in a row: store `merge::` 18 passed each time (1.81 to 2.45 s); cli `merge::` 13 passed each time (2.25 to 2.75 s).

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Clean merge: two parents, message, temporary worktree, fails before the code | store `a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree`, `a_merge_that_could_fast_forward_still_makes_a_merge_commit` | covered; failed on the stubs at `7de516d` |
| Conflict, detached HEAD, `minifactory/` base, missing branch refused, base unchanged | store `a_conflict_returns_its_paths_keeps_the_worktree_and_leaves_the_base`, `a_detached_head_is_refused`, `a_base_that_is_a_mission_branch_is_refused`, `a_missing_mission_branch_is_refused` | covered |
| Move by CAS checked out nowhere, by fast-forward in a clean worktree, files follow | store `a_base_checked_out_nowhere_moves_by_compare_and_swap`, `a_clean_worktree_is_fast_forwarded_and_its_files_follow` | covered |
| Modified and untracked file refused, files and base unchanged | store `a_worktree_with_a_modified_file_is_refused_and_untouched`, `a_worktree_with_an_untracked_file_is_refused_and_untouched` | covered |
| Moved tip refused, nothing changed | store `a_moved_tip_with_the_base_checked_out_is_refused`, `a_base_checked_out_nowhere_whose_tip_moved_is_refused` | covered |
| Done mission, one passing check: base advances, both worktrees removed, fails before | cli `a_done_mission_with_a_passing_check_is_merged_and_both_worktrees_are_removed` | covered; failed on the stub at `9a59445` |
| Failing check, missing `checks.toml`, conflict, dirty base: base unchanged, cause named, log kept | cli `a_failing_check_leaves_the_base_and_keeps_the_worktree_and_its_log`, `a_missing_checks_file_is_refused_and_the_base_is_unchanged`, `a_conflict_is_refused_with_its_paths_and_the_base_is_unchanged`, `a_dirty_base_worktree_with_an_untracked_file_is_refused_and_untouched`, `a_dirty_base_worktree_with_a_modified_file_is_refused_and_untouched` | covered |
| Not done (`review`) and agent role refused before any git step | cli `a_mission_in_review_is_refused_before_any_git_step`, `an_agent_role_is_refused_with_nothing_made` | covered |
| Unsaved drive file: worktree kept, one warning | cli `an_unsaved_drive_file_keeps_the_mission_worktree_with_one_warning` | covered |
| Already merged: exit 0, nothing changed | store `an_already_merged_branch_is_reported_and_nothing_is_made`, cli `an_already_merged_mission_exits_0_and_changes_nothing` | covered |
| `--json` of a success and of a failing check | cli `json_of_a_success_gives_the_base_the_commit_the_checks_and_the_removal`, `json_of_a_failing_check_gives_the_failing_check_and_the_error` | covered |
| Preserved behaviour | workspace run above; no existing test changed | covered |
| fmt, clippy, tests, five runs | commands above | covered |
| Report maps each line | `report.md`, Checklist | covered |

## Full lane

- **New tests on the code before the change** (worktrees outside the repository, own build directories): at `7de516d` the 18 store `merge::` tests compile and all fail; at `9a59445` the 13 cli `merge::` tests and the 3 unit tests compile and all fail. Each tests commit compiles alone.
- **Changed tests.** No existing test changed: the only edits to existing test files are the `mod merge;` lines in both `main.rs`. In `5184657` the coder changed one of their own new tests (the cli conflict test) from comparing the whole worktree list to comparing the tip and status and asserting the temporary worktree is kept; the mission asks for that worktree to be kept, so this is a corrected setup, not a weakened assertion.
- **Attacks** (scratch crate depending on the store by path, real threads, git 2.43.0):
  - CAS race, base checked out nowhere, two missions prepared from the same tip and moved by two threads, 20 rounds: exactly one `Ok` and one `BaseMoved` every round (wins 11 and 9). Holds.
  - Other refs and the authority: with an `origin` authority, `push.followTags=true`, `remote.pushDefault=origin`, `push.default=matching`, an annotated tag: no ref of the repository other than the base and no ref of the authority changed. Holds.
  - Receive-side hooks: six failing hooks in `.git/hooks`; the move is refused with `! [remote rejected] ... (pre-receive hook declined)`, nothing changed. The hook ran: N1.
  - Dirty base worktree, five more shapes (staged new file, deleted tracked file, untracked file in a new directory, name with spaces, mode change in the index): each refused with `BaseDirty`, status and tip unchanged. Holds.
- **Bypass of the public API.** `move_base` takes a `PreparedMerge` with public fields, so a caller can hand it any commit and tip; the CAS still holds on the tip given, and the only caller is `merge::run`, which uses what `prepare_merge` returned. A caller built to defeat its own gate: no finding.

## Process checks

- Tests before code in both milestones (`7de516d` before `d3aab76`, `9a59445` before `5184657`).
- Every changed file is in `touches`, or the mission's folder. The six cli files listed for error arms got one arm each and nothing else.
- No dependency added (no `Cargo.toml` or `Cargo.lock` change).
- No `unwrap`, `panic`, `let _ =` or `#[allow]` outside tests in the new code; matches on `Verdict` are exhaustive; the one `matches!` on `StoreError` (conflict gets its own fix line) is safe for every other variant.

## Notebook candidates

```markdown
+++
id = "NB-0110"
status = "open"
source = "MIS-0031 review 1, note 1"
file = "crates/minifactory-store/src/merge.rs"
commit = "a441367"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`move_base`, when the base is checked out nowhere, pushes the repository to itself. The local transport does not pass the `-c core.hooksPath=/dev/null` of the store's helper to `receive-pack`, so the repository's own `pre-receive`, `update`, `reference-transaction`, `post-receive` and `post-update` hooks run during the move, while the fast-forward path and the rest of the store run none. Reproduced with a failing `pre-receive` in `.git/hooks`: the move is refused (`pre-receive hook declined`) with nothing changed; a hook with side effects would run them. Not blocking: no mission line is false and the refusal is safe. The receive-side hooks of a working repository are rare.

Fix in one line: add `--receive-pack=git -c core.hooksPath=/dev/null receive-pack` to the push; verified by hand that the move then succeeds with the failing hook in place. Plus one store test with a failing `pre-receive`.
```

```markdown
+++
id = "NB-0111"
status = "open"
source = "MIS-0031 review 1, note 2"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "a441367"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`nothing_writes_a_ref_but_the_one_transaction` matches the text `update-ref` and gix calls, so `merge.rs` moves the base with a push to itself, and `worktree.rs` creates branches with `worktree add -b`: both write refs outside `write.rs` and pass the guard by their wording. The guard's intent is the store's own `refs/minifactory/` refs, which neither touches, but nothing says so.

A later mission, or a decision for the human: say that the guard covers `refs/minifactory/` only, and name the places that may write `refs/heads/` (worktree creation, the base move), so `merge.rs` can use `git update-ref <ref> <new> <old>` with hooks off. Small.
```

```markdown
+++
id = "NB-0112"
status = "open"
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
```

## Notebook upkeep

The mission touched `lib.rs`, `error.rs` and six cli files only to add the new variants and their arms. The open notes on those files (NB-0029, NB-0046, NB-0048, NB-0059, NB-0060, NB-0066, NB-0070, NB-0071, NB-0072, NB-0075, NB-0077) are about other code and stay open. NB-0102 stays open, as the mission says: `merge` builds its checks only through `parse`.
