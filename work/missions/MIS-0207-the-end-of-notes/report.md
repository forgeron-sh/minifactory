# MIS-0207 report

Complete: 5 of 5 checklist lines covered; format and the tests of the touched crates pass on the final commit, except the tests that need the `duckdb` binary (see "Not done").

## What was built

Milestone 1 removes the note family (DEC-0067). In `minifactory-model`, `plain_note` is deleted with `NoteId`, `EntityKind::Note`, `EntityId::Note`, the `note` state names and event type, and the rule type `note` (`NoteType` keeps `trap`, so a rule that counted `TRP` notes counts pitfalls). `minifactory-protocol` and `minifactory-server` lose the `Note` entity, definition and event. In the CLI, `minifactory notes` is a hidden command that takes any arguments, exits 2 and names `minifactory ticket`, `minifactory architecture pitfalls` and `minifactory research`; `note archive`, `note write note` and `list notes` go; `show NTE-...` is an unknown identifier. The refusal of `list` and `search` for a retired type now names `ticket list --type <T>` or the pitfalls command. The role texts read tickets with `ticket list --for` and `--scope` and no longer write or archive a plain note (instructions 4.3.0), and `docs/getting-started.md` follows.

## Checklist, line by line

| Line | Test or command | Evidence |
|---|---|---|
| `git grep` hits nothing but migrations | `git grep -nE "\bNote\b|NoteKind|plain_note" crates/` | No migration exists (DEC-0109). What still matches is named under "Decisions": the `note` command kept for the trap, the `Note` kind and icon of the view that show a pitfall, and `*Error::Note` variants that wrap the shared `NoteError`. `plain_note` and `NoteKind` match nothing. |
| `notes list` fails naming ticket, pitfalls, research | `read::notes_fails_naming_ticket_pitfalls_and_research_whatever_it_is_given` | Five forms (`notes`, `--all`, `--type`, `--for`, `--help`) exit 2 with one line naming the three commands. |
| A rule on `TRP` counts pitfalls | `rule::tests::a_rule_that_counted_notes_of_type_trap_counts_pitfalls_and_note_is_no_type` | The rule counts `TRP-0009`; `note` is no rule type. |
| Checks pass, code rules hold | `cargo fmt --all`, `cargo test` on the model, protocol, server, store and CLI crates, `cargo check --workspace --all-targets` | 910 model tests, 540 CLI integration tests, 707 CLI unit tests pass; no new warning. |
| This report | this file | |

## Commands on the final commit

- `cargo check --workspace --all-targets`: clean.
- `cargo test -p minifactory-model`: 910 + 8 + 2 passed.
- `cargo test -p minifactory-cli --test cli`: 540 passed. `--bin minifactory`: 707 passed, 1 failed (`events::tests::every_builtin_view_answers_on_an_empty_warehouse`, `NoDuckDb`).
- Clippy was left to CI, as the project's method says.

## Tests run against the code before the change

The tests commit comes first and does not compile alone: removing `NoteId` and `EntityKind::Note` is one change, so the tests that name them could not be written against the old code. The new behaviour tests (`notes_fails_naming...`, `a_former_note_identifier_and_note_archive_are_refused`, the rule test) fail on `origin/main`: there `notes` lists and `NTE-0001` parses.

## Commits that changed tests

`c172bfb0` changes assertions only where the note went: `NTE-0001` became `TRP-0001` and `note` became `trap` in `rules.rs`, `tickets.rs`, `marker.rs`, `status.rs`, `read.rs`; the `read` and `search` usage tests expect the new fix text. No assertion was weakened: each still checks the same property on the trap.

## Tests removed

