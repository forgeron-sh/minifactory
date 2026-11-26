+++
id = "MIS-0030"
title = "worktree: a mission gets its own branch and worktree, with its drives restored there"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0020", "DEC-0021", "DEC-0022"]
context = ["CLAUDE.md", "work/decisions/DEC-0022-a-worktree-and-a-branch-per-mission.md", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/src/config.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/drive.rs"]
touches = ["crates/minifactory-store/src/lib.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-store/src/worktree.rs", "crates/minifactory-store/tests/store/worktree.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/worktree.rs", "crates/minifactory-cli/src/worktree/tests.rs", "crates/minifactory-cli/tests/cli/worktree.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/src/diff.rs", "crates/minifactory-cli/src/failure.rs", "crates/minifactory-cli/src/init.rs", "crates/minifactory-cli/src/notebook.rs", "crates/minifactory-cli/src/read.rs"]
drives = []
+++

## Objective

Under DEC-0022, each mission's code is written on its own branch, `minifactory/<MIS-ID>`, in its own git worktree at `.minifactory/worktrees/<MIS-ID>/`. Its sessions run there through `run`, with the mission's drives restored in that worktree. Today nothing creates either. `run` launches the agent in whatever directory it is started from, so every session writes into the human's working tree.

After this mission, `minifactory worktree <MIS-ID>`:
- creates the mission's branch and worktree, or finds them when they exist;
- restores the mission's drives in that worktree;
- prints the worktree's path.

`minifactory worktree <MIS-ID> --remove` removes the worktree and keeps the branch. The orchestrator will call the same functions before each session and after the merge. A human can already run `run` from inside the printed worktree: `run` opens the store from its working directory, and DEC-0020's drive saves then work in that worktree unchanged.

## Scope

**Out of scope.**
- The merge into the base and the checks before it (DEC-0022, DEC-0023): the next orchestrator mission.
- Pushing the mission branch to the authority: the orchestrator's mission.
- A `--dir` or `--worktree` option on `run`: the orchestrator starts `run` in the worktree, as a human does.
- Deleting the branch: DEC-0022 leaves it to the human.
- Any check of the mission's state (draft, ready, done): the orchestrator decides which missions get a worktree.

**Accepted risks.**
- A worktree removed by hand with `rm -rf`, leaving git's administrative entry, is not repaired here. The command fails with git's reason and the fix `git worktree prune`. This is accepted because DEC-0022 never removes a worktree by hand.

**Review focus.**
- A worktree created from the wrong commit: on a detached HEAD, or from a mission worktree instead of the base (milestone 1).
- An existing branch `minifactory/<MIS-ID>` reset or moved by a second call (milestone 1).
- `--remove` dropping uncommitted work or unsaved drive files in the worktree (milestone 1, milestone 2).
- The human's working tree changed by any of these commands: its files, its branch, its index (milestones 1 and 2).

## Milestones

1. **The store adds and removes a mission worktree, tests first.** A new module `crates/minifactory-store/src/worktree.rs`, declared in `lib.rs` (exists), gives `Store` two operations. Each runs git through the store's own helper in `transport.rs` (exists, reuse; widen it to `pub(crate)` if it is private).

   Adding a worktree for a mission `MIS-NNNN`:
   - The path is `<main worktree root>/.minifactory/worktrees/MIS-NNNN/`. The main worktree root is the parent of the common git directory, whichever worktree the store was opened in.
   - When the branch `minifactory/MIS-NNNN` does not exist, it is created at the commit of the current worktree's checked-out branch (the base). It is refused on a detached HEAD, with an error that says so.
   - When the branch exists, it is checked out as it is, never moved.
   - When the worktree already exists on that branch, nothing changes and its path is returned.
   - When the path is held by anything else (a folder that is not that worktree, or a worktree on another branch), it is refused, naming the path.
   - `/.minifactory/` is added to `info/exclude` through `exclude_local_dir` (exists, reuse).
   - It returns the path and whether the worktree was created.

   Removing the worktree of `MIS-NNNN`:
   - It is refused while the worktree has uncommitted changes (tracked or untracked, as `git status --porcelain` shows them, ignored files excluded), naming the first few files.
   - Otherwise it removes the worktree and keeps the branch.
   - It succeeds and reports so when no worktree exists.

   New `StoreError` variants carry each refusal. Store tests in `tests/store/worktree.rs`, written first, cover:
   - a first add, checking the branch's commit and the base branch unchanged;
   - a second add;
   - an add after the branch moved, where the branch is kept;
   - an add from a detached HEAD;
   - an add from inside a mission worktree, where the path is under the main root;
   - a path held by a plain folder;
   - remove with an uncommitted file, which is refused and leaves the file;
   - a clean remove, where the branch is kept;
   - remove with no worktree.

   In each test, the main worktree's `git status --porcelain` and `HEAD` are unchanged.

2. **`minifactory worktree`, end to end, tests first.** A new command `worktree <MIS-ID> [--remove]`, in `cli.rs` and `main.rs` (exist), with `--json`, is a human gate through `require_human` (exists in `actor.rs`, reuse), as `run` is. It is refused for a mission that does not exist, with no worktree made.

   After an add:
   - it restores into the worktree's `.minifactory/drives/<DRV-ID>` each drive the mission lists in its `drives`, as the human, with the store's `restore_drive` (exists) and the folder and marker rules of `cli/src/drive.rs` (exist, reuse) applied to a store opened in the worktree;
   - a cleaned drive is skipped with one warning naming it;
   - on a second add, a drive folder that already exists is left as it is, so unsaved files in it are never overwritten;
   - it prints the path, `created` or `exists`, and the drives restored.

   `--remove` is also refused when a drive folder in the worktree holds changes never saved (the check of `drive status`, which exists), naming the drive and the fix `minifactory drive save`.

   End-to-end tests in `tests/cli/worktree.rs`, written first, cover:
   - add with two drives, one saved and one never saved, giving their folders;
   - a second add, leaving a file written in a drive folder in place;
   - a cleaned drive, giving its warning;
   - a mission that does not exist;
   - an agent role, which is refused;
   - `run --dry-run` started inside the worktree, showing that the worktree's store is the repository's store;
   - `--remove` with an unsaved drive file, which is refused;
   - `--remove` after the drives are saved;
   - `--json` for an add and a remove.

## Checklist

- [ ] A first `worktree MIS-NNNN` creates the branch `minifactory/MIS-NNNN` at the base branch's commit and the worktree at `.minifactory/worktrees/MIS-NNNN/`, leaving the base branch, the main worktree's files, index and `HEAD` unchanged, shown by a store test that fails before the code.
- [ ] A second add returns the same path and changes nothing, and an add after the branch moved keeps the branch where it is, shown by store tests.
- [ ] An add on a detached HEAD, and an add over a path held by a plain folder, are refused with an error naming the cause, and no branch or worktree is made, shown by store tests.
- [ ] An add started inside a mission's worktree creates the new worktree under the main worktree's root, from that worktree's branch, shown by a store test.
- [ ] `--remove` with an uncommitted file is refused and leaves the file; a clean remove deletes the worktree and keeps the branch; a remove with no worktree succeeds, shown by store tests.
- [ ] After an add, each drive in the mission's `drives` is restored in the worktree's `.minifactory/drives/<DRV-ID>` (saved files present, never-saved drive an empty folder), and a cleaned drive is skipped with one warning, shown by end-to-end tests that fail before the change.
- [ ] A second add leaves a file written in an existing drive folder unchanged, shown by an end-to-end test.
- [ ] `--remove` is refused while a drive folder in the worktree holds unsaved changes, naming the drive and `minifactory drive save`, shown by an end-to-end test.
- [ ] The command is refused for an agent role (coder, reviewer, author, fixer as `MINIFACTORY_ROLE`) and for a mission that does not exist, with nothing created, shown by end-to-end tests.
- [ ] `run --dry-run` started inside the worktree finds the repository's mission and plans the launch, shown by an end-to-end test.
- [ ] `--json` prints the path, `created` or `exists` and the drives restored for an add, and the removal for a remove, shown by end-to-end tests.
- [ ] `/.minifactory/` is in `info/exclude` after an add, so the main worktree's `git status` does not list the new worktree, shown by a store test.
- [ ] Preserved behaviour: the existing tests of `drive`, `run` and the store pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `worktree` store and end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0022 is the design.
- `transport.rs` holds the store's git helper: the same isolated configuration (no hooks, no maintenance, no prompt) suits `git worktree` and `git branch`.
- `config.rs` holds `discover`, `workdir`, `common_dir` and `exclude_local_dir`.
- `cli/src/drive.rs` holds the drive folder, its marker and the unsaved-changes check, to reuse rather than copy.
- `run.rs` shows the human gate and how `run` opens the store from its directory.
- `tests/cli/drive.rs` shows how the end-to-end tests make missions with drives.

**Choices made by the author.**
- `git worktree` through the store's git helper, not gix: gix does not create worktrees, and the helper already isolates the user's configuration.
- An existing branch is never moved: it holds the mission's commits, and moving it would drop them.
- An existing drive folder is left alone on a second add: the orchestrator calls add before every session, and a restore over unsaved files would lose them.
- The main worktree's root, not the current one, so an add from inside a mission worktree does not nest worktrees.

**Stop conditions.**
- If `git worktree add` cannot run through the store's helper, as its `--git-dir` from a linked worktree, without a change outside `touches`, stop and say so in the report.
- `cli/src/drive.rs` is in `touches` only to widen the visibility of its folder, marker and unsaved-changes helpers to `pub(crate)`; any other change to it is a stop condition.
- If a change is needed outside `touches`, stop and say so.

**Parallel work.** MIS-0028 changes `run.rs`, the model's sessions and `shown.rs`; this mission touches none of them. `tests/cli/main.rs` gains one `mod` line here and may gain one in MIS-0028; the merge keeps both.

Widened on 2026-11-26 at the coder's question: the new `StoreError` variants break exhaustive matches in `diff.rs`, `drive.rs`, `failure.rs`, `init.rs`, `notebook.rs` and `read.rs` of `minifactory-cli`. Each of these files joins `touches` for one arm per new variant, with no other change. The author missed this search, which the write-mission self-check requires.
