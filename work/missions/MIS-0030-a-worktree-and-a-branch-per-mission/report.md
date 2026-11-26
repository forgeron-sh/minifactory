Blocked: the new `StoreError` variants that milestone 1 requires break six exhaustive matches in `minifactory-cli`, five of them in files outside `touches` and one in `drive.rs` beyond a visibility change; question: may the CLI's six matches get an arm for `WorktreeHeld` and `WorktreeDirty`, or must the store refuse through existing variants?

## What was built

Milestone 1 is written in the store crate. `crates/minifactory-store/src/worktree.rs` gives `Store::add_mission_worktree` and `Store::remove_mission_worktree`, returning `MissionWorktree { path, created }` and `Removal { path, removed }`. It runs `git worktree`, `git for-each-ref` and `git rev-parse` through the store's git helper (`git_output` widened to `pub(crate)`), and `git status --porcelain` in the worktree for the removal check. `error.rs` gains `WorktreeHeld` (path or branch held by something else, or a detached HEAD) and `WorktreeDirty` (first five files, then a count). `git worktree add` from a linked worktree through the store's `--git-dir` works: checked by hand and by the test that adds from inside a mission worktree.

Milestone 2 is not started.

## Why it is blocked

Adding the two variants makes `cargo check -p minifactory-cli` fail with E0004 in `diff.rs:110`, `drive.rs:204`, `failure.rs:44`, `init.rs:61`, `notebook.rs:184` and `read.rs:652`. Each matches `StoreError` without `_`, as `CLAUDE.md` requires, so each needs an arm. `diff.rs`, `failure.rs`, `init.rs`, `notebook.rs` and `read.rs` are not in `touches`. `drive.rs` is, but only to widen visibility (stop condition). The mission says both "new `StoreError` variants carry each refusal" and "a change needed outside `touches` is a stop condition", and the two cannot both hold. I stopped rather than edit those files.

Options, with my recommendation first:
1. Add the arms in the six files (about one line each, the same answer as the neighbouring store-side refusals: no fix, or "false" for `is_about_content`-style checks), and add `failure.rs` to `touches`. Cost: six one-line changes outside the original list.
2. Drop the new variants and refuse through `Rejected { command, reason }`. Cost: the refusals are no longer structured, which the mission asks for, and the CLI cannot name the files of a dirty worktree separately.

## State of the branch

The store crate builds, passes clippy with warnings denied, and its tests pass (166 in the `store` binary, run on the code commit; the 11 new `worktree` tests among them). The workspace does not build: `minifactory-cli` fails as above until the arms exist. Nothing of milestone 2 is in the branch.

Commits: tests `b31affb`, code `f17e94c`. The tests commit declares empty items that refuse every add; two tests (a path held by a plain folder, a worktree on another branch) passed against them because they assert a refusal, and still pass against the real code.

## Checklist, milestone 1 lines (store tests, `tests/store/worktree.rs`)

| Line | Test | Evidence |
| --- | --- | --- |
| First add: branch at base commit, worktree at the path, base, files, index and HEAD unchanged | `a_first_add_creates_the_branch_at_the_base_and_the_worktree` | failed on the empty items, passes |
| Second add same path; add after the branch moved keeps the branch | `a_second_add_returns_the_same_path_and_changes_nothing`, `an_add_after_the_branch_moved_keeps_the_branch_where_it_is` | failed then passes |
| Detached HEAD and plain-folder path refused, nothing made | `an_add_from_a_detached_head_is_refused_and_makes_nothing`, `a_path_held_by_a_plain_folder_is_refused_naming_the_path`, `a_path_held_by_a_worktree_on_another_branch_is_refused` | detached failed then passes; the two others pass on the empty items too, see above |
| Add from inside a mission worktree lands under the main root | `an_add_from_inside_a_mission_worktree_lands_under_the_main_root_from_its_branch` | failed then passes |
| Remove: refused with an uncommitted file; clean remove keeps the branch; no worktree succeeds | `a_remove_with_an_uncommitted_file_is_refused_and_leaves_the_file`, `a_clean_remove_deletes_the_worktree_and_keeps_the_branch`, `a_remove_with_no_worktree_succeeds_and_says_so` | failed then passes |
| `/.minifactory/` in `info/exclude`, main status clean | `an_add_excludes_the_local_folder_from_the_main_status` | failed then passes |

Every other checklist line (milestone 2, the workspace-wide checks, the five consecutive runs) is not covered.

## Commands

`cargo clippy -p minifactory-store --all-targets -- -D warnings`: clean. `cargo test -p minifactory-store`: 166 + 1 + 2 passed. `cargo check -p minifactory-cli`: 6 errors, listed above. The workspace-wide commands were not run.

## Decisions where the mission left room

- Where a path is held, a worktree on the mission's branch at the path counts as "exists"; the check compares canonical paths, so a symlinked temp directory does not hide it. If wrong: a second add would report a refusal instead of `exists`.
- Untracked directories are named by git as one entry (`dir/`) in the removal refusal. If wrong: the refusal names a folder, not each file.

## Assumptions that turned out false

The mission assumed the new variants fit inside `touches`. The CLI matches `StoreError` exhaustively in six files.

## Not done

Milestone 2 (the `worktree` command, drive restore in the worktree, the end-to-end tests), the `--remove` drive check, and the final workspace checks.

## Notebook candidates

None.
