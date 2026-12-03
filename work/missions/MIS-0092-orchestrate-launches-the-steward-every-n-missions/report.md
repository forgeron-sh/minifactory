# Report, MIS-0092

Final code commit 726c6b4; the full run is recorded for it in `notes/checks.md`. All checklist lines are met. No stop condition was met.

MIS-0094 had made `Rule` and `RuleSet` fields private: `RuleSet` has a private `steward` field with a `steward()` accessor, and `RuleError::Steward { key, cause }` sits beside `NotAList`.

## Changes

- Model: `Steward { every: NonZeroU32 }`, `RuleSet.steward`, `RuleError::Steward`, parse of the `steward` key (read after the rules, `steward.<key>` unknown keys refused), and `rule/steward.rs` with `steward_due` and `StewardDue`.
- `rules check`: the `steward` line and JSON key; `read_set` and `steward_due_now` are `pub(crate)` for `orchestrate`.
- `orchestrate`: `orchestrate/steward.rs` holds the pure `decide`, the `Entry` line and JSON, and the launch of `minifactory run --steward` (same binary, `--timeout`, signals relayed). `run_queue` calls it after each carried mission not interrupted, and while no signal was seen.
- `init`: the commented `[steward]` table; `docs/getting-started.md`: a paragraph and the output row.

## Checklist, by proof

- Parse (accept, refuse, causes): `rule::tests::a_steward_table_is_read_beside_the_rules_in_any_position`, `a_file_with_only_a_steward_table...`, `a_file_without_a_steward_table_has_no_steward`, `a_steward_that_is_not_a_table_is_refused`, `a_steward_table_without_every_is_refused`, `an_every_that_is_not_an_integer_from_one_is_refused`, `another_key_of_the_steward_table_is_an_unknown_key`. The old tests keep their assertions; only the `refusal` arm and two `steward: None` were added.
- `steward_due` count, boundary, lost base, latest of two ends, coder end, running, stale: `rule::tests::without_a_steward_session...`, `a_mission_done_in_the_second_of_the_end...`, `a_lost_session_is_a_base...`, `the_base_is_the_latest_end...`, `a_coder_session_that_ends_later...`, `a_running_steward_blocks...`, `a_stale_steward...`, `the_launch_is_false_one_below_every...`.
- `rules check` values and `state_of` unchanged: `rules::rules_check_says_how_many_missions_are_done...`, `a_steward_session_that_ended_after_the_missions_resets_the_count`, `a_running_steward_session_blocks_the_launch_and_is_named`, `the_steward_line_follows_the_rule_lines`.
- `every = 0` refused, no table gives no key: `rules::a_refused_steward_table_exits_1...`, `without_a_steward_table_the_text_and_the_json_have_no_steward`.
- One steward after the second of three missions, before the third coder: `orchestrate_steward::one_steward_follows_the_second_mission_and_precedes_the_third_coder` (log order, line placement, one session, none after MIS-0003).
- Never twice for the same count, exit 7: `with_every_1_one_steward_follows_each_mission_and_the_json_lists_them`, `a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code`, `a_launch_that_recorded_no_session_is_not_tried_again_in_the_same_run`, unit `orchestrate::steward::tests`.
- Running steward blocks: `a_running_steward_session_blocks_the_launch_and_the_run_still_merges`.
- Interrupt during the steward: `an_interrupt_during_the_steward_session_ends_the_run_between_missions` (20 s deadline, steward session `interrupted`, MIS-0002 `not-reached`, exit 1).
- No table, refused file, queue empty: `without_a_steward_table_nothing_is_launched_and_nothing_is_said`, `a_refused_rules_file_launches_none_says_so_and_the_queue_merges`, `an_empty_queue_with_the_table_says_queue_empty_and_nothing_else`; every existing orchestrate test passes unchanged.
- `init`: `init::the_written_file_shows_the_steward_table_commented_out_after_the_header`, and the one changed assertion of `the_written_file_without_its_prefixes_passes_rules_check...` (`steward every 20 done 0 launch no`).
- Docs: `git diff docs/getting-started.md`.
- Preserved behaviour, fmt, clippy, tests: `notes/checks.md`.

## Rulings and doubts

- A launch suppressed because an earlier attempt of the run recorded no session still prints a `steward not launched after <id>` line, cause "an earlier launch of this run recorded no steward session"; the mission leaves that to the author.
- `stewards` JSON entries always hold `after`, `session` and `cause`, with null for the one that does not apply.
- The first commit of m1 tests, a commit titled `wip`, holds the m3 unit tests and the empty `orchestrate/steward.rs`; it compiles and its tests fail as intended, but its title is wrong.
- The no-table end-to-end test and the refusal tests of m2 passed when written (preserved behaviour, and the model refusal of m1).
- In the end-to-end tests the done time is the store's real clock, so steward ends in `rules.rs` tests are set an hour ahead to be "after" the missions.

## Notebook candidates

None.
