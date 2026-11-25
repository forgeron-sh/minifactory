# MIS-0023 review

Reviewed head: `d15444e` on `claude/mis-0023-drive-caps`. The standard is `mission.md` at that head. Lane `full`.

Review finished 2026-11-25 19:06 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands. Its "Commands" table names `5e2d696`. The only commit after it (`d15444e`) touches the mission folder alone, and the results below are at `d15444e`.

## Commands

At `d15444e`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: model 217, store 0 unit and 144 integration, CLI 72 unit and 200 end-to-end, doc tests 0, 1 and 2; 0 failed |
| CLI `race::`, 5 runs in a row | 5 passed each run; 35.1, 38.6, 37.0, 40.6, 41.1 s |
| Store `lock::`, 5 runs in a row | 3 passed each run; 38.1, 38.3, 38.8, 43.8, 37.4 s |

## Checklist

M is `crates/minifactory-model/src/drive/tests.rs`, S is `crates/minifactory-store/tests/store/caps.rs`, E is `crates/minifactory-cli/tests/cli/caps.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| New drive 10,485,760 / 1,000; `notebook` 52,428,800 / 10,000; old snapshot reads with the defaults of its name and equals its replay; tests fail before | M `a_new_drive_records_ten_mebibytes_and_a_thousand_files`, `a_drive_named_notebook_records_fifty_mebibytes_and_ten_thousand_files`, `a_snapshot_without_caps_reads_with_the_defaults_of_its_name_and_writes_back_without_them`. Run by me at `cc50d09`: all fail | yes |
| `CapsChanged` replaces the caps, zero refused | M `a_caps_changed_event_replaces_the_caps`, `a_zero_cap_is_refused`. Both fail at `cc50d09` | yes |
| Save, restore and reading a save check the drive's own caps: notebook over 2 MB and 200 files; raised accept; lowered refuse naming the cap | S `the_notebook_accepts_a_save_an_ordinary_drive_refuses`, `raised_caps_accept_what_was_refused`, `lowered_caps_refuse_the_next_save_naming_the_cap`, `restore_and_reading_a_save_judge_by_the_drives_caps`; M `content_issues_judges_by_the_drives_own_caps`. At `9f85a87`, 3 of the 4 store tests fail; `lowered_caps…` passes, because milestone 1 already moved `content_issues` onto the drive's caps (as the report says). It does fail at the base, where the drive has no caps to lower | yes |
| `drive caps` for the human, prints them, refused to `author`, `coder`, `reviewer`, `fixer` with nothing written | E `drive_caps_changes_either_cap_or_both_and_prints_them`, `drive_caps_is_a_human_gate_refused_to_every_agent_role` (refs compared), `drive_caps_without_an_option_or_with_a_zero_cap_is_refused_with_nothing_written`. All fail at `fabc77b` | yes |
| `show` prints the caps in text and JSON; a save over a cap names `minifactory drive caps` | E `show_prints_the_default_caps_of_a_new_drive_and_of_the_notebook`, `a_save_over_a_cap_names_the_cap_and_the_command`, `raised_caps_let_a_refused_save_pass`. All fail at `fabc77b` | yes |
| Preserved behaviour: existing drive tests pass, assertions unchanged, resized setups named | Full suite passes. `drives::a_save_at_the_size_cap_…` and `drives::a_save_of_two_hundred_files_…` now create their drive with caps of 2 MB and 200 files instead of resizing to the new defaults. Their assertions are byte for byte the same, and the report names them. `content::tests::a_drive_judges_its_content_…` only drops the `&limits` argument | yes |
| fmt, clippy, tests, code rules | Commands above. The added non-test code has no `unwrap(`, `expect(`, `panic!`, `let _ =`, `_ =>` or `#[allow]`. `exceeded_caps` names every `ContentIssue` variant, and `apply` names both `DriveEvent` variants. `DriveLimits::default` is `#[cfg(test)]` now. No dependency added | yes |
| Report maps each line to its proof | `report.md`, "Checklist, line by line" and "Commands" | yes |

## What I tried to break

I used the binary of the base commit `6bc2b93` and of `d15444e`, each built in its own target directory, plus a scratch crate outside the repository that depends on the crates by path.

- **Old snapshots (review focus, milestone 1).** With the base binary, I created `references` and `notebook`, with no caps recorded. With the new binary:
  - `show` prints 10,485,760 / 1,000 and 52,428,800 / 10,000.
  - A 5 MB save to the first drive passes, and so does a 14 MB save of four files to the notebook.
  - From the scratch crate, `Store::verify::<Drive>` finds no mismatch for either drive, the stored `caps` field stays `None`, and `verify_contents` flags nothing.
  - Held.
- **Paths still on the fixed default (review focus, milestone 2).** I grepped `DriveLimits` in the library sources. The only literal left is `drive_changes`, which lifts the limits on purpose (`u64::MAX`). The save path passes `drive.caps().limits()` to `read_folder`. `checked_files`, which restore, `drive_save_files` (used by `diff` and `notebook`), `content_problem` and `verify_contents` all go through, calls `content_issues`, and that now resolves the drive's caps. Held.
- **An agent changing caps (review focus, milestone 3).** I ran `drive caps DRV-0001 --bytes 99999999` with `MINIFACTORY_ROLE` set to each of `author`, `coder`, `reviewer` and `fixer`: each got the one-line human-gate failure. `human`, `Coder` and the empty string were each refused by the marker rule. `refs/minifactory` was unchanged afterwards. The CLI writes `CapsChanged` only in `drive::caps`, after `require_human`. Held.
- **Zero caps through the store API (plausible misuse).** A `CapsChanged { bytes: 0 }` appended directly is refused (`ZeroCap`). However, a hand-built `Created` record with `caps: Some({0, 0})` is stored: `Drive::validate` checks nothing about the caps. Every save is then refused, and `drive caps DRV-0003 --bytes 100` is also refused, because it keeps `files = 0` and the fix it gives is `minifactory show`. Giving both options recovers the drive. No command produces such a record. Note 1.
- **Lowered caps, normal use.** I lowered a drive holding 5 MB to 1,000,000 bytes. Its restore and its `diff` are both refused, naming the cap, with `minifactory show` as the fix. Raising the cap back restores it, so nothing is lost. The Objective asks restore to check the drive's own caps, but the accepted risk names only the next save. Note 2.

## Process checks

- Tests come before code for each milestone: `cc50d09` → `1c99ce8`, `9f85a87` → `5543c4d`, `fabc77b` → `5e2d696`. Each tests commit compiles on its own (`cargo check --workspace --all-targets`, 0 errors) and runs red as listed above.
- Code commits that touch tests:
  - `1c99ce8`: two setups in `drives.rs`, plus the old-snapshot test now compares JSON values and also asserts that `caps` is absent from the written form.
  - `5543c4d`: the slice comparison changed for clippy.
  - `5e2d696`: the log is counted as an exact event list, which is stricter, and `refs` is taken after the test's own caps change.
  - No assertion was weakened.
- Every touched file is inside `touches` or in the mission folder. No dependency added.

## Notebook candidates

```markdown
+++
id = "NB-0081"
status = "open"
source = "MIS-0023 review 1, note 1"
file = "crates/minifactory-model/src/drive.rs"
commit = "d15444e"
kind = "risk"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`Drive::validate` checks nothing about `caps`, so a `Created` record built by hand with `caps: Some({bytes: 0, files: 0})` is stored, although `CapsChanged` refuses a zero. Every save of that drive is then refused, and `minifactory drive caps <id> --bytes 100` is also refused, because it keeps the zero file cap, with `minifactory show` as its fix. Giving both options recovers the drive. Reproduced from a scratch crate through `Store::append` at `d15444e`. The same path lets any writer of the store API create a drive with caps of its choosing, while the CLI always uses `Drive::new`. Not blocking: no command produces such a record, and the mission names no such input.

A later mission would refuse zero caps in `Drive::validate`; a few lines and one test.
```

```markdown
+++
id = "NB-0082"
status = "open"
source = "MIS-0023 review 1, note 2"
file = "crates/minifactory-store/src/drive.rs"
commit = "d15444e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Lowering a drive's caps below its last save does more than refuse the next save, which is the accepted risk. It also refuses the drive's restore, its `diff`, the `notebook` command when the drive is the notebook, and it makes `verify_contents` flag the content ref. Each failure names the cap, but the fix it gives is `minifactory show`, not `minifactory drive caps`. Reproduced: a drive holding 5 MB, with its cap lowered to 1,000,000 bytes, gives `cannot restore DRV-0001: … the folder holds 5000000 bytes, over the cap of 1000000; fix: minifactory show DRV-0001`. Raising the cap back restores it, so no data is lost. Not blocking: the Objective asks restore and `diff` to check each drive against its own caps, so this is the mission as written. The mission text also says `verify_contents` lifts the limits, while in the code `drive_changes` does (the report flags this).

The human decides whether reading an existing save should be judged by the caps at save time. If not, a small mission would give restore and `diff` the `drive caps` hint.
```

## Notebook upkeep

- `NB-0003` (source-scan tests need a generated list, `crates/minifactory-model/src/drive/tests.rs`): stays `open`. This mission adds an instance of it: the new `crates/minifactory-model/src/drive/caps.rs` names the notebook (as DEC-0018 asks), and `no_library_source_names_the_notebook` does not scan that file. The coder's first notebook candidate is this note, and needs no new entry.
- `NB-0043`, `NB-0044`, `NB-0045`, `NB-0073` (`crates/minifactory-store/src/drive.rs`), `NB-0046`, `NB-0048`, `NB-0075`, `NB-0077` (`crates/minifactory-cli/src/drive.rs`), `NB-0047` (`crates/minifactory-model/src/drive/`), `NB-0066` (`crates/minifactory-cli/src/main.rs`): stay `open`. The mission's changes do not reach the behaviour they describe.
- The coder's second candidate (no `drive caps` hint on a restore refused by a cap) is part of NB-0082.