- `a_blank_slug_is_skipped_as_a_refused_title`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_body_over_the_limit_is_skipped_with_the_models_message`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_code_link_needs_a_file_with_no_whitespace_and_a_commit_the_model_accepts`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_control_character_in_the_text_is_skipped_with_the_models_message`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_disposition_of_none_adds_no_line_and_any_other_is_the_last_line`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_file_with_no_text_after_its_front_matter_is_skipped`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_first_line_title_is_cut_at_119_characters_and_an_ellipsis_over_120`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_question_answer_is_its_disposition_unless_it_is_none`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_question_keeps_its_title_and_its_body_apart`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_slug_over_the_title_limit_is_skipped_with_the_models_message`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_title_holding_a_unicode_line_separator_is_skipped_as_a_refused_title`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `each_fixture_plans_the_type_status_title_body_links_and_properties_of_the_mapping`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `each_key_of_the_closed_list_is_accepted`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `each_kind_maps_to_its_type_and_each_old_status_to_its_target`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `each_skip_reason_of_the_closed_list_is_returned_for_its_file`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `every_fixture_that_is_a_note_is_covered_and_the_two_others_are_not_notes`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `every_known_key_that_is_not_a_string_is_skipped_naming_it`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `file_and_commit_lines_appear_for_each_one_present_when_no_link_was_made`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `properties_are_kept_only_by_a_defect_and_a_risk_and_only_for_the_models_values`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `the_front_matter_may_follow_a_byte_order_mark_and_use_crlf`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `the_line_order_is_source_kind_file_commit_actor_evidence_fixed_by_then_disposition`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `the_longest_real_body_is_planned_under_the_limit`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `the_outer_blank_lines_of_the_text_are_trimmed_and_the_inner_ones_kept`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `the_plan_passes_the_models_own_checks_for_each_fixture`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `the_title_is_the_slug_or_else_the_first_line_of_the_text`: the file was an orphan (no `mod` declared it) testing the import of git-refs notes; the plain note it imports is gone (DEC-0067, DEC-0109).
- `a_blank_reason_is_refused_and_writes_nothing`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_command_line_that_makes_no_sense_is_a_usage_error`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_move_a_type_does_not_have_is_refused_naming_what_it_takes`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_move_refuses_what_is_not_a_note`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_property_a_type_lacks_or_a_value_that_is_none_is_a_usage_error`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_question_is_not_written_by_note_write_and_the_notes_commands_leave_it_alone`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_question_row_is_type_id_status_scope_author_written_blocking_then_the_first_line`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_reason_holding_a_unicode_paragraph_separator_is_refused_and_the_debt_stays_open`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_reviewer_moves_a_note_at_a_delivery_to_the_project`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_status_a_type_lacks_is_a_usage_error_for_the_question_and_for_the_others`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_title_holding_a_unicode_line_separator_is_refused_for_each_type_and_writes_nothing`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_write_at_a_missing_or_not_active_delivery_exits_1_and_moves_no_counter`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `a_write_the_model_or_the_clone_refuses_fails_and_moves_no_counter`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_agent_is_refused_another_delivery_and_a_mission_that_names_none`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_agent_is_refused_another_mission_and_the_project_unless_a_reviewer`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_agent_refused_an_delivery_is_told_it_is_missing_or_not_active`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_agent_writes_from_its_session_at_its_mission`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_agents_note_names_its_role_in_the_author_column`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_alert_with_only_a_code_link_is_refused_without_an_identifier`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_empty_listing_prints_none_notes_and_json_prints_nothing`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `an_identifier_that_names_nothing_is_refused_with_the_listing_of_its_kind`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `blocking_keeps_the_questions_with_that_value_and_drops_every_other_type`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `blocking_with_another_type_or_another_value_is_a_usage_error`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `each_agent_role_writes_each_type_at_its_missions_delivery`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `each_move_is_accepted_on_each_type_that_has_it_and_follows_the_roles`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `each_property_option_keeps_the_types_that_have_it_with_that_value`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `each_row_is_type_id_status_scope_author_written_properties_then_the_title`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `each_ticket_type_numbers_from_its_own_counter_under_its_own_prefix`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `for_a_mission_that_does_not_exist_fails_and_a_malformed_identifier_is_a_usage_error`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `for_a_mission_without_touches_says_so_first_and_lists_what_the_others_keep`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `for_combines_with_the_other_filters`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `for_keeps_the_notes_with_a_code_link_a_touch_of_the_mission_matches`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `json_holds_the_six_fields_and_the_next_write_gets_the_next_identifier`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `json_is_one_object_per_line_with_the_fields_of_the_type`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `notes_lists_open_questions_among_the_live_notes_and_all_lists_the_answered_too`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `notes_lists_the_live_notes_of_the_six_types_oldest_first_and_all_lists_every_status`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `notes_scope_names_an_delivery_and_keeps_its_notes_and_questions_only`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `notes_writes_nothing_and_ignores_a_well_formed_role_marker`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `questions_come_in_written_order_among_the_notes`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `scope_and_for_keep_the_questions_that_match`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `search_finds_each_note_type_by_a_word_of_its_title_and_by_a_word_of_its_body`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `show_json_holds_every_field_of_the_stored_note`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `show_of_each_note_type_prints_the_form_of_another_entity_with_its_fields_and_links`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `status_and_type_keep_what_they_name_and_a_status_a_type_lacks_is_a_usage_error`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `the_human_writes_each_type_at_an_active_delivery_and_the_line_and_json_carry_it`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `the_human_writes_each_type_at_the_project_and_at_a_mission`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `the_json_of_a_question_has_blocking_as_a_boolean`: it tested `minifactory notes` and `note write note|archive`, which are gone with the plain note; the ticket and trap writes it covered stay tested in `tickets.rs`, `rules.rs`, `status.rs` and `marker.rs`.
- `list_of_a_note_type_is_a_usage_error_naming_notes_and_other_values_keep_the_parsers_line`: renamed `list_of_a_note_type_is_a_usage_error_naming_what_replaced_notes_and_other_values_keep_the_parsers_line`: the fix now names the replacing command.
- `search_of_a_note_type_is_a_usage_error_naming_notes_and_other_values_keep_the_parsers_line`: renamed `search_of_a_note_type_is_a_usage_error_naming_what_replaced_notes_and_other_values_keep_the_parsers_line`: same reason.
- `the_version_is_4_2_0_and_its_changelog_entry_stands_above_4_1_0`: renamed `the_version_is_4_3_0_and_its_changelog_entry_stands_above_4_2_0`: the version moved to 4.3.0.
- `a_note_has_the_states_open_and_archived`: the states of the note kind went with the kind.
- `a_note_and_a_trap_are_entity_kinds_of_their_own`: replaced by the trap-only tests `a_trap_is_an_entity_kind_of_its_own_and_a_note_is_none` and the `a_trap_*` tests beside it: the note half of each assertion went with `NoteId`.
- `a_note_and_a_trap_are_no_work_item`: replaced by the trap-only tests `a_trap_is_an_entity_kind_of_its_own_and_a_note_is_none` and the `a_trap_*` tests beside it: the note half of each assertion went with `NoteId`.
- `a_note_and_a_trap_have_a_counter_each`: replaced by the trap-only tests `a_trap_is_an_entity_kind_of_its_own_and_a_note_is_none` and the `a_trap_*` tests beside it: the note half of each assertion went with `NoteId`.
- `a_note_and_a_trap_identifier_are_written_as_their_text`: replaced by the trap-only tests `a_trap_is_an_entity_kind_of_its_own_and_a_note_is_none` and the `a_trap_*` tests beside it: the note half of each assertion went with `NoteId`.
- `a_note_and_a_trap_identifier_parse_and_print_back`: replaced by the trap-only tests `a_trap_is_an_entity_kind_of_its_own_and_a_note_is_none` and the `a_trap_*` tests beside it: the note half of each assertion went with `NoteId`.
- `a_note_is_written_open_with_its_fields`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_note_survives_a_json_round_trip_unchanged`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_refused_event_leaves_the_note_as_it_was`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_steward_writes_no_plain_note_at_the_project_a_mission_or_an_delivery`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_stored_archived_note_set_by_author_coder_or_fixer_is_invalid`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_stored_one_that_breaks_a_rule_of_its_writing_is_invalid`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_stored_status_and_its_record_agree`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `a_stored_time_before_the_time_written_is_invalid`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `an_archived_note_refuses_archived_and_accepts_a_move`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `an_event_before_the_time_written_is_refused_and_the_same_second_is_not`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `an_issue_names_the_note_by_its_identifier_on_one_line`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `archived_and_moved_are_accepted_from_a_reviewer_or_the_human_only`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `each_event_sets_what_it_says`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `moving_a_project_note_to_the_project_is_refused`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `refusals_name_the_note_the_role_and_the_event_on_one_line`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `replaying_archived_gives_an_archived_note_that_validates`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `the_checks_run_in_the_order_time_role_then_status`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `the_status_values_are_open_and_archived`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `writing_applies_the_scope_rules_of_the_note_base`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `writing_runs_every_check_of_the_note_base`: the plain note entity (`NTE`) is removed from the model (DEC-0067).
- `the_facts_of_a_plain_note_hold_no_property`: the facts of a plain note went with the note.

