+++
id = "MIS-0031"
title = "merge: a done mission's branch is merged into the base in a temporary worktree, checked, and the base moved"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0021", "DEC-0022", "DEC-0023", "DEC-0024"]
context = ["CLAUDE.md", "work/decisions/DEC-0022-a-worktree-and-a-branch-per-mission.md", "work/decisions/DEC-0023-the-repository-names-its-checks.md", "work/decisions/DEC-0024-the-base-moves-by-fast-forward-in-a-clean-tree.md", "crates/minifactory-store/src/worktree.rs", "crates/minifactory-cli/src/worktree.rs", "crates/minifactory-cli/src/checks.rs", "crates/minifactory-cli/tests/cli/worktree.rs"]
touches = ["crates/minifactory-store/src/lib.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-store/src/merge.rs", "crates/minifactory-store/tests/store/merge.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/src/merge/tests.rs", "crates/minifactory-cli/tests/cli/merge.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/src/diff.rs", "crates/minifactory-cli/src/drive.rs", "crates/minifactory-cli/src/failure.rs", "crates/minifactory-cli/src/init.rs", "crates/minifactory-cli/src/notebook.rs", "crates/minifactory-cli/src/read.rs"]
drives = []
+++

## Objective

Under DEC-0022 a mission's code lives on `minifactory/<MIS-ID>`, in its own worktree (MIS-0030). When the mission is done, the orchestrator merges that branch into the base in a temporary worktree, runs the repository's checks there (DEC-0023, MIS-0029), and moves the base only if both succeed. DEC-0024 says how the base moves when it is checked out. Nothing does this today.

After this mission, `minifactory merge <MIS-ID>`, run by the human from a worktree on the base branch:
- merges the mission's branch with a merge commit in a temporary worktree;
- runs the checks of the merged result;
- moves the base by the rules of DEC-0024;
- removes the mission's worktree.

It stops at the first failure, with the base unchanged and the evidence kept. The orchestrator will call the same function after a `valid` verdict.

## Scope

**Out of scope.**
- The orchestrator loop, and the inbox item DEC-0022 and DEC-0024 ask for when a merge stops: the orchestrator mission. Here the failure is the command's error, with the same facts the item will carry.
- Pushing the base or the mission branch to the authority (DEC-0022): the orchestrator mission.
- Copying the check logs into the mission's drive (DEC-0023): the orchestrator mission. Here the logs stay in the kept temporary worktree.
- Deleting the mission branch: DEC-0022 leaves it to the human.
- Rebasing or squashing: DEC-0022 asks for a merge commit.

**Accepted risks.**
- The base moved by another process between the merge and the move is refused, not retried. The human runs `merge` again. Accepted because one session runs at a time (DEC-0021).
- A temporary worktree kept after a failure stays until the next `merge` of that mission or a manual `git worktree remove`. Accepted because it is the evidence of the failure.

**Review focus.**
- The base moved after a conflict, a failing check, a missing `checks.toml`, or a dirty base worktree (milestones 1 and 2).
- A base worktree with changes touched in any way (DEC-0024), its untracked files included (milestone 1).
- A fast-forward that is not one: the base tip changed between the merge and the move (milestone 1).
- The mission's worktree removed while it holds uncommitted work or unsaved drive files (milestone 2).
- A mission that is not `done` merged (milestone 2).

## Milestones

1. **The store merges and moves the base, tests first.** A new module `crates/minifactory-store/src/merge.rs`, declared in `lib.rs` (exists), gives `Store` the git steps. It runs git through the store's helper in `transport.rs` (exists, reuse) and the worktree paths of `worktree.rs` (exists, reuse).

   Preparing a merge for mission `MIS-NNNN` onto the base:
   - The base is the branch checked out in the worktree the store was opened in. It is refused when HEAD is detached, and when the branch is itself a `minifactory/` branch.
   - It is refused when `minifactory/MIS-NNNN` does not exist.
   - When the mission's branch is already an ancestor of the base, nothing is done and the store returns "already merged".
   - Otherwise it creates a temporary worktree at `<main root>/.minifactory/worktrees/merge-MIS-NNNN/`, detached at the base's tip, after removing a temporary worktree left there by an earlier merge. In it, it makes a merge commit of the mission's branch (never a fast-forward), with the message `Merge MIS-NNNN into <base>`.
   - On a conflict, it aborts the merge, keeps the temporary worktree, and returns the conflicting paths. The base is not moved.
   - On success, it returns the merge commit, the base's tip it started from, and the temporary worktree's path.

   Moving the base to a merge commit, with the tip it started from:
   - When the base is checked out in no worktree, its ref is updated only if it still points at that tip (compare and swap).
   - When the base is checked out in a worktree, that worktree must have no change, tracked or untracked, ignored files aside. The worktree is then fast-forwarded as `git merge --ff-only <commit>` there.
   - A dirty worktree, or a tip that moved, is refused with an error naming the worktree, the changed paths (the first few) or the moved tip, and the merge commit. Nothing is changed.

   New `StoreError` variants carry each refusal. They get one arm each in the exhaustive matches of `diff.rs`, `drive.rs`, `failure.rs`, `init.rs`, `notebook.rs` and `read.rs` of `minifactory-cli` (in `touches` for those arms only), in this milestone.

   Store tests in `tests/store/merge.rs`, written first, cover:
   - a clean merge and its commit's two parents and message;
   - an already merged branch;
   - a conflict, where the base is unchanged and the paths are returned;
   - a detached HEAD;
   - a base that is a `minifactory/` branch;
   - a missing mission branch;
   - a move with the base checked out nowhere;
   - a move in a clean worktree, where its files follow;
   - a move in a worktree with a modified file, and with an untracked file, both refused with the worktree untouched;
   - a move after the base moved, which is refused;
   - a leftover temporary worktree, which is replaced.

