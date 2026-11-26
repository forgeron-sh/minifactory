# Fix round 1: MIS-0030

Brief: `fix-brief-1.md`, reviewed commit `86cb763`. One item. Final commit `876102e`.

## Item 1.1: the mission's own drive in the worktree

**What was wrong.** `worktree` restored only `mission.drives`. The mission's own drive (`mission.drive`) was not restored in the worktree and was not covered by the `--remove` unsaved-changes check, so DEC-0022's "the mission's drives are restored there" did not hold for it. My report had flagged the gap and followed the mission's wording; the review ruled DEC-0022 wins.

**What changed.** `crates/minifactory-cli/src/worktree.rs` only: new `drives_of`, which gives the own drive first, then each of `drives`, once each. `run` passes that list to both the add and the removal, so both apply the same rules (restore when the folder is absent, leave it when present, one warning when cleaned, missing or unreadable, `--json` lists it).

**Tests, `tests/cli/worktree.rs`.** All five failed at the reviewed code with the corrected setup (`3f6da66`) and pass at `876102e`:
- `an_add_restores_the_missions_own_drive_in_the_worktree`
- `a_second_add_leaves_an_unsaved_file_in_the_own_drive_folder`
- `a_cleaned_own_drive_gets_one_warning_naming_it`
- `remove_is_refused_for_an_unsaved_file_in_the_own_drive_until_it_is_saved` (refused, then succeeds once saved)
- `an_own_drive_also_declared_is_restored_once_and_listed_first_in_json` (own drive listed once, first, in `--json`; a declared drive listed twice is also restored once)

The first tests commit (`eaed1d2`) put `notes.md` in the own drive, whose layout allows only `milestones/`, `fixes/` and `findings/`; its setup failed on the save. `3f6da66` moves the files to `findings/`. No assertion of the first commit's intent changed.

**Siblings and side effects checked.** Own and declared lists overlap (covered); a mission with no own drive (the earlier tests, unchanged and passing); a cleaned own drive (covered); a drive in both lists on a second add. The existing tests of `worktree`, `drive` and `run` keep their assertions.

## Commits since the reviewed head

`095f980` (review, merged), `eaed1d2` tests, `3f6da66` test setup fix, `876102e` code.

## Commands on `876102e`

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 113, cli unit 236, cli end to end 293 passed and 1 ignored (as before), store 167, others 1 and 2; no failure.
- `cargo test -p minifactory-cli --test cli worktree`: 18 passed, five runs in a row.

## Not done

Nothing in the brief. The shared folder and marker logic with `drive restore` stays out, as its non-goals say.

## Notebook candidates

None new.
