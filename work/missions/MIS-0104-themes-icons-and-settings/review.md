# MIS-0104 review

Reviewed head: `e71f66f` (base `8e16688`), lane `light`.

**Verdict: valid.** No blocking finding. No chores.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast` (once, with `CARGO_TARGET_DIR` set to the review target): binary unit 659 passed; cli integration 985 passed, 1 ignored; model 702; store 419; others 1 and 2. No failure, no flaky rerun needed.
- `~/.config/minifactory/` does not exist after the suite. No `minifactory view` process left (`pkill -9` run).

## Checklist

| Line | Covering test (read) |
| --- | --- |
| Accents 208, 141, 44, 79, 209, 247 | `theme_tests::the_accent_of_each_theme_at_256_colours_is_the_step_at_index_6_of_dec_0062` |
| 16 colours: Ember accent 3, shell in 0..15 | `at_16_colours_the_ember_accent_is_basic_colour_3`, `at_16_colours_the_shell_uses_only_colours_0_to_15` |
| Colour off, no cell coloured | `with_colour_off_no_cell_has_a_colour_on_any_page_or_ticket` |
| Quench + Enter gives 44 and `theme = "Quench"` | `settings_tests::choosing_quench_and_pressing_enter_recolours_the_inbox_count_at_once_and_keeps_the_theme` |
| Every glyph width 1 | `icons_tests::every_glyph_of_every_set_is_one_cell_wide_with_the_width_ratatui_uses` |
| ASCII frames and no non-ASCII cell | `icons_tests::in_ascii_the_frames_are_plus_minus_and_bar_and_no_cell_holds_a_character_outside_ascii` |
| Powerline caps only in Nerd Font | `icons_tests::the_powerline_caps_surround_pills_with_nerd_font_and_in_no_other_set` |
| `t` kept across restart | `settings_tests::t_on_missions_is_kept_and_a_restart_on_the_same_directory_shows_a_list` |
| `--read-only` refuses, file unchanged | `settings_tests::with_read_only_enter_says_so_and_the_file_is_unchanged_and_t_switches_for_the_session` |
| `theme = "Rust"` | `settings_tests::a_theme_that_is_not_one_of_the_six_starts_ember_names_the_file_and_theme_and_refuses_the_change`, plus eleven faulty files |
| Other commands unchanged | full suite passes; `ui.rs` and `form.rs` untouched |
| fmt, clippy, test | above |
| Report maps lines to tests | yes |

## Judgement of the coder's reports

- ASCII marks of one cell (`o`, `x`, `<`): DEC-0062 says "one ASCII character or two", so one is allowed, and the mission's width-1 checklist line requires it. No conflict. Note only.
- 16-colour choices (held red, faint 8, selection 15 on 4, no grey pill cell): the mission fixes only Ember's accent (3) and "colours 0 to 15", both tested. A design choice, not a defect.
- Colour depth from `COLORTERM` and `TERM`: matches the author's choice (read at start). An unusual `TERM` with 256 colours gets 16: note.
- Milestones 2 and 3 in one commit with their tests: tests not strictly before code for those milestones. The coder explains why (they do not compile without the code). Process note, not blocking in the light lane.
- Existing tests changed: read the diff. Removed assertions are setup (`Look::still()`), glyph type changes compared through the Unicode set (same strings), and `0` now Settings, which the mission requires. No assertion weakened.
- Test-only edits after the last full run: I ran the whole suite at the head, so it is covered.

## Rules and scope

All changed files are inside `touches` (plus the mission folder). No new dependency. No unwrap, panic, `let _ =` or `#[allow]` outside tests. Two `_ =>` arms exist, on `char` (`ascii_of`, an open set, the fallback `?` is the safe answer) and on `toml::Value` (an external enum): both outside the project-enum rule.

## What I tried to break

Read the writer and reader paths: unknown theme, unknown key, wrong type, bad layout, failed write, path inside the working tree, read-only: all have tests that compare bytes. Config dir was untouched by the suite. No failing input found.

## Notebook candidates

- kind `question`: `Icon::glyphs` ASCII marks use `o`/`x`/`<` where the prototype uses `[ ]`, `[x]`, `<>`. DEC-0062 allows both; the human may prefer the prototype's. Cheap to change (one table), but the width-1 line would need to be relaxed.
- kind `risk`: `World::saved_views` and `World::settings` default to the real configuration directory, so a test world that presses `t`, `n`, `e`, `d` or Enter on Settings without overriding them writes to `~/.config/minifactory/` (confirms NB-0319).
- kind `risk`: terminals with 256 colours and an unusual `TERM` and no `COLORTERM` get the 16-colour steps.
- kind `note`: the spinner turns only when the screen is drawn until MIS-0105 sets the frame rate.

## Notebook upkeep

No open note on a file this mission touched is fixed or obsolete by it; NB-0319 is confirmed for `World::settings`.
