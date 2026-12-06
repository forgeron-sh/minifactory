# MIS-0264 report

Two milestone commits on `claude/mis-0264-retire-the-steward`. Nothing in `crates`, `instructions`, `.claude` or `.minifactory` names the steward any more, except the changelog's history and one new changelog entry that says it was retired.

## What changed

Milestone 1. `Role::Steward` is `Role::Triage` with the same project-bound handling (no mission, a drive bound to the project, non-blocking questions at the project scope only). `Origin::Steward` is `Origin::Triage`, and the server still refuses an initiative written by it. `AgentRole::Steward` is `AgentRole::Triage`. `run --steward` is `run --triage`, `delivery new` marks a triage proposal `origin = triage`. The `[steward]` table, `rule/steward.rs` (`steward_due`, `StewardDue`), `RuleError::Steward`, the `steward_due_now` and `steward_line` of the CLI, the `rules check` line, the Project page line, the init text and the Settings key `steward-every` (`Setting::StewardEvery`, `Flow::steward_every`) are removed. A `[triage]` or any table other than `[[rule]]` in `rules.toml` is now an unknown key. `agents <name> status` gives the trigger for every agent, with no mission counter. `steward.md` is deleted.

Milestone 2. `triage.md` is a placeholder with the rules and one write (`question ask`), and keeps the debrief. The instructions version is 4.5.0 with its changelog entry. The factory agent of `minifactory agents` is `triage`, with the trigger "a ticket in triage, or the human" and the description "treats the tickets that wait in triage".

No stored row is migrated (DEC-0109): the serialized names `steward` of a role, an origin and an agent role are now `triage`.

## Checklist

- `git grep -i steward -- crates instructions .claude .minifactory` prints only `instructions/CHANGELOG.md` lines (the new 4.5.0 entry and the history of 3.1.1 and the entry that added the role), and one line of a test comment is reworded to avoid it.
- Triage session rules: the tests that guarded the steward moved with the rename and pass: `session::tests::a_triage_session_has_no_mission_and_is_valid`, `question::tests::a_triage_asks_at_the_project_scope_not_blocking`, `a_triage_cannot_block_at_the_project_scope`, `a_triage_is_refused_at_a_mission_and_at_an_delivery_naming_the_project_scope`, `progress` snapshot tests, and the refusal of a role with no mission. `cargo test -p minifactory-model`: 872 passed.
- Server refuses an initiative by `triage`, `delivery new` takes `origin = triage`: `stored` tests `a_triage_writes_no_initiative_and_proposes_no_plan` and `an_agent_writes_a_draft_delivery_and_the_triage_no_initiative`, CLI test `a_triage_writes_a_draft_delivery_marked_as_its_own`, server `deliveries` tests.
- `minifactory agents` lists `triage` and no `steward`: `tests/cli/agents.rs`, `an_agent_with_no_run_says_what_starts_it_in_its_status` now covers `triage` too.
- Gates: `cargo fmt` clean. Tests of the three touched crates: model 872 passed. CLI: 681 + 559 integration passed. Server: 168 passed.

## Failures that are not this mission's

These fail on `origin/main` too, so I left them:
- 19 tests of the warehouse, the server `warehouse`, `checks`, `http` query and the CLI `events` tests: the `duckdb` binary is not on this machine's PATH (CI installs it).
- `debrief::each_ends_with_the_debrief_in_its_five_fields`: `.claude/skills/run-bench/SKILL.md` has no Debrief section, untouched by this mission.

## Tests removed

Each is about behaviour that goes with the steward, none is about anything else.

