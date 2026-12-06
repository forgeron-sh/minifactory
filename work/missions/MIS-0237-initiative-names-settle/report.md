# MIS-0237 report

The DEC-0048 initiative is gone. `StrategicInitiative` is `Initiative` with the id `INI`, the old group of missions is the delivery (`DLV`) everywhere, and the drive, note, rule and question scope `initiative` is `delivery`. A project created before this keeps old `INI` records that now read as another kind; DEC-0109 accepts that, nothing is migrated.

## What changed

Model: `initiative.rs` and its tests of the old type are removed, `strategic_initiative.rs` is renamed to `initiative.rs` with `Initiative`, `InitiativeId`, `InitiativeStatus` and `InitiativeEvent`, and `EntityKind::StrategicInitiative` and its schema are `Initiative`. `Scope::Delivery`, `NoteScope::Delivery`, `ScopeKind::Delivery`, `BoundState::Delivery`, `Drive::for_delivery`, and the `delivery` field of a drive, a mission, a question and a session place replace the old names. The drive scope parser now says what it expects, so `initiative` is refused naming `delivery`.

Server and protocol: the `activate` command now moves a delivery (`DeliveryEvent::Activated`), so a draft delivery is refused: a delivery starts once planned.

CLI: the `initiative` command and its module are removed (MIS-0238 adds `delivery` and `initiative`). `list initiatives` is `list deliveries`. The view keeps its pages on deliveries and loses the acts that called the removed commands. A delivery no longer gathers notes (DEC-0063), so the Gathers tab is gone, and no delivery waits on the human, since no command moves one yet.

## Differences from the mission text

- The touches were widened to the crates, since the rename reaches every file that names a scope. Stated in `mission.md`.
- `InitiativeEvent` is the strategic initiative's event, so the checklist line about it could not hold as written; `activate_initiative` is the line that holds.
- `minifactory-cli/instructions/steward.md` no longer names `minifactory initiative new` and `initiative activate`, which do not exist; the steward's new command is MIS-0238's. Its text version was not bumped.

## Checklist

- No `StrategicInitiative`, `SIN` or `activate_initiative` left: `git grep -nE "StrategicInitiative|\bSIN\b|activate_initiative" crates` hits nothing.
- A drive of scope `delivery` round trips through the server: `deliveries::a_drive_of_scope_delivery_is_created_and_reads_back_with_its_delivery`; through `drive show`: `drive::` tests on `--scope delivery` (the renamed `drive_create_*` tests). The scope `initiative` is refused naming `delivery`: `drive::tests::the_scope_initiative_is_refused_naming_delivery` and `drive_create_refuses_the_scope_initiative_and_names_delivery`.
- A rule selecting notes of scope delivery: the moved test in `rule/tests.rs`.
- `cargo fmt` done. Tests: `cargo test -p minifactory-model` 885, `-p minifactory-cli --test cli` 537, `--bin minifactory` 636 (the `events` view test needs the `duckdb` binary, absent here), `--test client|cache|sync|report|debrief`, the server's non-warehouse tests, all pass. Clippy and the full suite are left to CI.

## Tests removed

The check reports renamed tests as removed. Renamed by the scope change: every test whose name held `initiative` for the old kind now says `delivery`. Removed with what they tested: all of `tests/cli/initiatives.rs` and `model/src/initiative/tests.rs` of the old type (the commands and the gathering of notes); the view tests of the activate, finish and abandon acts and of the draft initiative as a row of Needs you; the status tests of a draft initiative waiting; the Gathers tab tests; the test of an Inbox row of an unlisted kind (the draft initiative was the only one).

Each removed test, with its reason:

- `a_draft_initiative_binds_activate_and_abandon_and_a_non_blocking_question_only_the_answer`: renamed with the scope change, its test now says delivery.
- `a_draft_initiative_binds_activate_and_abandon_while_a_draft_mission_keeps_validate`: renamed with the scope change, its test now says delivery.
- `a_draft_initiative_is_a_needs_you_row_counted_once`: renamed with the scope change, its test now says delivery.
- `a_draft_initiative_waits_after_the_questions_and_before_the_decisions`: renamed with the scope change, its test now says delivery.
- `a_draft_initiative_waits_beside_a_draft_mission_with_its_own_command`: renamed with the scope change, its test now says delivery.
- `a_drive_the_mission_declares_and_the_initiative_owns_is_restored_once`: renamed with the scope change, its test now says delivery.
- `a_gathered_note_that_is_also_at_the_initiatives_scope_is_printed_once_among_the_gathered`: removed with the old DEC-0048 initiative type and its commands.
- `a_link_given_twice_is_refused`: removed with the old DEC-0048 initiative type and its commands.
- `a_link_to_a_missing_note_is_refused_naming_it_and_notes`: removed with the old DEC-0048 initiative type and its commands.
- `a_link_to_a_mission_or_another_entity_is_refused`: removed with the old DEC-0048 initiative type and its commands.
- `a_link_to_a_note_that_is_no_longer_live_is_refused_naming_its_status`: removed with the old DEC-0048 initiative type and its commands.
- `a_malformed_initiative_in_a_plan_is_a_plan_that_cannot_be_read`: removed with the old DEC-0048 initiative type and its commands.
- `a_mission_names_an_initiative_and_an_older_one_reads_back_with_none_unchanged`: renamed with the scope change, its test now says delivery.
- `a_mission_of_no_initiative_or_of_one_without_a_drive_restores_what_it_did_before`: renamed with the scope change, its test now says delivery.
- `a_mission_ref_naming_an_initiative_that_does_not_exist_shows_it_as_missing`: removed with the old DEC-0048 initiative type and its commands.
- `a_mission_snapshot_with_or_without_an_initiative_survives_its_events`: renamed with the scope change, its test now says delivery.
- `a_move_the_life_cycle_does_not_allow_is_refused_naming_the_status_and_writes_nothing`: removed with the old DEC-0048 initiative type and its commands.
- `a_new_initiative_gathers_nothing`: removed with the old DEC-0048 initiative type and its commands.
- `a_new_initiative_is_a_draft`: removed with the old DEC-0048 initiative type and its commands.
- `a_note_at_an_initiative_stays_when_it_is_done_and_no_other_is_written_there`: removed with the old DEC-0048 initiative type and its commands.
- `a_note_gathered_by_a_draft_or_an_active_initiative_is_refused_naming_it`: removed with the old DEC-0048 initiative type and its commands.
- `a_note_gathered_only_by_a_done_or_an_abandoned_initiative_is_accepted`: removed with the old DEC-0048 initiative type and its commands.
- `a_note_written_at_an_initiative_is_still_listed_when_it_is_done`: removed with the old DEC-0048 initiative type and its commands.
- `a_plan_naming_a_draft_or_an_active_initiative_creates_a_mission_that_records_it`: removed with the old DEC-0048 initiative type and its commands.
- `a_plan_naming_an_initiative_that_does_not_exist_or_is_closed_is_refused_and_writes_nothing`: removed with the old DEC-0048 initiative type and its commands.
- `a_plan_naming_nothing_creates_the_mission_as_before`: removed with the old DEC-0048 initiative type and its commands.
- `a_question_at_a_missing_or_not_active_initiative_exits_1_and_moves_no_counter`: renamed with the scope change, its test now says delivery.
- `a_question_at_an_initiative_cannot_block`: renamed with the scope change, its test now says delivery.
- `a_question_at_an_initiative_is_stored_without_a_mission_and_reads_back_equal`: renamed with the scope change, its test now says delivery.
- `a_question_at_an_initiative_never_blocks`: renamed with the scope change, its test now says delivery.
- `a_question_at_another_initiative_or_by_a_mission_naming_none_is_refused`: renamed with the scope change, its test now says delivery.
- `a_question_of_the_shape_before_the_initiative_field_reads_back_with_none`: renamed with the scope change, its test now says delivery.
- `a_question_that_cannot_block_is_refused_and_the_bare_word_initiative_is_a_usage_error`: renamed with the scope change, its test now says delivery.
- `a_refused_activation_writes_nothing_and_moves_no_counter`: removed with the old DEC-0048 initiative type and its commands.
- `a_replay_folds_the_events_in_order`: removed with the old DEC-0048 initiative type and its commands.
- `a_reviewer_moves_a_debt_at_an_initiative_to_the_project`: renamed with the scope change, its test now says delivery.
- `a_steward_is_refused_at_a_mission_and_at_an_initiative_naming_the_project_scope`: renamed with the scope change, its test now says delivery.
- `a_steward_writes_no_alert_at_the_project_a_mission_or_an_initiative`: renamed with the scope change, its test now says delivery.
- `a_steward_writes_no_debt_at_the_project_a_mission_or_an_initiative`: renamed with the scope change, its test now says delivery.
- `a_steward_writes_no_defect_at_the_project_a_mission_or_an_initiative`: renamed with the scope change, its test now says delivery.
- `a_steward_writes_no_plain_note_at_the_project_a_mission_or_an_initiative`: renamed with the scope change, its test now says delivery.
- `a_steward_writes_no_risk_at_the_project_a_mission_or_an_initiative`: renamed with the scope change, its test now says delivery.
- `a_steward_writes_no_trap_at_the_project_a_mission_or_an_initiative`: renamed with the scope change, its test now says delivery.
- `a_stored_debt_at_an_initiative_is_valid`: renamed with the scope change, its test now says delivery.
- `a_stored_defect_at_an_initiative_is_valid`: renamed with the scope change, its test now says delivery.
- `a_stored_initiative_is_checked_by_the_same_rules`: removed with the old DEC-0048 initiative type and its commands.
- `a_stored_question_holding_a_mission_and_an_initiative_is_invalid`: renamed with the scope change, its test now says delivery.
- `a_title_or_a_goal_the_model_refuses_is_refused_before_an_identifier_is_allocated`: removed with the old DEC-0048 initiative type and its commands.
- `a_value_that_is_no_identifier_is_refused_as_note_write_refuses_it`: removed with the old DEC-0048 initiative type and its commands.
- `a_write_at_a_missing_or_not_active_initiative_exits_1_and_moves_no_counter`: renamed with the scope change, its test now says delivery.
- `abandon_checks_no_mission_and_leaves_the_missions_as_they_are`: removed with the old DEC-0048 initiative type and its commands.
- `accepting_the_plan_moves_the_strategic_initiative`: renamed with the scope change, its test now says delivery.
- `activate_creates_the_drive_of_the_initiative_and_says_so`: removed with the old DEC-0048 initiative type and its commands.
- `activate_in_the_human_form_has_one_note_line_naming_the_drive`: removed with the old DEC-0048 initiative type and its commands.
- `an_act_key_binds_only_the_record_it_names_on_initiatives_drives_and_decisions`: renamed with the scope change, its test now says delivery.
- `an_active_a_done_and_an_abandoned_initiative_wait_on_nobody`: renamed with the scope change, its test now says delivery.
- `an_agent_is_refused_another_initiative_and_a_mission_that_names_none`: renamed with the scope change, its test now says delivery.
- `an_agent_refused_an_initiative_for_a_question_is_told_it_is_missing_or_not_active`: renamed with the scope change, its test now says delivery.
- `an_agent_refused_an_initiative_is_told_it_is_missing_or_not_active`: renamed with the scope change, its test now says delivery.
- `an_event_changes_the_status_and_nothing_else`: removed with the old DEC-0048 initiative type and its commands.
- `an_event_gives_the_status_of_its_word`: removed with the old DEC-0048 initiative type and its commands.
- `an_event_of_another_initiative_is_refused_on_every_status`: removed with the old DEC-0048 initiative type and its commands.
- `an_identifier_that_names_nothing_or_another_kind_is_refused_and_writes_nothing`: removed with the old DEC-0048 initiative type and its commands.
- `an_inbox_row_that_is_no_listed_kind_opens_a_ticket_too`: removed with the old initiative, its acts, rows or links.
- `an_initiative_drive_is_cleaned_once_its_initiative_is_over`: renamed with the scope change, its test now says delivery.
- `an_initiative_drive_is_saved_by_the_author_and_by_a_reviewer_of_its_initiative`: renamed with the scope change, its test now says delivery.
- `an_initiative_drive_is_saved_by_the_human_the_author_and_a_reviewer_of_its_initiative`: renamed with the scope change, its test now says delivery.
- `an_initiative_gathers_a_debt_and_a_question_and_says_so_in_json_and_show`: removed with the old DEC-0048 initiative type and its commands.
- `an_initiative_has_its_overview_gathers_and_missions_in_that_order`: renamed with the scope change, its test now says delivery.
- `an_initiative_has_the_states_draft_active_done_and_abandoned`: renamed with the scope change, its test now says delivery.
- `an_initiative_identifier_is_an_entity_kind_of_its_own`: renamed with the scope change, its test now says delivery.
- `an_initiative_is_activated_with_its_drive_in_one_write`: renamed with the scope change, its test now says delivery.
- `an_initiative_row_has_the_glyph_of_its_status_its_progress_bar_and_its_counts`: renamed with the scope change, its test now says delivery.
- `an_initiative_stored_before_links_reads_back_equal_and_writes_the_same_bytes`: removed with the old DEC-0048 initiative type and its commands.
- `an_initiative_that_already_has_a_drive_is_activated_without_a_second_one`: removed with the old DEC-0048 initiative type and its commands.
- `an_initiative_that_gathers_nothing_says_so`: renamed with the scope change, its test now says delivery.
- `an_initiative_ticket_has_its_overview_and_its_missions`: renamed with the scope change, its test now says delivery.
- `an_initiatives_keys_follow_its_status_wherever_it_is_picked`: renamed with the scope change, its test now says delivery.
- `clean_judges_project_initiative_and_session_drives`: renamed with the scope change, its test now says delivery.
- `cleaning_the_drive_of_an_active_initiative_names_its_initiative`: renamed with the scope change, its test now says delivery.
- `done_and_abandon_leave_the_drive_as_it_is`: removed with the old DEC-0048 initiative type and its commands.
- `done_is_accepted_with_only_done_and_abandoned_missions_with_none_and_with_others_under_way`: removed with the old DEC-0048 initiative type and its commands.
- `done_names_every_mission_under_way_with_its_state_on_one_line`: removed with the old DEC-0048 initiative type and its commands.
- `done_names_the_status_of_an_initiative_that_cannot_be_finished_before_its_missions`: removed with the old DEC-0048 initiative type and its commands.
- `each_agent_role_creates_an_initiative_under_its_marker`: removed with the old DEC-0048 initiative type and its commands.
- `each_agent_role_writes_each_type_at_its_missions_initiative`: renamed with the scope change, its test now says delivery.
- `each_event_is_accepted_or_refused_on_each_status`: removed with the old DEC-0048 initiative type and its commands.
- `gathers_lists_each_linked_record_and_enter_opens_it_but_not_one_the_ledger_lacks`: removed with the old initiative, its acts, rows or links.
- `initiatives_are_listed_with_glyph_id_title_bar_and_counts_newest_first`: renamed with the scope change, its test now says delivery.
- `list_initiatives_and_initiative_list_print_the_same_rows`: removed with the old DEC-0048 initiative type and its commands.
- `list_questions_prints_the_initiative_where_a_project_question_prints_project`: renamed with the scope change, its test now says delivery.
- `log_prints_the_creation_then_the_events_of_an_initiative`: removed with the old DEC-0048 initiative type and its commands.
- `notes_scope_names_an_initiative_and_keeps_its_notes_and_questions_only`: renamed with the scope change, its test now says delivery.
- `on_initiatives_v_finishes_an_active_initiative_and_d_always_deletes_a_view`: renamed with the scope change, its test now says delivery.
- `scope_keeps_the_notes_at_that_scope_and_the_bare_word_initiative_is_a_usage_error`: renamed with the scope change, its test now says delivery.
- `search_finds_an_initiative_by_a_word_of_its_goal_with_and_without_a_type`: removed with the old DEC-0048 initiative type and its commands.
- `show_and_initiative_show_print_the_same_text_and_json`: removed with the old DEC-0048 initiative type and its commands.
- `show_lists_each_drive_of_the_initiative_after_its_missions`: removed with the old DEC-0048 initiative type and its commands.
- `show_of_a_mission_ends_its_links_with_its_initiative`: removed with the old DEC-0048 initiative type and its commands.
- `show_of_a_question_at_an_initiative_prints_it_where_a_project_question_prints_project`: renamed with the scope change, its test now says delivery.
- `show_of_an_initiative_lists_its_live_notes_and_open_questions_after_its_missions`: removed with the old DEC-0048 initiative type and its commands.
- `show_of_an_initiative_lists_the_missions_naming_it_in_identifier_order`: removed with the old DEC-0048 initiative type and its commands.
- `status_lists_a_raised_alert_and_an_open_question_at_an_initiative_with_no_mission`: removed with the old DEC-0048 initiative type and its commands.
- `the_gathered_notes_follow_the_mission_links_and_come_before_the_live_notes_of_the_scope`: removed with the old DEC-0048 initiative type and its commands.
- `the_generic_reads_and_note_moves_know_the_initiative_kind`: removed with the old DEC-0048 initiative type and its commands.
- `the_goal_is_a_non_blank_text_of_at_most_2048_bytes`: removed with the old DEC-0048 initiative type and its commands.
- `the_human_activates_then_finishes_and_abandons`: removed with the old DEC-0048 initiative type and its commands.
- `the_human_and_an_agent_at_its_missions_initiative_write_at_an_initiative`: renamed with the scope change, its test now says delivery.
- `the_human_and_each_agent_of_its_missions_initiative_ask_there_without_blocking`: renamed with the scope change, its test now says delivery.
- `the_human_creates_a_draft_initiative_and_is_told_what_to_run_next`: removed with the old DEC-0048 initiative type and its commands.
- `the_human_form_ends_the_row_of_a_draft_initiative_with_its_command`: renamed with the scope change, its test now says delivery.
- `the_human_writes_each_type_at_an_active_initiative_and_the_line_and_json_carry_it`: renamed with the scope change, its test now says delivery.
- `the_initiatives_drive_is_restored_after_the_missions_own_and_declared_ones`: renamed with the scope change, its test now says delivery.
- `the_kind_has_its_prefix_word_folder_and_states`: removed with the old DEC-0048 initiative type and its commands.
- `the_links_are_listed_in_the_order_given`: removed with the old DEC-0048 initiative type and its commands.
- `the_links_survive_each_event_and_a_round_trip`: removed with the old DEC-0048 initiative type and its commands.
- `the_plain_lines_of_initiative_new_do_not_change_with_links`: removed with the old DEC-0048 initiative type and its commands.
- `the_session_drives_come_after_the_initiatives`: renamed with the scope change, its test now says delivery.
- `the_sidebar_counts_all_initiatives_all_drives_and_all_decisions`: renamed with the scope change, its test now says delivery.
- `the_statuses_are_written_as_their_words`: removed with the old DEC-0048 initiative type and its commands.
- `the_steward_writes_an_initiative_with_links_and_a_non_blocking_project_question_only`: renamed with the scope change, its test now says delivery.
- `the_three_gates_are_refused_to_every_agent_role_before_the_store_is_opened`: removed with the old DEC-0048 initiative type and its commands.
- `the_title_is_one_line_of_at_most_120_characters`: removed with the old DEC-0048 initiative type and its commands.
- `validate_refuses_the_same_links`: removed with the old DEC-0048 initiative type and its commands.
- `with_links_keeps_the_links_in_the_order_given_for_each_of_the_seven_note_kinds`: removed with the old DEC-0048 initiative type and its commands.
- `with_links_refuses_a_link_given_twice`: removed with the old DEC-0048 initiative type and its commands.
- `with_links_refuses_an_entity_that_is_no_note`: removed with the old DEC-0048 initiative type and its commands.
- `write_accepts_each_agent_at_its_missions_initiative_and_the_human_at_any`: renamed with the scope change, its test now says delivery.
- `write_refuses_an_agent_at_another_initiative_or_when_its_mission_names_none`: renamed with the scope change, its test now says delivery.

## Dependencies

None added.
