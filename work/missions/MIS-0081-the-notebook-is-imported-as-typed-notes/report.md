# MIS-0081 report

Complete: 14 of 14 checklist lines covered (the report line is this file); format, lint and tests pass on 937ee15 (the code; the commit after it adds only this folder's notes and report, and `bdf13df`, made outside this session, adds the MIS-0082 draft).

## What was built

Milestone 1: `crates/minifactory-cli/src/note/import.rs` holds the pure `plan(path, bytes, drive) -> Result<Plan, String>`, with `Type`, `Move` and `Plan`; `split`, `field`, `find`, `Status` of `notebook.rs` are `pub(crate)` and reused. 25 fixtures were copied byte for byte (with `README.md` and `TRIAGE-2026-11-27.md`) to `tests/fixtures/notebook/`.
Milestone 2: `NoteCommand::Import { dry_run }` (a write in `Command::writes`), `note::import`, and `import::run`: `require_human` first, `find`, the last save as `notebook` reads it, files in path order, one `writer` for the run, a `retried` attempt to create and another to move, plain, human and JSON output, `sync::unsent`. `marker.rs` and `race.rs` have a row each; the guide has a command row and an output row.
Milestone 3: before writing, `held_by_path` reads the six types and the questions and keeps, per path of the notebook drive, the first note in identifier order. Such a file is `completed` (first status, plan has a move, same type) or `already`; `--dry-run` takes no lock, writes nothing, prints `would-import` and `would-complete`, and says `dry-run` in the count line.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Fixtures planned in full | `note/import/tests.rs`: `each_fixture_plans_the_type_status_title_body_links_and_properties_of_the_mapping`, `every_fixture_that_is_a_note_is_covered_*`, `each_kind_maps_to_its_type_and_each_old_status_to_its_target`, `the_plan_passes_the_models_own_checks_*` | 25 fixtures; 13 kinds x 3 statuses | 24 unit tests failed on the stub, 24 pass |
| Ten skip reasons | `each_skip_reason_of_the_closed_list_*`, `every_known_key_that_is_not_a_string_*`, `a_file_with_no_text_*`, `a_slug_over_the_title_limit_*`, `a_blank_slug_*`, `a_control_character_*`; README and TRIAGE in `every_fixture_that_is_a_note_is_covered_*` | each reason; id of 3 and 5 digits; each known key not a string | same run |
| `file = "review method"` and a commit that is not a sha | fixtures NB-0017, NB-0018 in the table; `a_code_link_needs_a_file_with_no_whitespace_*`, `file_and_commit_lines_appear_*` | valid link; six digits, upper case, word, sentence; tab, `..`, empty file; one of two | same run |
| Properties | NB-0057, NB-0221, NB-0058, NB-0144, NB-0226 in the table; `properties_are_kept_only_by_a_defect_and_a_risk_*` | every value of each; values not exactly the model's; each other type | same run |
| Disposition and body size | `a_disposition_of_none_*`, `the_longest_real_body_*` (NB-0079, under 2048), `a_body_over_the_limit_*` (2048 passes, 2049 skipped with the message) | | same run |
| End-to-end import of the fixtures | `note_import.rs`: `the_human_imports_each_fixture_as_one_typed_note_*`, `each_move_records_its_reason_or_answer_*`, `the_body_keeps_the_text_*`, `a_defect_and_a_risk_keep_*`, `every_note_written_by_one_run_has_the_time_*` | 25 notes: type, status, title, links, scope project, author human, questions non-blocking; risk `mitigated`, trap `obsolete` with `fixed in the notebook as NB-0055`, note `archived`, question `answered` | 19 tests failed before the code, pass |
| Plain, JSON, human output | `plain_output_has_one_line_per_file_*`, `a_skipped_line_names_*`, `the_json_holds_*`, `the_human_form_holds_the_count_line_and_the_skipped_lines_only`, `with_an_authority_the_plain_output_ends_with_the_unsent_lines` | path order, counts, `unsent` | same |
| A skip writes nothing | `a_drive_holding_only_skipped_files_is_left_as_it_was` (`state_of` equal, first note after is `NTE-0001`), `a_skipped_file_moves_no_counter_*`, `a_second_file_with_an_id_met_earlier_*`, `a_file_skipped_for_its_content_*` | six skip reasons in one drive | same |
| Gate | `each_agent_role_is_refused_inside_and_outside_a_repository_*` (4 roles x inside, outside, `--dry-run`), `a_repository_with_no_drive_named_notebook_*`, `an_empty_repository_*` | exit 3 one line naming `note import` and DEC-0010, store untouched; exit 1 | same |
| Second run | `a_second_run_prints_already_*`, `a_third_run_*`, `a_note_left_in_its_first_status_is_completed_*`, `a_note_of_each_type_left_in_its_first_status_*` (defect, risk, note, trap, question, debt), `a_hand_made_note_already_past_*`, `when_several_notes_link_a_file_*`, `a_note_of_another_type_than_the_plan_*`, `a_link_to_another_drive_path_*`, `a_run_continues_after_the_crash_*`, `a_new_file_saved_after_a_run_*` | 14 tests of milestone 3 failed on the code of milestone 2 | all pass |
| Dry run | `a_dry_run_before_any_run_*`, `a_dry_run_after_a_run_*`, `the_json_of_a_dry_run_*`, `a_dry_run_prints_no_unsent_line_*` | before, after, with a note left behind, JSON, authority | same |
| Marker and lock | `marker::every_command_that_writes_refuses_a_malformed_marker_and_writes_nothing` (row `note import`), `race::every_write_command_waits_for_the_store_lock` (row, notebook drive made before the lock) | | both failed before the code; race and note_import run 3 times in a row, 38 of 38 each time |
| Preserved behaviour | `notebook.rs` tests and every other test unchanged; `git diff --stat 7ceca29..937ee15` lists only `touches` and this folder | | whole suite below |
| fmt, clippy, tests | commands below | | |

## Commands on the final commit (937ee15)

| Command | Result |
| --- | --- |
| `cargo fmt --check` | no diff |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warning |
| `cargo test --workspace --no-fail-fast` | 510, 772 (1 ignored, before this mission), 507, 353, 1 and 2 passed; 0 failed |

## Tests run against the code before the change

New feature: no test guards a fix. The tests commits compile alone and fail on a stub or on the previous milestone: milestone 1, 24 of 24 unit tests on the stub (`plan` skipped every file); milestone 2, 19 of 19 e2e tests, the marker row and the lock row on the binary with no `note import` (exit 2); milestone 3, 14 of 33 e2e tests on the code of milestone 2. A test that passed there: the 19 tests of milestone 2 and the 5 milestone 3 tests that need no second run (`a_dry_run...` ones failed, the gate ones were milestone 2).

## Commits that changed tests

`a833efd` (milestone 2 tests) then `d9749d9`: the case that saved a file that is not UTF-8 was removed from `a_drive_holding_only_skipped_files_is_left_as_it_was`, because `drive save` refuses such a file ("is not valid UTF-8"), so the case cannot be set up; the skip reason "not UTF-8" is asserted by a unit test. An input removed with its case, no assertion weakened. `marker.rs` (42 to 43 rows) and `race.rs` (a drive and a row): setup and rows only. `tests/cli/notebook.rs` is unchanged.

## Decisions where the mission left room

See `notes/notes.md`. In short: (1) the id or status that is not a string is reported by `field` of `notebook.rs`, not as the ninth reason's wording; (2) a file skipped for its content does not take its id from a later file with the same id; (3) a stored note of another type than the plan is `already` and not moved; (4) a dry run counts what it would do (`would-import` in `imported`); (5) the human form of a dry run is that of a run, ending in `→ minifactory notes --all`; (6) a dry run does not take the lock.

## Assumptions that turned out false

The mission lists "not UTF-8" among reasons the end-to-end tests could show: the drive refuses such a file at save. The commit of MIS-0081 on this branch is followed by `bdf13df` ("MIS-0082 draft"), not made by this session.

## Not done, and why

Nothing of the checklist. Nothing was pushed, no pull request was opened (instructed).

## Notebook candidates

- `crates/minifactory-cli/src/note.rs` (`create`) and `note/import.rs` (`make_note`) both build "check with a dummy identifier, allocate, build again, append"; a shared helper taking a lock-held writer would remove the copy (a refactor outside this mission's touches for `read.rs`/`notes.rs`, not needed here). Commit 937ee15.
- `crates/minifactory-cli/src/notes.rs`: the `Noted` readers and `note/import.rs`'s `Linked` both enumerate the seven stored types; one trait would serve both. Commit 937ee15.
