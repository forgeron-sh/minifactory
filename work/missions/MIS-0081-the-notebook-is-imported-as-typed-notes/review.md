# MIS-0081 review

Reviewed head: 3ecd238 (coder's work 7ceca29..3ecd238, without bdf13df, the MIS-0082 draft: not code, not reviewed). Lane `full`.

Verdict: **valid**.

Blocking findings: none. Chores: none.

## Commands (at 3ecd238)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`: cli unit 510, cli e2e 772 (1 ignored, before this mission), model 507, store 353, others 1 and 2; 0 failures. Same counts as the report.
- `git diff --stat 7ceca29..3ecd238`: 42 files, all in `touches` or in the mission folder (bdf13df's draft aside). No `Cargo.toml` or lock file changed.
- `cargo test -p minifactory-cli --test cli -- note_import race marker` five times: 57 passed each time, 14.2 s to 14.6 s.

## Checklist and covering tests

| Line | Covering test (read, not only named) |
| --- | --- |
| Fixtures planned in full | `note/import/tests.rs`: `each_fixture_plans_the_type_status_title_body_links_and_properties_of_the_mapping`, `each_kind_maps_to_its_type_and_each_old_status_to_its_target` (13 kinds x 3 statuses) |
| Ten skip reasons, README and TRIAGE | `each_skip_reason_of_the_closed_list_*`, `every_known_key_that_is_not_a_string_*`, `every_fixture_that_is_a_note_is_covered_*` |
| `file = "review method"`, bad commit, valid link | NB-0017, NB-0018 rows; `a_code_link_needs_a_file_with_no_whitespace_*`, `file_and_commit_lines_appear_*` |
| Properties | NB-0057, NB-0221, NB-0058, NB-0144, NB-0226 rows; `properties_are_kept_only_by_a_defect_and_a_risk_*` |
| Disposition, body size | `a_disposition_of_none_*`, `the_longest_real_body_*`, `a_body_over_the_limit_*` |
| End-to-end import of fixtures | `note_import.rs`: `the_human_imports_each_fixture_as_one_typed_note_at_the_project_scope`, `each_move_records_its_reason_or_answer_*` |
| Plain, JSON, human output | `plain_output_has_one_line_per_file_*`, `the_json_holds_*`, `the_human_form_holds_the_count_line_and_the_skipped_lines_only` |
| A skip writes nothing, duplicate id | `a_drive_holding_only_skipped_files_is_left_as_it_was`, `a_second_file_with_an_id_met_earlier_*` |
| Gate | `each_agent_role_is_refused_inside_and_outside_a_repository_*`, `a_repository_with_no_drive_named_notebook_*` |
| Second run, completed note | `a_second_run_prints_already_*`, `a_note_left_in_its_first_status_is_completed_and_no_second_note_is_made`, `a_note_of_each_type_left_in_its_first_status_*`, `a_run_continues_after_the_crash_it_left_behind` |
| Dry run | `a_dry_run_before_any_run_*`, `a_dry_run_after_a_run_*` |
| Marker, lock | `marker::every_command_that_writes_refuses_a_malformed_marker_and_writes_nothing` (new row), `race::every_write_command_waits_for_the_store_lock` (new row) |
| Preserved behaviour | `tests/cli/notebook.rs` untouched; `marker.rs` and `race.rs` diffs add rows and a drive setup only |
| fmt, clippy, tests; report | commands above; `report.md` maps each line |

## What I tried to break

- Real data: the whole `work/notebook/` (247 files) copied into a scratch `notebook` drive. `--dry-run` wrote nothing and said `imported 244 skipped 3`; the run imported 244 and skipped README and two TRIAGE files ("no front matter"); the second run printed `already 244`, `imported 0`; `notes --all` lists 244. Every key present in the 244 files (id, status, source, file, commit, kind, actor, evidence, disposition, fixed_by) is covered by a property, a link, the status or a body line; `NB-0035` shown with `fixed by`, `source`, code link and `archived` status. Held.
- Gate: each of the four roles, with and without `--dry-run`, inside and outside a repository, and `MINIFACTORY_ROLE=bogus`: exit 3, one line naming `note import` and DEC-0010 (DEC-0012 for the bogus marker), no store opened outside a repository. Held.
- Concurrency: two `note import` started together on a fresh drive: one imported 25, the other waited for the lock and printed `already 25`; 25 notes in the store. Held.
- Crash between create and move: not killed mid-run; shown by `a_note_of_each_type_left_in_its_first_status_*` (six types) and `a_run_continues_after_the_crash_*`, which read the hand-made first-status note back at its target with no second note. Accepted as proof.

## Process checks

- Tests before code: a51e2c7/37712b8, a833efd/d9749d9, a86fa0f/937ee15, each tests commit before its code commit.
- New tests against the old code, in a worktree at a86fa0f with its own target dir: the tests commit compiles alone, and 14 `note_import` tests fail on the code of milestone 2 (second run, dry run, completed note), matching the report. The milestone 1 and 2 results (24 unit on a stub, 19 e2e with no command) are taken from the report: the stub and the missing command make them fail by construction.
- Changed existing tests: `marker.rs` 42 to 43 rows, `race.rs` one drive and one row. No assertion weakened. The one case dropped in milestone 2 (non-UTF-8 file) is unreachable, `drive save` refuses it; the reason is unit-tested.
- Public API: `plan` is `pub(crate)` and pure; the only write path is `import::run` after `require_human`; `note write` is unchanged. No bypass found.
- Code rules: no `unwrap`, `panic` or unchecked index outside tests in `import.rs`; exhaustive matches; no new dependency.

## Notebook candidates

- kind = question, status = open, source = "MIS-0081 review 1", file = "crates/minifactory-cli/src/note/import.rs", commit = "3ecd238", actor = "plausible misuse", evidence = "read only", disposition = "none". Text: a file whose plan passes `check_body` but whose question text (title, blank line, body) exceeds the question limit is refused by `Question::write` at run time, so a dry run prints `would-import` and the run prints `skipped`. No real file does this (244 of 244 import). A later mission could check the question text in `plan`; cheap.
- kind = question, status = open, source = "MIS-0081 review 1", file = "crates/minifactory-cli/src/note/import.rs", commit = "3ecd238", actor = "normal use", evidence = "read only", disposition = "none". Text: `met` records an id before the model may refuse the file, so a file refused at write time still hides a later file with the same id. Not reproduced; rare.

## Notebook upkeep

No open note on files this mission touched that I can show fixed or obsolete.
