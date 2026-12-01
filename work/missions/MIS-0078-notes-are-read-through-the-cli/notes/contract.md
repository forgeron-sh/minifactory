# Contract, MIS-0078

One row for each checklist line: the variants it ranges over and the test that proves each. Tests are in
`crates/minifactory-cli/tests/cli/` unless noted.

| # | Requirement | Variants | Tests |
| --- | --- | --- | --- |
| 1 | `notes` lists the live notes of the six types, oldest first; `--all` lists every status | six types x every status (17 notes) | `notes::notes_lists_the_live_notes_of_the_six_types_oldest_first_and_all_lists_every_status`, `notes::rows_are_in_written_order_then_type_order_then_identifier` |
| 2 | `--status`, `--type`, exits 2 | each of ten status words; each type alone and with `--all`; `fixed --all`, `pending`, `trap open`, `risk fixed`, `alert open`, `note accepted`, `debt raised` | `notes::status_and_type_keep_what_they_name_and_a_status_a_type_lacks_is_a_usage_error` |
| 3 | plain row, JSON, `none notes`, empty property | six types, two spaced values, an agent author, a stored note without properties | `notes::each_row_is_type_id_status_scope_author_written_properties_then_the_title`, `notes::an_agents_note_names_its_role_in_the_author_column`, `notes::an_empty_property_is_a_dash_in_the_row_and_null_in_json`, `notes::json_is_one_object_per_line_with_the_fields_of_the_type`, `notes::an_empty_listing_prints_none_notes_and_json_prints_nothing`, `notes::a_ref_the_store_skips_is_a_stray_and_the_rest_is_listed` |
| 4 | `--scope` and property options | project, mission, none, initiative, malformed; six property options; type lacking the property; empty stored property; bad value; repeated option | `notes::scope_keeps_...`, `notes::each_property_option_keeps_...`, `notes::a_stored_note_whose_property_is_empty_...`, `notes::a_property_a_type_lacks_...` |
| 5 | `--for` | second link matches, drive-only, entity-only, no link, no touches, missing mission, malformed id, with type/status/scope/property, JSON | `notes::for_keeps_...`, `notes::for_combines_with_the_other_filters`, `notes::for_a_mission_without_touches_...`, `notes::for_a_mission_that_does_not_exist_...` |
| 6 | `show` of the six types | plain, JSON, missing, claims and status records, entity links | `notes::show_of_each_note_type_...`, `notes::show_json_holds_every_field_...`, `notes::show_prints_the_claims_...`, `read::show_and_log_of_a_note_that_does_not_exist_...`, `read::what_to_run_for_a_missing_note_...` |
| 7 | `log` of the six types, `log` without identifier; `search` by title and by body | six types x creation and each move, human and agent actor; title hit and body hit for six types | `notes::log_of_each_note_type_...`, `notes::log_without_an_identifier_...`, `notes::search_finds_each_note_type_...`, `notes::search_reports_the_strays_...`, `read::a_hand_made_debt_ref_...`, `read::logs_of_a_note_says_...` |
| 8 | no "not kept in the store yet" in `src` | grep | command in the report |
| 9 | raised alert in `status` | order, line, next, count, acknowledged, closed, other notes, project scope alert | `status::a_raised_alert_waits_...`, `status::an_acknowledged_or_closed_alert_...`, `status::no_other_note_waits_...`, `status::status_with_an_alert_writes_nothing` |
| 10 | view lists it, no act | listed, keys empty, keys do nothing | `view::act_tests::a_raised_alert_is_listed_in_waiting_...` (unit) |
| 11 | reads write nothing, ignore marker; notebook help; `--help` | roles coder, reviewer, author, fixer; plain and JSON | `notes::notes_writes_nothing_and_ignores_a_well_formed_role_marker`, `marker::a_read_command_ignores_a_malformed_marker`, `help::the_help_of_notebook_names_an_archive_and_points_to_notes`, `help::the_help_lists_work_then_read_in_their_order` |

Rulings where the mission leaves room:

- `links` in the JSON of `notes` is an array of the links as text, one per link (`MIL-0001`, `DRV-0001:path`, `path at commit`).
- `written_at` in JSON is Unix seconds, as the other JSON of the CLI.
- `show` prints a note's code and drive links as `paths` lines (a field), because `link` lines are for entities; entity links are `link about <id> <state> <title>`.
- A malformed `--for` identifier is exit 2; a missing mission is exit 1 (`shown::read`).
- With `--json`, the "has no touches" line and the strays go to stderr, the rows stay the only stdout.
