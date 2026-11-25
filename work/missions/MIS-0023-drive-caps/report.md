Complete: 8 of 8 checklist lines covered; format, lint and tests pass on 5e2d696.

Started 2026-11-25 18:25 UTC, finished 2026-11-25 18:45 UTC.

One point for the human (see "Decisions where the mission left room"): DEC-0018 gives the notebook its caps by name, so the model now names the notebook in one file, `drive/caps.rs`. The existing test `no_library_source_names_the_notebook` (DEC-0005) is unchanged and still passes, but it does not scan that new file.

## What was built

**Milestone 1.** `minifactory_model::drive::DriveCaps { bytes, files }` lives in the new `drive/caps.rs`, with `DriveCaps::DEFAULT` (10,485,760 bytes and 1,000 files), `DriveCaps::LARGE` (52,428,800 bytes and 10,000 files), `for_name` and `limits`. `Drive` has a new field, `caps: Option<DriveCaps>`, which `Drive::new` fills in from the name. `Drive::caps()` falls back to the defaults of the name when a snapshot has no caps. `DriveEvent::CapsChanged { bytes, files }` replaces the caps. A zero for either is refused with the new `Refusal::ZeroCap`. `Drive::content_issues(entries)` now judges entries by the drive's own caps and no longer takes a limits argument. `DriveLimits::default()` (2 MB, 200 files) only exists in the model's own tests now (`#[cfg(test)]`).

**Milestone 2.** In `crates/minifactory-store/src/drive.rs`, the save path now reads the folder within the drive's caps. Before, it read within the fixed 2 MB, so a larger file was never read. `checked_files` (used by restore, `drive_save_files`, `content_problem` and `verify_contents`) goes through `content_issues`, so it checks the drive's caps too. `drive_changes` still lifts the limits.

**Milestone 3.** `minifactory drive caps <DRV-ID> [--bytes N] [--files N]` (`DriveCommand::Caps`, `drive::caps`):
- It is a human gate.
- It refuses when no option is given.
- It keeps the cap that was not given and appends `CapsChanged`.
- It prints `DRV-NNNN caps: N bytes, N files` and `{"id", "caps": {"bytes", "files"}}`.

`show` of a drive adds `; caps: N bytes, N files` to its content line and a top-level `"caps"` object to its JSON. When a save is refused for a cap, the fix part of the error names `minifactory drive caps <id> --bytes <N>`, `--files <N>` or both, depending on which cap was exceeded.

## Checklist, line by line

| Line | Tests | Variants covered | Evidence |
|---|---|---|---|
| New drive 10,485,760 / 1,000; `notebook` 52,428,800 / 10,000; old snapshot reads with the defaults of its name and equals its replay | `drive::tests::a_new_drive_records_ten_mebibytes_and_a_thousand_files`, `a_drive_named_notebook_records_fifty_mebibytes_and_ten_thousand_files`, `a_snapshot_without_caps_reads_with_the_defaults_of_its_name_and_writes_back_without_them` (model) | `Drive::new` with two ordinary names; `for_mission`; `notebook`; `Notebook` and `notebook-old` stay at the defaults; old snapshot ordinary, mission and notebook; written back without `caps`; replay with no event and with `Cleaned` | 3 tests fail at cc50d09, pass at 1c99ce8 |
| `CapsChanged` replaces the caps and a zero cap is refused | `a_caps_changed_event_replaces_the_caps`, `a_zero_cap_is_refused` | new ordinary drive, new notebook, old snapshot without caps; nothing else changes; replay; event JSON `{"caps_changed":{...}}`; zero bytes, zero files, both zero | fail at cc50d09, pass at 1c99ce8 |
| Save, restore and reading a save check the drive's own caps | store `caps::the_notebook_accepts_a_save_an_ordinary_drive_refuses`, `caps::raised_caps_accept_what_was_refused`, `caps::lowered_caps_refuse_the_next_save_naming_the_cap`, `caps::restore_and_reading_a_save_judge_by_the_drives_caps`; model `content_issues_judges_by_the_drives_own_caps` | notebook takes 12 MB and 1,001 files that an ordinary drive refuses; raising bytes, then files; lowering bytes, then files (error says "cap of 50" or "cap of 2"); restore, `drive_save_files` and `verify_contents`, above the old cap and below a lowered one | 3 store tests fail at 9f85a87 ("big/0.txt was not read"); `lowered_caps…` already passes there (see Assumptions); all 4 pass at 5543c4d |
| `drive caps` changes the caps for the human, prints them, refused to author, coder, reviewer, fixer with nothing written | cli `caps::drive_caps_changes_either_cap_or_both_and_prints_them`, `caps::drive_caps_is_a_human_gate_refused_to_every_agent_role`, `caps::drive_caps_without_an_option_or_with_a_zero_cap_is_refused_with_nothing_written` | `--bytes` only, `--files` only, both; text and JSON; log shows 3 `caps_changed`; 4 roles × 3 forms of arguments, refs unchanged, one-line error naming the command, the role and "human gate"; no option; `--bytes 0`; `--files 0` | fail at fabc77b, pass at 5e2d696 |
| `show` prints the caps in text and JSON; a save over a cap names `minifactory drive caps` | `caps::show_prints_the_default_caps_of_a_new_drive_and_of_the_notebook`, `caps::a_save_over_a_cap_names_the_cap_and_the_command`, `caps::raised_caps_let_a_refused_save_pass` | ordinary drive and `notebook`, text and JSON; over bytes (names `--bytes` only); over files (names `--files` only); raise, then the save passes | fail at fabc77b, pass at 5e2d696 |
| Existing drive tests pass with their assertions unchanged; resized setups named | store `drives::a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused`, `drives::a_save_of_two_hundred_files_is_written_and_one_more_is_refused`; model `content::tests::a_drive_judges_its_content_by_its_layout_and_the_limits` | see "Commits that changed tests" | full suite passes on 5e2d696 |
| fmt, clippy, tests pass; code rules hold | whole workspace | | see Commands |
| Report maps each line to evidence | this table | | |