- `rule::tests`: `a_steward_table_is_read_beside_the_rules_in_any_position`, `a_file_with_only_a_steward_table_has_no_rules_and_a_steward`, `a_file_without_a_steward_table_has_no_steward`, `a_steward_that_is_not_a_table_is_refused`, `a_steward_table_without_every_is_refused`, `an_every_that_is_not_an_integer_from_one_is_refused`, `another_key_of_the_steward_table_is_an_unknown_key`: the `[steward]` table no longer exists. Replaced in the CLI tests by `a_table_other_than_the_rules_is_refused_naming_the_file_and_the_key` (new test, same file as the removed rules check tests).
- `rule::tests`: `without_a_steward_session_every_done_mission_counts`, `a_mission_done_in_the_second_of_the_end_is_not_counted_and_the_next_second_is`, `a_lost_session_is_a_base_at_its_lost_time`, `the_base_is_the_latest_end_among_steward_sessions`, `a_coder_session_that_ends_later_does_not_move_the_base`, `a_running_steward_blocks_the_launch_whatever_the_count`, `a_stale_steward_neither_blocks_nor_is_a_base`, `the_launch_is_false_one_below_every_and_true_at_every`: they tested `steward_due`, the every-N-missions rule, which DEC-0114 removes.
- CLI `rules`: `rules_check_says_how_many_missions_are_done_and_whether_a_steward_is_due`, `the_steward_line_follows_the_rule_lines`, `a_refused_steward_table_exits_1_naming_the_file_and_the_key_and_writes_nothing`, `without_a_steward_table_the_text_and_the_json_have_no_steward`: the line and the table are gone (the last asserted an absence that is now the only case).
- CLI `init`: `the_written_file_shows_the_steward_table_commented_out_after_the_header`: the example no longer holds the table.
- CLI `agents`: `steward_status_says_in_how_many_missions_it_starts_from_the_settings_interval`: the interval is gone.
- CLI `view::project_tests`: `the_steward_schedule_says_how_many_missions_are_still_due`, `a_steward_that_is_due_says_due_now`, `a_running_steward_session_is_named`, `rules_without_a_steward_table_say_no_schedule`: the schedule line is gone.


