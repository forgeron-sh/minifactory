# MIS-0078 report

Started from f62375d (MIS-0077 valid at review 1, no fix round). Final checks ran on de3c1c4, before the docs row and this folder were added: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 477 (cli unit), 708 (cli e2e, 1 ignored), 494 (model), 349 (store) tests, 0 failures. `git diff --stat f62375d` lists files of `touches` and this mission's folder only.

## What was done

- Milestone 1 and 2: `notes.rs` (new) and `NotesArgs` in `cli.rs`. `minifactory notes` reads the six types through `read::listed`, keeps the live statuses (`open`, `active`, `raised`, `acknowledged`) or `--all` or one `--status`, orders by `written_at`, then `EntityKind::ALL`, then number, and prints the DEC-0043 row. `--type`, `--scope`, the six property options and `--for` combine. `notes` sits in the Read circle of `help.rs`; `notebook` says it reads the archive and points to `notes`.
- Milestone 3: `Shown` for the six types, `show` through `note_shown` (fields, `body`, a `link about` line per entity link), `log` through `events_of`, `every_entity` with the six types, `search` without `--type` after the other kinds. The six `not_kept` failures are gone; the unreachable arms of `list` and `search` say `minifactory notes --type <type>`; `shown::missing` names the same command for a note.
- Milestone 4: `status::gather` adds each raised alert (`since` = `written_at`, mission of its scope), `Waiting::command` has an `alert` arm. `ui::kind_word` knows the six prefixes. The view needed no change: `raised` maps to no act in `view/app.rs`.
- `docs/getting-started.md`: a `notes` row in the supervise table and in the plain-form table, the `notebook` row says archive, `status` lists alerts.
- NB-0235: `common.rs` is in the touches, so `is_note` no longer takes a line starting with `note NTE-` for a hint line. No other caller printed such a line, and `tests/cli/notes.rs` of MIS-0077 is unchanged.

## Tests seen failing

- Commit 467a048 (stub: `notes` parsed and exited 1 "not built yet"): 10 tests of `tests/cli/notes.rs` and `help::the_help_of_notebook_names_an_archive_and_points_to_notes` failed. The help circle test and the marker row passed on the stub (they come before the command runs).
- Commit 1c3b6c2 (filters parsed and ignored): the 8 tests of milestone 2 failed (every option listed every live note, `--for MIS-0099` succeeded, nothing was refused).
- Commit 6cce291: 10 failed on the not-kept messages (7 in `notes.rs` for show, log and search, 3 in `read.rs`). The other new tests of that commit passed at once: `logs_of_a_note_says_...`, `list debts` and `search --type debts` exit 2 (parser), and the usage cases; they guard behaviour that did not change.
- Commit ea1e52d: 3 e2e tests of `status.rs` and the view unit test failed; `status_with_an_alert_writes_nothing` passed at once (guard).
- No test guards a fix, so there is no old-code run.

## Rulings

- `links` in the JSON of `notes` is an array of the links as text (`MIL-0001`, `DRV-0001:path`, `path at commit`); `written_at` is Unix seconds, as the other JSON of the CLI. Cost if wrong: a reviewer may want one string, or a time text.
- `show` prints a note's code and drive links as `paths` lines (a field, not `link`, which is for entities) and entity links as `link about <id> <state> <title>`. The fields are the stored JSON minus `id`, `status`, `title`, `body` and the base's `links`; the scope is text; `claims` and the status records are the stored objects, one line per leaf (`claims by coder`).
- A malformed `--for` identifier is exit 2, a missing mission exit 1 (`shown::read`). `--scope MIS-0099` is not refused: it lists nothing.
- With `--json` the "has no touches" line and the strays go to stderr; stdout holds the objects only, none when empty.
- A value that is none of the model's (`--severity huge`) is exit 2 before the type check; so `--type trap --severity huge` names `huge`.
- `--status` is a text parsed by the command, not a clap enum, so a status of another type exits 2 with one line naming the type and its statuses. `--status` with `--all` is clap's conflict: exit 2, several lines on stderr.
- The `Shown` impls (milestone 3) and `kind_word` landed in the code commit of milestone 1, which reads them; the milestone 3 tests commit still fails on the not-kept messages.
- Milestone 1's stub commit declares every option of milestone 2, so that exit-2 tests fail on the stub instead of passing on clap's refusal.
- The three `logs` tests of `read.rs` became one over the six identifiers, with the same assertion.
- `search` of notes: the six arms of the `match` on `--type` stay (they cannot be reached); the notes are searched by a separate call when no type is given, so a search of a text is not a search by `--type`.

