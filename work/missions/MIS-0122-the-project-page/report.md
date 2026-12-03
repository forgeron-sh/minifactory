# MIS-0122 report

The four milestones are done on branch `mis-0122`, each as a tests commit that failed for its own reasons and then a code commit: 76d5b87 and 13a6af9 (`Store::unsent`, `excludes_local_dir`, pushes record what they sent), cffc86e and 4226dbd (`run::agent_readiness`), 2c8cdca and 03b37d3 (the facts of the page, `rules::outcomes`), 63b7cca and d9bedb4 (the page on `0`, the warning line). The full workspace run, fmt and clippy are in `notes/checks.md`; nothing failed. Nothing is pushed.

## Checklist

1. `Store::unsent`: `tests/store/sync.rs`, `unsent_lists_every_ref_of_a_clone_that_never_fetched`, `unsent_is_empty_after_a_sync_and_names_only_a_write_after_it`, `unsent_leaves_out_what_push_one_sent`, `..._push_session_sent_the_log_included`, `..._push_drive_sent`, `unsent_is_empty_after_a_push_and_names_a_write_after_it` (`push`), `a_push_refused_by_the_authority_leaves_the_tracking_refs_as_they_were` and the stale variant, `the_content_of_a_cleaned_drive_is_never_unsent`. Failing at 76d5b87 against the empty `unsent`.
2. `excludes_local_dir`: `sync.rs`, `excludes_local_dir_is_false_in_a_new_repository_and_true_after_the_exclusion` (it also checks that nothing is written).
3. Launch judgement: `run/tests.rs`, `mod readiness`, ten tests: missing, unparsable, in-tree and unplaceable files refuse every role with the reason; no `[models]` leaves only the coder; every entry; each missing entry alone; a by-difficulty reviewer.
4. Unchanged outputs: `git diff 7150e63 --stat -- crates/minifactory-cli/tests` is empty and tests/cli passes (1050 passed, 1 ignored, `notes/checks.md`). `rules check` prints through `rules::outcomes`; its tests pass unmodified.
5. After `init` and a `sync` versus no `init`: `project_tests.rs` (`after_init_with_an_authority_and_no_write_since_sync_everything_is_set`, `a_repository_without_init_shows_each_missing_piece_with_its_command`, `a_bare_repository_...`) and, drawn, `project_draw_tests.rs` (`the_page_of_a_set_up_repository_shows_...`, `the_page_draws_the_four_sections_in_order_...`).
6. `checks.toml`: `project_tests.rs`, the five `checks_*` tests (missing, untracked with both names, tracked, refused with its reason).
7. Rules and steward: `project_tests.rs` (`a_rule_that_proposes_from_two_debts_names_the_rule_and_both_ids`, `the_steward_schedule_says_how_many_missions_are_still_due`, `a_steward_that_is_due_says_due_now`, `a_running_steward_session_is_named`, `rules_without_a_steward_table_say_no_schedule`, the no-rules tests).
8. Warning line: `project_draw_tests.rs`, `one_unsent_write_names_the_page_on_row_4_on_every_page_and_over_a_ticket` (`! 1 unsent · Project` on Home, Inbox, Missions, Settings and over a ticket at 200 columns, count `1` where the entry shows), `no_authority_and_a_missing_steward_entry_read_so_and_count_two`, `with_no_fault_row_4_is_blank_and_the_entry_has_no_count`, plus the order and the 22-column cut.
9. Keys: `zero_shows_the_page_from_home_missions_and_over_a_ticket_which_it_closes`, `the_act_keys_and_enter_change_nothing_on_the_page` (store refs compared), `down_scrolls_a_page_taller_than_the_window_and_up_brings_it_back` (80 by 20), `the_key_line_and_the_help_name_zero_for_the_project`.
10. Selector: `a_project_opened_from_the_selector_shows_its_own_project_page` (`Live`, `projects.toml` and `agent.toml` in a temporary configuration directory).
11. fmt, clippy and the full run: `notes/checks.md`.
12. This report.

## Existing tests that changed

From `git grep -n "from_key\|Page::ALL\|Questions\"" -- crates/minifactory-cli/src/view`: `ledger_tests.rs` (the ledger's page list gains `Project`, `(Page::Project, '0')` joins the key table, the `from_key('0') == None` line is gone), `ledger_draw_tests.rs` (`Project` in the sidebar order and in `SIDEBAR_WORDS`), `shell_tests.rs` (`Project` in the sidebar words, `0` shows Project from other pages, the page-key list gains `0`, `zero_over_a_ticket_does_nothing...` removed since `0` now closes the ticket, the two key lines gain `0 project`). Not from that grep but also changed for `0`: `icons_tests.rs`, `theme_tests.rs`, `pacing_tests.rs`, `pages_tests.rs`. The other hits (`app.rs`, `pages.rs`, `saved.rs`, `ticket.rs`, `views_tests.rs`, `settings_tests.rs`) are code or tests that did not change.

## What the reviewer should know

- `Check.name` is private to `checks.rs`, so the page re-reads the names from the file with a TOML table (notebook candidate: an accessor). `Failure` has no `why()` accessor, so the reason and fix are read from `json_value()`.
- A ticket's card covers the sidebar from its fourth column, so the warning line is drawn again after the card, over its blank row 4 and its left border. The entries and the Project count are hidden under a ticket, as before.
- At exactly 20 rows Project pushes Settings onto the row of the first count, so both counts move down one row there.
- `Snapshot.project` is filled by `Live` only. `status` and `view --all` (`overview/**`, outside touches) do not read it: a project opened from `view --all` shows an empty Project page and no warning.
- A corrupt project drive ref is a stray for the store, so the page reads the drive as missing, not as unreadable.
- Tests corrected alongside code: in the milestone 1 and 3 commits some tests were fixed once the code made them meaningful; in d9bedb4 the row-4 helpers of `project_draw_tests.rs` were fixed (left-trim, entries read from row 5, no count assertion under a ticket).
- Guards that passed before the code: `a_sync_after_a_write_leaves_nothing_unsent` and the unsent-after-sync cases of milestone 1.
- `docs/getting-started.md`: only the `minifactory view` row changed.