2. **`minifactory merge`, end to end, tests first.** A new command `merge <MIS-ID>`, in `cli.rs` and `main.rs` (exist), with `--json`. It is a human gate through `require_human` (exists, reuse). It is refused for a mission that does not exist, or whose state is not `done`, naming the state, before any git step.

   Then the steps run in order, and the first failure stops the run:
   1. The prepare step of milestone 1.
   2. The checks of the merged result. They are read from `.minifactory/checks.toml` in the temporary worktree with `checks::parse` and run there with `checks::run_all` (exist, reuse; `checks::run` shows the reading and the signals). A missing file is refused as `minifactory checks` refuses it. On the first check that does not pass, the failure names the check, its result, the last 20 lines of its log, and the log's path in the kept temporary worktree.
   3. The move of the base (milestone 1).
   4. The removal of the temporary worktree.
   5. The removal of the mission's worktree with the rules of `minifactory worktree --remove` (exists, reuse). When that removal is refused (uncommitted work or unsaved drive files), the merge still succeeds, and one warning names the reason and keeps the worktree.

   The output names the base, the merge commit, each check's result, and whether the mission's worktree was removed. "Already merged" exits 0 and changes nothing.

   End-to-end tests in `tests/cli/merge.rs`, written first, under `#[cfg(unix)]`, cover:
   - a done mission whose worktree has one commit, with `checks.toml` holding one passing check: the base advances, the commit is there, and both worktrees are gone;
   - the same with a failing check: the base is unchanged, the failure shows the check and its log lines, and the temporary worktree is kept;
   - no `checks.toml` in the merged result: refused, base unchanged;
   - a conflict: refused with its paths, base unchanged;
   - a dirty base worktree: refused, base and its files unchanged;
   - a mission in `review`: refused before any git step, no temporary worktree;
   - an agent role: refused;
   - a mission worktree with an unsaved drive file: the merge succeeds with one warning, and the worktree is kept;
   - already merged: exit 0, nothing changed;
   - `--json` of a success and of a failing check.

## Checklist

- [ ] A clean merge makes a merge commit whose parents are the base's tip and the mission's branch, with the message `Merge MIS-NNNN into <base>`, in the temporary worktree, shown by a store test that fails before the code.
- [ ] A conflict, a detached HEAD, a base that is a `minifactory/` branch, and a missing mission branch are each refused with the base unchanged, shown by store tests.
- [ ] The base moves by compare and swap when checked out nowhere, and by fast-forward when checked out in a clean worktree, whose files then match the merge commit, shown by store tests.
- [ ] A base worktree with a modified file, and one with an untracked file, are refused with their files and the base unchanged, shown by store tests.
- [ ] A base tip that moved between the merge and the move is refused with nothing changed, shown by a store test.
- [ ] `merge` of a done mission with one passing check advances the base to a merge commit holding the mission's commit, and removes the temporary and the mission's worktrees, shown by an end-to-end test that fails before the change.
- [ ] `merge` with a failing check, a missing `checks.toml`, a conflict, or a dirty base worktree leaves the base unchanged and names the cause; after a failing check the temporary worktree and its log are kept, shown by end-to-end tests.
- [ ] `merge` of a mission whose state is not `done` (shown for `review`) and `merge` by an agent role are refused before any git step, shown by end-to-end tests.
- [ ] A mission worktree with unsaved drive files is kept with one warning after a successful merge, shown by an end-to-end test.
- [ ] An already merged mission exits 0 and changes nothing, shown by store and end-to-end tests.
- [ ] `--json` gives the base, the merge commit, the checks' results and the worktree removal for a success, and the failing check for a failure, shown by end-to-end tests.
- [ ] Preserved behaviour: the existing tests of `worktree`, `checks` and the store pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `merge` store and end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0022, DEC-0023 and DEC-0024 are the design.
- `store/src/worktree.rs` and `cli/src/worktree.rs` (MIS-0030) hold the worktree paths, the clean check of `--remove` and the drive checks to reuse.
- `cli/src/checks.rs` (MIS-0029) holds `parse` and `run_all`.
- `tests/cli/worktree.rs` shows how end-to-end tests make a mission, its branch and its worktree.

**Choices made by the author.**
- Only a `done` mission merges. `done` follows a `valid` verdict, or a human's resolve (DEC-0021).
- The temporary worktree is kept after a failure, so the human sees the conflict or the check's log where it happened.
- A refused removal of the mission's worktree does not undo a merge that already moved the base. It warns, because the base move is the outcome and the worktree holds work the human must see.
- A leftover temporary worktree is replaced. It only ever holds a merge that did not land.

**Stop conditions.**
- If the base's worktree cannot be found through git, as `git worktree list --porcelain` shows it, without a change outside `touches`, stop and say so in the report.
- If a new `StoreError` variant breaks an exhaustive match in a file not listed in `touches`, stop and say so.
- If any other change is needed outside `touches`, stop and say so.

**Notebook.** NB-0102 (`run_all` takes checks not built by `parse`) applies: this mission builds checks only through `parse`. Leave the note open.
