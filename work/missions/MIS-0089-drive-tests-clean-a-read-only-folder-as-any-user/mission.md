+++
id = "MIS-0089"
title = "Tests: the drive tests of MIS-0085 clean a read-only drive folder as any user"
status = "ready"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0047"]
context = ["CLAUDE.md", "crates/minifactory-cli/tests/cli/drive.rs", "work/missions/MIS-0085-drives-have-four-scopes-and-an-active-initiative-has-its-drive/report.md", "work/missions/MIS-0072-a-coder-after-a-reviewer-gets-a-writable-drive/report.md"]
touches = ["crates/minifactory-cli/tests/cli/drive.rs"]
drives = []
+++

## Objective

The CI of the pull request carrying MIS-0085 (head 0fb525d, job 143193619857) fails on three tests it added in `crates/minifactory-cli/tests/cli/drive.rs`: `a_session_drive_is_saved_from_its_session_only`, `an_initiative_drive_is_saved_by_the_human_the_author_and_a_reviewer_of_its_initiative` and `a_project_and_a_mission_drive_do_not_read_the_session_variable`. Each fails at a `drive restore` refused with "its folder holds changes that were never saved ... note.md". The tests pass when run as root, which is how they were run locally; the CI runner is not root.

The cause is in the tests. The helper `saves` ends with `std::fs::remove_dir_all(folder(...)).ok()` to leave the folder as it found it. When the last restore of that call was refused write access, the folder is read-only, and an unprivileged user cannot unlink the files inside it: the removal fails, `.ok()` hides it, and the next call's `drive restore` finds an unsaved `note.md`. Root ignores the permission, so the removal succeeds there. MIS-0072 met the same difference (root ignoring permissions) in CI.

After this mission the three tests make a drive folder writable before removing it, whoever runs them, and a removal that fails fails the test instead of being hidden.

## Scope

**Out of scope.** Any source change: the CLI's behaviour is right (a read-only restore is DEC-0047's rule). Other test files.

**Accepted risks.** None.

**Review focus.** That the fix runs as an unprivileged user, not only as root (milestone 1).

## Milestones

1. **A drive folder is made writable, then removed, and a failed removal fails the test.** In `tests/cli/drive.rs`, every place that removes a drive folder in the helpers used by the three tests first makes every directory under it writable for its owner, then removes it with `unwrap()` (or an assertion naming the path), never `.ok()`. Keep the tests' assertions as they are. Show the failure, then the fix: run the three tests as an unprivileged user (for example the test binary built as root, copied or made readable, and run with `setpriv --reuid=65534 --regid=65534 --clear-groups` or `runuser -u nobody`, with `HOME` and a writable `TMPDIR` set), once on the starting commit (they fail as in CI) and once after the change (they pass), and also as root after the change.

## Checklist

- [ ] The three tests named above pass when run as an unprivileged user and as root after the change, and at least one of them fails as an unprivileged user on the starting commit, with the "never saved ... note.md" refusal; shown by the commands and their output in the report.
- [ ] No drive-folder removal in the touched helpers ends in `.ok()`, shown by `git diff`.
- [ ] No assertion of the three tests changed, shown by `git diff`.
- [ ] `git diff --stat` against the starting commit lists only `crates/minifactory-cli/tests/cli/drive.rs` and this mission's `report.md`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p minifactory-cli --test cli drive` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the command that proves it, with its output.

## Notes for the coder

- If running as an unprivileged user is not possible in this environment, say so in the report with the error, and show the cause by reading instead: the removal of a read-only folder's files as non-root.
- `run_sessions.rs` has an `all_writable` helper (exists) that checks permissions; it is a pattern to read, not to import across test files unless `common.rs` is in touches (it is not).