## Commands on the final commit (5e2d696)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: model 217, store 144 (+2 lib and doc), cli 200 + 72 unit; 0 failed |
| `cargo test -p minifactory-cli --test cli race::`, 3 runs in a row | 5 passed each run |
| `cargo test -p minifactory-store --test store lock::`, 3 runs in a row | 3 passed each run |

## Tests run against the code before the change

Each milestone's tests commit holds the new tests and empty declarations, and it compiles on its own:
- cc50d09: all 6 new model tests fail. The caps are `None` or zero, and the content check still uses the fixed default.
- 9f85a87: 3 of the 4 new store tests fail.
- fabc77b: all 6 new CLI tests fail, because the command does nothing.

## Commits that changed tests

- `content::tests::a_drive_judges_its_content_by_its_layout_and_the_limits` (cc50d09). Setup only: the calls drop the `&limits` argument that `content_issues` no longer takes. Every expected value is the same.
- `drives::a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused` and `drives::a_save_of_two_hundred_files_is_written_and_one_more_is_refused` (1c99ce8). Setup only: their drive is created with caps of 2 MB and 200 files by the new helper `free_drive_of_two_mebibytes`. Their assertions, including `max: 2 * 1024 * 1024` and `max: 200`, are byte for byte the same, and they still prove "at the cap is written, one over is refused" against the drive's own caps.
- Defects fixed in my own new tests. In each case the claim is the same and no assertion was weakened:
  - the old-snapshot test compares JSON values, because a `serde_json::Value` sorts its keys (1c99ce8);
  - clippy: compare against a slice instead of cloning (1c99ce8, 5543c4d);
  - the CLI log is counted by its events (5e2d696);
  - refs are compared after the test's own caps change (5e2d696).

## Decisions where the mission left room

- **Where the notebook is named.** DEC-0018 gives the notebook its caps by name, which needs the name in the model. The existing test `no_library_source_names_the_notebook` enforces DEC-0005 ("no special mechanism") by scanning a fixed list of library files for "notebook". I put the name in the new `drive/caps.rs` only, with a comment explaining why. The old test is unchanged and still passes, but it does not scan the new file. I did not want this to pass silently. If wrong, the human decides whether that test should scan `caps.rs` and allow exactly this one name.
- **Old snapshots.** `caps` is an `Option`, and `Drive::caps()` resolves `None` with the defaults of the name. This way an old snapshot is written back without the field and equals its replay, as asked. If wrong, a field that is always present would need a migration, which the mission rules out.
- **`verify_contents`.** The mission says `verify_contents` "lifts the limits on purpose". In the code, the function that lifts the limits is `drive_changes`, which still does. `verify_contents` goes through `checked_files` and now judges each content ref by its drive's caps. If wrong, verify would also flag a drive whose caps were lowered below its last save.
- **Restore after lowered caps.** Restore checks the drive's caps as written, so lowering a drive's caps below its saved content also refuses its restore and reading that save (`restore_and_reading_a_save_judge_by_the_drives_caps`). The accepted risk in the mission only names the next save. A restore refused this way names the cap in its error, but its fix part does not name `drive caps`. The mission asked for that hint on save only.
- **Zero caps.** Zero is refused by the model's `Refusal::ZeroCap`, not by clap, so the rule lives in one place.

## Assumptions that turned out false

- Milestone 2 assumed its tests would fail before its code. `lowered_caps_refuse_the_next_save_naming_the_cap` already passes at 9f85a87, because milestone 1's requirement ("`content_issues` takes the drive's caps") had already moved the content check onto the drive's caps. The test guards that behaviour.
- The mission listed `verify_contents` as the path that lifts limits; it is `drive_changes` (see above).

## Not done, and why

Nothing in the checklist. No change was needed in `failure.rs`, `diff.rs`, `init.rs`, `notebook.rs`, `shown.rs`, `progress.rs` beyond the new `Refusal`, or `store/error.rs`, because no new `StoreError` variant was needed.

## Notebook candidates

- `crates/minifactory-model/src/drive/tests.rs` `no_library_source_names_the_notebook` scans a hand-written list of files, so a new library file escapes it (5e2d696).
- `crates/minifactory-cli/src/drive.rs` `restore`: a restore refused by a cap gives no `drive caps` hint (5e2d696).