## Checklist, line by line (all met)

1. Default and `--all`: `notes::notes_lists_the_live_notes_of_the_six_types_oldest_first_and_all_lists_every_status` (17 notes, one in each status of each type, written with `minifactory note`); order: `notes::rows_are_in_written_order_then_type_order_then_identifier`.
2. `--status`, `--type`, exits: `notes::status_and_type_keep_what_they_name_and_a_status_a_type_lacks_is_a_usage_error`.
3. Rows, JSON, `none notes`, empty property: `each_row_is_type_id_status_scope_author_written_properties_then_the_title`, `an_agents_note_names_its_role_in_the_author_column`, `an_empty_property_is_a_dash_in_the_row_and_null_in_json` (refs written through the store), `json_is_one_object_per_line_with_the_fields_of_the_type`, `an_empty_listing_prints_none_notes_and_json_prints_nothing`.
4. Scope and property options: `scope_keeps_the_notes_at_that_scope_and_initiative_names_its_decision`, `each_property_option_keeps_the_types_that_have_it_with_that_value`, `a_stored_note_whose_property_is_empty_is_never_kept_by_that_property`, `a_property_a_type_lacks_or_a_value_that_is_none_is_a_usage_error`.
5. `--for`: `for_keeps_the_notes_with_a_code_link_a_touch_of_the_mission_matches` (second link, drive path, entity, no link), `for_combines_with_the_other_filters`, `for_a_mission_without_touches_says_so_first_and_lists_what_the_others_keep`, `for_a_mission_that_does_not_exist_fails_and_a_malformed_identifier_is_a_usage_error`.
6. `show`: `show_of_each_note_type_prints_the_form_of_another_entity_with_its_fields_and_links`, `show_json_holds_every_field_of_the_stored_note`, `show_prints_the_claims_and_the_status_records_of_a_moved_note`, and `read::show_and_log_of_a_note_that_does_not_exist_fail_naming_it`.
7. `log` and `search`: `log_of_each_note_type_prints_its_creation_and_each_move_with_their_actor`, `log_without_an_identifier_includes_the_events_of_the_notes_in_time_order`, `search_finds_each_note_type_by_a_word_of_its_title_and_by_a_word_of_its_body`.
8. `grep -rn "not kept in the store yet" crates/minifactory-cli/src` prints nothing (exit 1 of grep).
9. `status`: `status::a_raised_alert_waits_between_older_and_newer_items_with_its_command` (`waits ALR-0001 raised acknowledge Disk almost full`, then `next minifactory note acknowledge ALR-0001`, `waiting 3`), `an_acknowledged_or_closed_alert_leaves_the_inbox`, `no_other_note_waits_and_every_raised_alert_does` (open debt, defect, risk, note, active trap and an accepted risk are not listed).
10. View: `view::act_tests::a_raised_alert_is_listed_in_waiting_and_the_act_keys_offer_nothing_for_it`.
11. `notes::notes_writes_nothing_and_ignores_a_well_formed_role_marker` (`state_of` unchanged; four roles, three argument sets), `marker::a_read_command_ignores_a_malformed_marker` with `notes --all`, `help::the_help_of_notebook_names_an_archive_and_points_to_notes`, `help::the_help_lists_work_then_read_in_their_order`. `tests/cli/notebook.rs` is unchanged and passes.
12. Preserved behaviour: the changed existing tests are the Read list of `help.rs`, the read array of `marker.rs` (one row added), and the not-kept tests of `read.rs` named in milestone 3. `common.rs` `is_note` is stricter by one prefix (NB-0235).
13. fmt, clippy, tests: first line.
14. This report.

## Notebook candidates

- `show` prints the stored JSON leaf by leaf: a note with two claims prints `claims by coder` twice without saying which claim a line belongs to. A later mission can give claims a line each.
- `list` and `search --type` could take the note types and defer to `notes`; the milestone leaves them to `notes` (DEC-0046), and `list debts` is exit 2.
- The role instructions in `crates/minifactory-cli/instructions/` still name `notebook` (out of scope).
