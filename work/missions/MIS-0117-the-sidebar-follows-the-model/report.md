# MIS-0117 report

The four milestones are done on branch `mis-0117`, each as a tests commit that failed for its own reasons and then a code commit: cea0820 and c3c38ab (Notes, grade pills, filters), de227f7 and adc60de (`,` and kind glyphs), 25cc084 and b6dd71f (live running count, done and abandoned apart), b7e7b0c and 43410fd (Running now selectable, page keys over a ticket, stale words). df60ae5 adds two tests-only assertions afterwards. The full workspace run, fmt and clippy are in `notes/checks.md`; nothing failed. Nothing is pushed.

## Checklist

1. No `Notebooks`; sidebar `Notes`; title `Notes · questions are on page 9`; breadcrumb `Notes ›`: `ledger_draw_tests.rs` (sidebar, title, breadcrumb, help and the `1`-`9` and `,` page loop, using the two-part `OLD_WORD`), failing at cea0820.
2. Grade pills between the type and status pills, none without a grade: `ledger_draw_tests.rs` (pills and tone) and `ledger_tests.rs` (`graded`, `unset_grade`, `graded_notes`, `NoteRow::grade`).
3. Six Notes fields in order, and the three filters: `views_tests.rs` (`each_page_has_the_fields_and_values_of_dec_0061`, the `filter_notes` tests on level, severity and priority).
4. `page = "notes"`, the `notebooks` alias read and written back as `notes`, `level = ["high"]` refused whole: `saved_tests.rs`.
5. `,` from Home, Inbox, Missions and Sessions, `0` inert, `Page::from_key('0')` none, the key line: `shell_tests.rs`, `ledger_tests.rs` (`the_pages_have_the_digits_of_dec_0060`), `settings_tests.rs`, `pacing_tests.rs`, `theme_tests.rs`.
6. Kind glyphs in Inbox and Home, pairwise distinct and one cell wide in all three sets: `ledger_draw_tests.rs` (`KIND_GLYPHS`, `kind_icon`) and `icons_tests.rs`.
7. Running counts live sessions in sidebar, Home and Running now, `status` unchanged: `place_tests.rs` (`a_running_steward_shows_one_running_...`, the two-sessions case) and `pages_tests.rs`.
8. Home done and abandoned apart, no `abandoned` at zero, no partial count at 80 by 24: `place_tests.rs` (`status_view_and_view_all_give_the_same_four_counts_...`, with an abandoned mission added to the fixture) and `home_tests.rs`.
9. Selection from Needs you into Running now, Enter on a coder's and a steward's session, the mutating keys inert, Enter with no Needs-you row, selection after a reread: `home_tests.rs` (`crowded()` fixture, selection tests).
10. Page keys over a mission ticket and a stacked session ticket, `0` leaves both, digits still type in the answer line: `shell_tests.rs` (`with_tickets`, page-key tests); the existing answer-line test passes unchanged.
11. and 12. The two `git grep` commands have no hit; see `notes/checks.md`. The `minifactory view` row of `docs/getting-started.md` names `,` for Settings.
13. `status`, `view --all` and their tests unmodified and passing: `tests/cli`, `src/overview` and `status.rs` have no diff; see `notes/checks.md`.
14. fmt, clippy for the workspace and the full test run pass: `notes/checks.md`.
15. This report.

## What the reviewer should know

- The Notebooks-to-Notes identifier rename is in the first tests commit, so the tests compile.
- At 120 columns the longest Notes rows (an acknowledged alert with a grade) lose the type pill, because `draw_list` drops the leftmost pill first. The test checks the type pill from 140 columns and the grade, status and scope at 120. I left `draw_list` alone.
- Until MIS-0122, `0` is consumed and shows no page.
- The Running-now card gained a `+N more` line when its rows overflow, like the first card.
- The project selector's chooser has no new test: its keys are read before page keys and that path did not change.
- Three tests are guards that pass before and after: `? QST-0001` in `act_tests.rs`, a digit still cancelling a confirmation, and `zero_over_a_ticket`.
- The old-code failures were seen at each tests commit, not in a separate worktree of the old code.
- `view.rs` has only its module comment changed and `docs/getting-started.md` only the `minifactory view` row, which keeps the hunks apart from MIS-0116.
