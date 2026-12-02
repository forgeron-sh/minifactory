# Contract of MIS-0088

All tests are end-to-end, in `crates/minifactory-cli/tests/cli/` (R = `rules.rs`, I = `init.rs`, H = `help.rs`).

| Line | Variants | Tests |
| --- | --- | --- |
| check without file, refused file, bare | missing; unknown key; duplicate name; bare | R `without_the_file_rules_check_says_none_and_exits_0`, `a_file_the_model_refuses_...`, `in_a_bare_repository_...` |
| check lists | mission with five IDs and file; alert; inbox; none (one done and one running); `--json`; refs unchanged | R `a_rule_over_five_small_debts_...`, `a_critical_defect_lists_...`, `a_question_that_two_missions_outlived_...`, `every_rule_is_listed_in_file_order` |
| a read | malformed marker; help lists it among reads only | R `rules_check_is_a_read_...`, `rules_check_is_listed_...`, H `the_help_lists_work_then_read_in_their_order`, unit test `every_command_is_in_one_circle...` |
| no file, same output | note write, question ask, review valid, review not-valid, text and JSON | R `without_the_file_the_four_commands_...`, `a_file_with_no_rule_...`; existing tests unchanged |
| alert rule | human, coder; second note adds nothing | R `a_critical_defect_by_the_human_...`, `..._by_a_coder_...`, `a_second_note_...` |
| inbox and mission rules | question after threshold; agent question; fifth debt; sixth debt; `status`; `show` | R `a_question_after_the_threshold_...`, `an_agent_question_...`, `the_fifth_small_debt_...`, `show_of_a_rules_mission_...` |
| no rule decides | alert, mission, question: refs compared one by one | R `assert_only` in each of the three above, `no_rule_decides_...` |
| refused file | note kept, note line, exit 0, nothing else; failed proposal | R `a_refused_file_after_note_write_...`, `a_proposal_that_cannot_be_written_...` |
| after a verdict | not-valid; valid; reviewer without a session | R `review_not_valid_runs_...`, `review_valid_runs_...`, `a_reviewer_without_a_session_...` |
| valid rule mission fixes | open debts and defect fixed by reviewer; fixed and obsolete left; unlinked left; no links; failed move | R `a_valid_rules_mission_sets_...`, `review_valid_of_a_rules_mission_prints_...`, `review_valid_of_a_mission_with_no_links_...`, `a_note_that_cannot_be_set_fixed_...` |
| plan file | `rule`, `links` refused | R `a_plan_file_cannot_set_...` |
| init | written, kept (twice, file with any content), bare, JSON, stripped file passes `rules check` | I `init_writes_the_example_rules_...`, `a_rules_file_already_there_...`, `init_run_again_...`, `a_bare_repository_...`, `the_written_file_without_its_prefixes_...`, `an_untracked_rules_file_...` |

Rulings where the mission leaves room:
- The JSON `notes` of a written entity is the list of IDs (the text line says the count), as in `rules check`. Cost if wrong: one key's type.
- `rules` and `rules_error` are added to the JSON only when a rule wrote something or stopped; a file with no proposal prints what it printed. Cost: none seen.
- An agent's session for a verdict is read from the environment only when a proposal needs an author; without it the run says `note rules not run`.
- The run stops at the first proposal that fails. Cost: later proposals wait for the next run.
- A failed `fixed` move adds `not_fixed` to the JSON.
- `init` adds a `note` for `rules.toml` when git does not track it, like the one of `checks.toml`.
- The first comment lines of the example file start with `## `, so that stripping `# ` leaves them comments.