Renamed, same assertions, because the role is `triage` (listed because `check mission` reads a changed name as a removal):
- `a_running_steward_shows_one_running_on_the_sidebar_and_on_home_and_one_row_of_running_now` is `a_running_triage_shows_one_running_on_the_sidebar_and_on_home_and_one_row_of_running_now`.
- `a_running_steward_with_no_running_mission_counts_one_and_status_still_counts_none` is `a_running_triage_with_no_running_mission_counts_one_and_status_still_counts_none`.
- `a_snapshot_written_before_the_steward_reads_back_equal_and_writes_the_same_bytes` is `a_snapshot_written_before_the_triage_reads_back_equal_and_writes_the_same_bytes`.
- `a_steward_asks_at_the_project_scope_not_blocking` is `a_triage_asks_at_the_project_scope_not_blocking`.
- `a_steward_cannot_block_at_the_project_scope` is `a_triage_cannot_block_at_the_project_scope`.
- `a_steward_entry_that_is_a_table_refuses_every_role_as_run_does` is `a_triage_entry_that_is_a_table_refuses_every_role_as_run_does`.
- `a_steward_is_refused_at_a_mission_and_at_an_delivery_naming_the_project_scope` is `a_triage_is_refused_at_a_mission_and_at_an_delivery_naming_the_project_scope`.
- `a_steward_session_does_not_write_a_mission_and_reads_back_equal` is `a_triage_session_does_not_write_a_mission_and_reads_back_equal`.
- `a_steward_session_has_no_mission_and_is_valid` is `a_triage_session_has_no_mission_and_is_valid`.
- `a_steward_writes_a_draft_delivery_marked_as_its_own` is `a_triage_writes_a_draft_delivery_marked_as_its_own`.
- `a_steward_writes_no_base_at_any_scope_whatever_place_it_is_given` is `a_triage_writes_no_base_at_any_scope_whatever_place_it_is_given`.
- `a_steward_writes_no_initiative_and_proposes_no_plan` is `a_triage_writes_no_initiative_and_proposes_no_plan`.
- `a_steward_writes_no_plain_note_at_the_project_a_mission_or_an_delivery` is `a_triage_writes_no_plain_note_at_the_project_a_mission_or_an_delivery`.
- `a_steward_writes_no_trap_at_the_project_a_mission_or_an_delivery` is `a_triage_writes_no_trap_at_the_project_a_mission_or_an_delivery`.
- `a_stored_steward_session_with_a_mission_is_refused` is `a_stored_triage_session_with_a_mission_is_refused`.
- `an_agent_writes_a_draft_delivery_and_the_steward_no_initiative` is `an_agent_writes_a_draft_delivery_and_the_triage_no_initiative`.
- `enter_on_a_running_now_row_opens_the_ticket_of_its_session_the_steward_s_included` is `enter_on_a_running_now_row_opens_the_ticket_of_its_session_the_triage_s_included`.
- `for_steward_refuses_a_zero_interval_and_a_control_in_the_host` is `for_triage_refuses_a_zero_interval_and_a_control_in_the_host`.
- `run_of_the_steward_is_a_request_the_server_cannot_queue_yet` is `run_of_the_triage_is_a_request_the_server_cannot_queue_yet`.
- `start_refuses_the_steward` is `start_refuses_the_triage`.
- `steward_history_lists_its_sessions_newest_first_with_the_records_each_wrote` is `triage_history_lists_its_sessions_newest_first_with_the_records_each_wrote`.
- `steward_status_names_a_running_session_and_the_last_run` is `triage_status_names_a_running_session_and_the_last_run`.
- `the_steward_asks_a_non_blocking_project_question_only` is `the_triage_asks_a_non_blocking_project_question_only`.
- `the_steward_parses_prints_follows_the_fixer_and_is_no_human` is `the_triage_parses_prints_follows_the_fixer_and_is_no_human`.
- `the_steward_run_waits_for_the_queue` is `the_triage_run_waits_for_the_queue`.
- `the_steward_session_is_bound_to_the_project` is `the_triage_session_is_bound_to_the_project`.
- `the_version_is_4_1_0_and_its_changelog_entry_stands_above_4_0_0` is `the_version_is_4_5_0_and_its_changelog_entry_stands_above_4_4_0`.
- `the_steward_accepts_only_under_a_policy_that_lets_it` is `the_triage_accepts_only_under_a_policy_that_lets_it`.
- `the_steward_and_the_policy_may_pass_the_gate_the_human_passes` is `the_triage_and_the_policy_may_pass_the_gate_the_human_passes`.
- `the_steward_waits_for_a_veto_delay_and_a_coder_is_refused_under_auto` is `the_triage_waits_for_a_veto_delay_and_a_coder_is_refused_under_auto`.
- `a_stored_ticket_dismissed_by_the_steward_or_the_policy_reads_back` is `a_stored_ticket_dismissed_by_the_triage_or_the_policy_reads_back`.
- `only_the_human_the_steward_and_the_policy_are_asked_to_pass_the_gate` is `only_the_human_the_triage_and_the_policy_are_asked_to_pass_the_gate`.
- `the_steward_accepts_a_ticket_under_auto_and_is_refused_under_human` is `the_triage_accepts_a_ticket_under_auto_and_is_refused_under_human`.
- `the_version_is_4_2_0_and_its_changelog_entry_stands_above_4_1_0` is `the_version_is_4_5_0_and_its_changelog_entry_stands_above_4_4_0`, since main took 4.2.0 meanwhile.
- `the_version_is_4_4_0_and_its_changelog_entry_stands_above_4_3_0` is `the_version_is_4_5_0_and_its_changelog_entry_stands_above_4_4_0`, since main took 4.3.0 and 4.4.0 meanwhile.

Changed, not removed: `instructions::tests::the_triage_asks_a_non_blocking_project_question_only` and the required-commands list of the triage text now fit the placeholder (the delivery and decision commands left the list, since MIS-0265 writes the procedure); the Settings `show` test no longer expects `steward-every`.

## Decisions taken

- Touches: the diff stays inside the listed touches, plus `work/missions/MIS-0264-*/` for `mission.md` (`ready`) and this report, as every mission does. Ely authorised widening the touches if needed, and it was not needed.
- The `rules.toml` example in `init` no longer mentions an interval table.
- Ely's last message in the project chat can be read as keeping the steward. I followed DEC-0114, which records that he dropped it, and the coordinator's brief. If he wants it back, this PR is the one to revert.