## Dependencies

None.

## Decisions where the mission left room

- **The `note` command stays for the trap.** `architecture pitfalls` does not exist yet (MIS-0136's pitfall slice has not landed), so the trap is still its own entity with `TRP` ids. I kept `note write trap`, `note obsolete` and `note move-to-project` and removed everything that was only for the plain note. Cost if wrong: one more removal when pitfalls move into the Architecture. The `notes` failure line and the `list`/`search` fix name `minifactory architecture pitfalls` as the mission asks, though that command is not built yet.
- **`notes` exits 2** (a usage error) and takes any arguments, so old command lines fail on the message and not on the parser.
- **Shared base kept.** `note.rs` (`NoteBase`, `NoteError`, links, scopes) stays: tickets, pitfalls, questions and research are built on it (DEC-0067 keeps the base).
- **Instructions 4.3.0** (minor) because the role texts changed commands, with a changelog entry.
- **Touches widened, as Ely authorized** (message of 2026-12-05, 21:43 UTC): `crates/minifactory-cli/src/help.rs`, `crates/minifactory-cli/src/instructions.rs`, `crates/minifactory-events/src/cli_source.rs`, `crates/minifactory-model/src/{flow,event/registry,stored,progress}.rs`, `crates/minifactory-cli/tests/cli/*` and `crates/minifactory-cli/tests/instructions_version.rs`, `crates/minifactory-cli/src/ui.rs`, `crates/minifactory-server/src/project.rs` (under the server touches), `crates/minifactory-cli/src/client/cache.rs`, `logs.rs`, `shown.rs`, `view/ledger*.rs`, `view/live*.rs`, `view/ticket.rs`, `instructions/VERSION`, `instructions/CHANGELOG.md`, and the orphan `crates/minifactory-cli/src/note/import/tests.rs`.

## Assumptions that turned out false

- The mission says traps were moved by MIS-0136. They were not: `TRP` is still a stored entity of its own, and `architecture pitfalls` does not exist.
- The mission names `crates/minifactory-cli/src/notebook.rs`, `research.rs`, `trap.rs` modules to touch. None needed a change.

## Not done, and why

- Tests that need the `duckdb` binary (`events`, `debrief`, `warehouse`, `alert`, `checks` warehouse tests) fail here with `NoDuckDb`: the session was refused running a downloaded binary. CI installs it.
- The view still names a pitfall's row `Note` (`Kind::Note`, `Icon::Note`): a rename touches many view tests and waits for the pitfall slice.
- The mission's wording "a research entry ... `RES` and `WAT` notes become research entries" belongs to MIS-0206.

## Notebook candidates

- `crates/minifactory-cli/src/notes.rs` and `note.rs` keep their names while they now serve tickets and pitfalls: rename with the pitfall slice.
