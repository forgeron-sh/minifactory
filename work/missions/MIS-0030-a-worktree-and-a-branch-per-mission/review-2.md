# Review 2 of MIS-0030

**Reviewed head:** `5098913` (branch `claude/mis-0030-worktree`). Lane: full. After fix round 1; standard: `fix-brief-1.md`.

**Verdict: valid.** No blocking finding, no chores.

## Item 1.1: the mission's own drive: fixed

- Proof at the old code: the new tests run against `86cb763`'s `worktree.rs` fail, 5 of 18 (`an_add_restores_the_missions_own_drive_in_the_worktree`, `a_second_add_leaves_an_unsaved_file_in_the_own_drive_folder`, `a_cleaned_own_drive_gets_one_warning_naming_it`, `remove_is_refused_for_an_unsaved_file_in_the_own_drive_until_it_is_saved`, `an_own_drive_also_declared_is_restored_once_and_listed_first_in_json`).
- At `5098913`: all 18 `worktree` cli tests pass, five runs in a row (0.71 to 0.87 s). Each proof-of-done bullet of the brief has its test: restore, second add keeps the unsaved file, cleaned drive warning, remove refused then allowed once saved, own drive also declared restored once, `--json` lists it first.
- Fix diff: `cli/src/worktree.rs` only, +7/-7. `drives_of` gives `mission.drive` then `drives`, deduplicated; the add and the removal check both take that list. Inside the brief's scope and `touches`.

## Commands at `5098913`

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 113, cli end to end 293 passed and 1 ignored, cli unit 236, store 167, others 1 and 2; 0 failed.

## Process checks

- Commits since `86cb763`: `095f980` (review 1 and brief), `eaed1d2` (tests), `3f6da66` (test setup: files moved to `findings/`, the own drive's layout), `876102e` (code), `5098913` (report). Tests before code.
- Files changed: `worktree.rs`, `tests/cli/worktree.rs`, and mission documents. All inside `touches`. No dependency added.
- No assertion weakened: the test diff is 129 added lines, none removed.

## What I tried to break

- A drive in both lists, on add and on a second add: restored once (covered).
- A mission with no own drive: earlier tests, unchanged, pass.
- Nothing else in the fix diff touches a path outside the input classes of the brief.

## Notebook candidates

None new. The two candidates of review 1 stay open (half-restored drive folder, `question`; folder and marker logic shared with `drive restore`, `refactor`).

## Notebook upkeep

No open note on a file this mission touched was checked.
