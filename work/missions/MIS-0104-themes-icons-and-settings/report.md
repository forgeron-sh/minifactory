# MIS-0104 report

Complete: 13 of 13 checklist lines covered, with the decision to confirm in the first ruling below. On the final commit `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass and the binary's 659 unit tests pass; the rest of `cargo test --workspace` (985 cli integration with 1 ignored, 702 model, 419 store, 1 and 2 others) passed on the commit before the last test-only edits, which touch no code of those crates. The flaky `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` (NB-0304) did not fail. Files outside the touches: none (`view.rs`, `view/**`, `docs/getting-started.md` and this folder). No stop condition: ratatui's width (`Span::width`) is 1 for every glyph of the three sets.

## What was built

- `view/theme.rs`: `Depth` (256, 16 or none, from `COLORTERM` and `TERM` at the start, `form::reader().colour` for none), the six themes with their ten steps at both depths, and the meaning colours of DEC-0062. `Pal` in `draw.rs` takes its colours from them; `ui.rs` is untouched.
- `view/icons.rs`: `IconSet` (nerd, unicode, ascii), `Icon` (every mark the view draws), the spinner, the Powerline caps and `ascii_of`. Every mark is looked up in the set: pages, states, record kinds, pills, properties, frames (`boxed` now takes the `Pal` and the frame's `Set`), rules, checkboxes, the file tree, bars (`Mark::Bars`).
- `view/look.rs`, `view/settings.rs`: `Look` (theme, icons, motion, backdrop) and `Settings`, the reader and writer of `view.toml`, with `views.toml`'s whole-file write (`saved::write_whole`, now `pub(super)`) and the working-tree check (`run::refuse_inside_tree`).
- `view/settings_draw.rs`: the Settings page; `app.rs`: key `0`, Enter on a row, `t` kept in the file; `view.rs`: `World::settings` and `World::depth`, the clock the spinner turns with.
- `docs/getting-started.md`: Settings and `view.toml` in the `view` row.

## Checklist

| Line | Proof |
| --- | --- |
| Accent at 256 colours is step 6: 208, 141, 44, 79, 209, 247 | `theme_tests::the_accent_of_each_theme_at_256_colours_is_the_step_at_index_6_of_dec_0062`; the ten steps of every theme at both depths: `the_names_..`, `every_theme_has_the_ten_steps_of_the_decision_at_both_depths` |
| Ember's accent at 16 colours is basic colour 3, and the shell uses only colours 0 to 15 | `theme_tests::at_16_colours_the_ember_accent_is_basic_colour_3`, `at_16_colours_the_shell_uses_only_colours_0_to_15` (Home, Inbox, Missions board and list, Sessions, Settings), `the_accent_of_each_theme_at_16_colours_is_the_basic_colour_of_step_6` |
| With colour off no cell has a colour | `theme_tests::with_colour_off_no_cell_has_a_colour_on_any_page_or_ticket` (every page, both layouts, a ticket over a board, Settings; every cell's fg and bg are `Reset`) |
| Quench then Enter: Inbox count 44 in the next frame, `theme = "Quench"` in `view.toml` | `settings_tests::choosing_quench_and_pressing_enter_recolours_the_inbox_count_at_once_and_keeps_the_theme` (208 before, 44 after, file text, and again after a restart) |
| Every glyph of the three sets has width 1 | `icons_tests::every_glyph_of_every_set_is_one_cell_wide_with_the_width_ratatui_uses` (all icons in all sets, the caps and the ten spinner frames, with `Span::width`) |
| ASCII: frame is `+`, `-`, `|`; no cell outside ASCII | `icons_tests::in_ascii_the_frames_are_plus_minus_and_bar_and_no_cell_holds_a_character_outside_ascii` (twelve pages and layouts), `in_ascii_a_ticket_and_the_help_are_ascii_too` |
| Powerline caps around pills with Nerd Font only | `icons_tests::the_powerline_caps_surround_pills_with_nerd_font_and_in_no_other_set` (a cap on each side of every pill; none in Unicode and ASCII) |
| `t` on Missions, restart: a list | `settings_tests::t_on_missions_is_kept_and_a_restart_on_the_same_directory_shows_a_list` |
| `--read-only`: Enter says read-only, file unchanged | `settings_tests::with_read_only_enter_says_so_and_the_file_is_unchanged_and_t_switches_for_the_session` (a planted file, every row, bytes equal; `t` switches for the session); also `a_project_of_the_selector_or_of_view_all_is_only_read_and_nothing_is_written` |
| `theme = "Rust"`: Ember, file and `theme` on the status line, file unchanged, change refused | `settings_tests::a_theme_that_is_not_one_of_the_six_starts_ember_names_the_file_and_theme_and_refuses_the_change`; eleven faulty files (TOML, unknown key, wrong type, unknown value, layout) in `a_file_that_does_not_parse_or_names_something_unknown_is_refused_whole_naming_the_key`, each byte for byte unchanged after a theme change and after `t` |
| Other commands print as before | no test of another command was edited; the whole suite passes (985 cli integration tests) |
| fmt, clippy, test, code rules | see the top; no unwrap, panic or `let _ =` outside tests, no `#[allow]`, no new dependency |
| This report | this table |

Also covered: the path inside the working tree (`with_the_configuration_inside_the_working_tree_nothing_is_read_or_written`), a failed write (`a_write_that_fails_changes_nothing_says_why_and_leaves_no_temporary_file`), the file's exact text (`the_file_is_written_in_the_format_of_dec_0062`), Motion, Forge background and Icons (`enter_toggles_the_switches_...`), a missing file or key (`a_missing_file_and_a_missing_key_...`), the page's rows and swatches in their own colours at three terminal sizes, `0` and "Settings" in the sidebar and key line, the loop reading `view.toml` once (`the_loop_reads_the_file_once_and_draws_with_it`, ASCII from the file), and the spinner (`icons_tests::a_live_session_spins_with_the_clock_and_only_with_motion_outside_ascii`: ten frames a second, the same frame within a tenth, still in ASCII and without Motion).

## Rulings

1. **ASCII marks of more than one cell (to confirm).** DEC-0062 says "one ASCII character or two per mark" and the prototype's ASCII map has `[ ]`, `[x]` and `<>`; the checklist wants every glyph one cell wide. I kept width 1: unchecked box `o`, checked `x`, decision `<`. Cost if wrong: three characters of one table (`Icon::glyphs`). The DEC and the checklist disagree; the DEC is the authority.
2. **16 colours.** Meaning colours are the prototype's basic colours (running 3, review 5, done 2, problem 1, held 1 since there is no orange, secondary 7); faint is 8 (bright black), not the prototype's 0, which is invisible on a black terminal; the selection is 15 on 4; the pill has no grey cell. Cost if wrong: one table in `theme.rs`.
3. **Depth.** Read from `COLORTERM` (`truecolor`, `24bit`) and `TERM` (names with `256`, `direct`, `kitty`, `alacritty`, `wezterm`, `foot`); anything else has 16 colours. No terminfo is read. Cost if wrong: a terminal with 256 colours and an unusual `TERM` gets the 16-colour steps.
4. **ASCII fold.** After the last widget, in the ASCII set, `ascii_of` maps each cell outside ASCII to one ASCII character (`·` to `-`, `…` to `.`, arrows, and `?` for the words of a record that are not ASCII). It covers the typographic characters of texts the view builds (`↑↓←→`, `⏎`, ` · `) and the records' own words, so the test "no cell outside ASCII" holds for real data.
5. **Spinner and pacing.** The spinner follows `App::clock`, set from the time since the start before each draw. The loop still draws on a key and every two seconds: the 12 and 30 frames a second belong to MIS-0105, so a live session turns when the screen is drawn. Cost if wrong: none for this mission.
6. **Where Settings sits.** After the last Ledger entry, a blank row before it when there is room (at 20 rows there is none, and the two counts stay). `Page::ALL` ends with it, so Down from Questions reaches it.
7. **Refusals.** Enter on a row is refused in every refusal (read-only, selector, `view --all`, working tree, unplaceable path, refused file). `t` is refused only for a refused file; otherwise it switches the page for the session. A failed write undoes the change.
8. **Unicode set equals what was drawn before** except: the `head` property of a drive is `·` (it was `✓`; the `Commit` icon of DEC-0062), the Settings entry is `◈`, and the project row's `▣` is the Drive icon.
9. **`Live` places `view.toml` beside `projects.toml`** (the same folder as `agent.toml`), so the selector tests are hermetic. The default `World::settings` reads the environment, as `saved_views` does.

## Existing tests changed

- Setup only: `Look::still()` (Unicode, no motion) after each `App::new` in `act_tests`, `place_tests`, `saved_tests`, `screen_tests`, `selector_tests`, `shell_tests`, `tabs_tests` and `tests`, because the default look is now Nerd Font; `selector_tests::play_live` writes a `view.toml` beside `projects.toml` with `icons = "unicode"`; `Seen` and `Viewing` return in-memory settings (see the first notebook candidate).
- Types: `ledger_draw_tests`, `ledger_tests`, `pages_tests` and `shell_tests` compare `mission_glyph(..)` and `row.glyph` through `.glyph(IconSet::Unicode)`: the same strings, one assertion for each.
- Assertions that changed because `0` is Settings now: `ledger_tests::the_pages_have_the_digits_of_dec_0060` (adds `(Settings, '0')`, and `from_digit('x')` is none), `shell_tests::digits_show_the_pages_and_zero_shows_settings` (was "zero does nothing until settings exists"), `shell_tests::the_sidebar_lists_only_the_pages_that_exist_with_their_counts` and `ledger_draw_tests::the_sidebar_has_initiatives_under_workshop_...` (Settings is in the sidebar, last, with no count), `shell_tests::the_key_line_has_the_prototypes_order_...` (the key line says `0 settings`, as DEC-0062 asks).

## Commits

Milestone 1 has its tests commit first (`fa717ab`, two of its tests fail on the fixed palette) and its code commit. Milestones 2 and 3 are one commit with their tests: the palette, the marks and the settings all go through `Pal` and `App`, so their tests do not compile without the code. Tests of the tables (themes, glyph widths) pass at once: they pin data, not behaviour.

## Notebook candidates

- The default `World::saved_views` and `World::settings` read the real configuration directory. While writing this mission a loop test pressed `t` through `Seen` and wrote `~/.config/minifactory/view.toml` on the machine, which then changed later tests; `Seen` now returns in-memory settings. A test world that does not override `saved_views` and presses `n`, `e` or `d` would do the same to `views.toml`.
- Until MIS-0105 sets the frame rate, a view with a live session shows its spinner on one frame between keys and readings.
