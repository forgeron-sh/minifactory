# MIS-0264 report

Two milestone commits on `claude/mis-0264-remove-steward`. Nothing in `crates`, `instructions`, `.claude` or `.minifactory` names the steward any more, except the changelog's history and one new changelog entry that says it was retired.

## What changed

Milestone 1. `Role::Steward` is `Role::Triage` with the same project-bound handling (no mission, a drive bound to the project, non-blocking questions at the project scope only). `Origin::Steward` is `Origin::Triage`, and the server still refuses an initiative written by it. `AgentRole::Steward` is `AgentRole::Triage`. `run --steward` is `run --triage`, `delivery new` marks a triage proposal `origin = triage`. The `[steward]` table, `rule/steward.rs` (`steward_due`, `StewardDue`), `RuleError::Steward`, the `steward_due_now` and `steward_line` of the CLI, the `rules check` line, the Project page line, the init text and the Settings key `steward-every` (`Setting::StewardEvery`, `Flow::steward_every`) are removed. A `[triage]` or any table other than `[[rule]]` in `rules.toml` is now an unknown key. `agents <name> status` gives the trigger for every agent, with no mission counter. `steward.md` is deleted.

Milestone 2. `triage.md` is a placeholder with the rules and one write (`question ask`), and keeps the debrief. The instructions version is 4.2.0 with its changelog entry. The factory agent of `minifactory agents` is `triage`, with the trigger "a ticket in triage, or the human" and the description "treats the tickets that wait in triage".

No stored row is migrated (DEC-0109): the serialized names `steward` of a role, an origin and an agent role are now `triage`.

## Checklist

- `git grep -i steward -- crates instructions .claude .minifactory` prints only `instructions/CHANGELOG.md` lines (the new 4.2.0 entry and the history of 3.1.1 and the entry that added the role), and one line of a test comment is reworded to avoid it.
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

- `rule::tests`: `a_steward_table_is_read_beside_the_rules_in_any_position`, `a_file_with_only_a_steward_table_has_no_rules_and_a_steward`, `a_file_without_a_steward_table_has_no_steward`, `a_steward_that_is_not_a_table_is_refused`, `a_steward_table_without_every_is_refused`, `an_every_that_is_not_an_integer_from_one_is_refused`, `another_key_of_the_steward_table_is_an_unknown_key`: the `[steward]` table no longer exists. Replaced by `a_table_other_than_the_rules_is_refused_naming_the_file_and_the_key` in the CLI tests.
- `rule::tests`: `without_a_steward_session_every_done_mission_counts`, `a_mission_done_in_the_second_of_the_end_is_not_counted_and_the_next_second_is`, `a_lost_session_is_a_base_at_its_lost_time`, `the_base_is_the_latest_end_among_steward_sessions`, `a_coder_session_that_ends_later_does_not_move_the_base`, `a_running_steward_blocks_the_launch_whatever_the_count`, `a_stale_steward_neither_blocks_nor_is_a_base`, `the_launch_is_false_one_below_every_and_true_at_every`: they tested `steward_due`, the every-N-missions rule, which DEC-0114 removes.
- CLI `rules`: `rules_check_says_how_many_missions_are_done_and_whether_a_steward_is_due`, `the_steward_line_follows_the_rule_lines`, `a_refused_steward_table_exits_1_naming_the_file_and_the_key_and_writes_nothing`, `without_a_steward_table_the_text_and_the_json_have_no_steward`: the line and the table are gone (the last asserted an absence that is now the only case).
- CLI `init`: `the_written_file_shows_the_steward_table_commented_out_after_the_header`: the example no longer holds the table.
- CLI `agents`: `steward_status_says_in_how_many_missions_it_starts_from_the_settings_interval`: the interval is gone.
- CLI `view::project_tests`: `the_steward_schedule_says_how_many_missions_are_still_due`, `a_steward_that_is_due_says_due_now`, `a_running_steward_session_is_named`, `rules_without_a_steward_table_say_no_schedule`: the schedule line is gone.

Changed, not removed: `instructions::tests::the_triage_asks_a_non_blocking_project_question_only` and the required-commands list of the triage text now fit the placeholder (the delivery and decision commands left the list, since MIS-0265 writes the procedure); the Settings `show` test no longer expects `steward-every`.

## Decisions taken

- Touches: the diff stays inside the listed touches, plus `work/missions/MIS-0264-*/` for `mission.md` (`ready`) and this report, as every mission does. Ely authorised widening the touches if needed, and it was not needed.
- The `rules.toml` example in `init` no longer mentions an interval table.
- Ely's last message in the project chat can be read as keeping the steward. I followed DEC-0114, which records that he dropped it, and the coordinator's brief. If he wants it back, this PR is the one to revert.
