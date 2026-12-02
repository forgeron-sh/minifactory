# MIS-0103 report

Complete: 15 of 15 checklist lines covered. Format, lint (`cargo clippy --workspace --all-targets -- -D warnings`) and `cargo test --workspace` pass on the final code commit (623 binary unit, 973 cli integration with 1 ignored, 702 model, 412 store, 1 and 2 others). The flaky `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` (NB-0304) did not fail. Files outside the touches: none (all under `view/**`, `view.rs`, `run.rs`, `overview/projects.rs`, `docs/getting-started.md`, and this folder). No stop condition: no key of DEC-0061 collides with one bound since MIS-0102.

## What was built

- `view/views.rs`: pages, fields and values (DEC-0061's first table), the default views (second table), `Filter`, `View`, and one pure `filter_*` per page. "Needs you" is a rule: the missions `Snapshot.places` puts under NEEDS YOU, the one answer `status` uses.
- `view/saved.rs`: `SavedViews`, `views.toml` read at the start, rendered in DEC-0061's format and written whole through `views.toml.tmp` renamed over it; refusal of the whole file with the first entry at fault.
- `view/editor.rs`, `view/views_draw.rs`: the editor card and the tabs row (the strip scrolls to keep the current tab in sight). Pages with tabs start their rows two lines lower.
- `view/app.rs`: `]`, `f`, `[`, `n`, `e`, `d`; the `d` act of a mission in `Problem` is tried first; `World::saved_views` (default reads the environment) is asked once by `event_loop`.
- `overview/projects.rs`: `location_of` and `path_of` place any file beside `agent.toml`; `projects.toml` uses them. `run::refuse_inside_tree` is now `pub(crate)` and reused for the working-tree rule.

## Checklist

| Line | Proof |
| --- | --- |
| Decisions tabs and counts, Pending only proposed | `tabs_tests::the_decisions_page_has_its_five_tabs_with_their_counts_and_pending_keeps_proposed_ones` (ledger fixture: 5 decisions, accepted twice) |
| Backlog on the board | `tabs_tests::on_the_missions_board_backlog_leaves_only_draft_and_ready_cards_in_their_columns`; pure: `views_tests::a_board_keeps_a_view_in_its_columns_not_only_in_the_list` |
| `]` then `[`, selection on the first row | `tabs_tests::a_view_moves_the_selection_to_the_first_row_and_the_keys_wrap_around` |
| `n` adds an accent tab, file in DEC-0061's format | `tabs_tests::n_a_name_one_value_checked_and_enter_adds_a_tab_in_the_accent_colour` (cell colour 208), `saved_tests::n_a_name_and_a_checked_value_write_the_view_in_the_format_of_dec_0061` (exact file text) |
| Restart shows the tab | `saved_tests::restarting_on_the_same_configuration_directory_shows_the_tab_again` |
| `e` on a default | `tabs_tests::e_on_a_default_view_makes_a_copy_and_leaves_the_default_as_it_was`, `saved_tests::e_and_d_change_the_file_and_a_default_changes_nothing` |
| `d` on the human's view | `tabs_tests::d_removes_one_of_the_humans_views_from_the_tabs`, `saved_tests::e_and_d_change_the_file_...` |
| `d` on a default | `tabs_tests::d_on_a_default_view_writes_nothing_and_says_what_to_do`, `saved_tests::d_on_a_default_and_a_refused_name_write_nothing_and_create_no_file` |
| Empty and duplicate name | `tabs_tests::an_empty_name_and_the_name_of_another_view_are_refused_on_the_card_and_nothing_is_kept`, same saved_tests as above (no file) |
| Mission in `Problem`: `d` is the act | `tabs_tests::with_a_mission_in_problem_selected_d_is_the_act_and_the_hint_says_done` (confirmation `mission resolve MIS-0007 done`, tabs hint and key line say `d done`, no view deleted) |
| `--read-only`, selector, XDG inside the tree | `saved_tests::read_only_refuses_...`, `a_project_opened_from_the_selector_refuses_...`, `with_the_configuration_inside_the_working_tree_nothing_is_read_or_written` (planted file not shown, bytes unchanged, views still move) |
| Bad `views.toml` | `saved_tests::a_file_that_does_not_parse_or_names_something_unknown_is_refused_whole` (9 files: page, TOML, field, value, keys, name, set; bytes unchanged, status line, `n e d` refused with the same line) |
| No file, none created | `saved_tests::without_a_file_the_view_starts_with_the_defaults_and_creates_none_until_a_save` |
| `run` reads `agent.toml` unchanged | no `run` test was edited; the whole suite passes |
| fmt, clippy, test | see top |

Other: `views_toml_is_placed_beside_agent_toml_on_each_system` (Linux, macOS rules via Unix, Windows), `the_file_is_written_whole_with_names_quoted_and_read_back_as_it_was`, `a_save_that_cannot_be_written_...` (rename over a folder fails, no temporary file left), `the_loop_asks_its_world_for_the_views_once_...`.

## Rulings

- `d` key label: `Kind::Problem` keys now read `d done` and `x abandoned` (were `resolve done`, `resolve abandoned`) so the key line says `d done`; the tabs hint also swaps `d delete` for `d done`. Cost if wrong: two words.
- The view keys work only with the content focused and no ticket open.
- Refusal lines: `cannot change views: ...` for read-only and selector; for a refused file or one inside the tree, the file's own line. The refused file's line is also shown all along on the status line.
- A duplicate name is compared exactly, against defaults too. A file with an empty name is refused; duplicates inside a file are tolerated.
- The default `World::saved_views` reads the real environment (so `view --all` projects show the human's views); the existing loop tests therefore read the real configuration directory, which is empty in CI.

## Existing tests changed

Only `shell_tests`: the row offsets of two tests (tabs and a blank row now precede the heads), one assertion per state kept; see the milestone 2 commit message. `views_tests` expectations were made counts read from the snapshot after the first run assumed a smaller fixture (milestone 1 code commit).

## Notebook candidates

None.
