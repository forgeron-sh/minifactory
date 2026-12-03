+++
id = "MIS-0117"
title = "View sidebar: Notes with level, severity and priority, Settings on `,`, kind glyphs in Inbox, counts that agree with Running now, and Running now and the digits reaching tickets"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0068", "DEC-0060", "DEC-0061", "DEC-0062", "DEC-0046"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/decisions/DEC-0061-saved-views-in-the-view.md",
  "work/spikes/2026-12-03/view-model-delta.md",
  "crates/minifactory-cli/src/view/pages.rs",
  "crates/minifactory-cli/src/view/views.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/notes.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The view's sidebar and Home still carry DEC-0060's first names and counts: page 7 is "Notebooks" though it lists the typed notes of DEC-0046 and `minifactory notebook` reads a legacy archive; Settings sits on `0`; every Inbox row has the same `◆` whatever its kind; "N running" counts missions placed under RUNNING, so a running steward shows `0 running` beside a "Running now" row; Home's "done" counts abandoned missions; "Running now" cannot be selected; and a digit does nothing while a ticket is open (audit gaps 5, 7, 15, 16, 18 and 19, `work/spikes/2026-12-03/view-model-delta.md`). After this mission, the sidebar and Home follow DEC-0068's "The sidebar", the last two bullets of "A running mission" and the view's part of "Words": page 7 is **Notes**, whose rows show an alert's level, a defect's or a risk's severity and a debt's priority as pills and whose saved views filter on them; Settings is on `,`; each Inbox row has its kind's glyph; "N running" counts the live sessions "Running now" lists; Home counts done and abandoned apart; "Running now" rows open their session's ticket; and a page key works over a ticket. The human sees it in `minifactory view`; `status` and `view --all` print exactly what they print today.

## Scope

**Out of scope.**
- The Project page, its entry and key `0`, and the warning line under the project selector: MIS-0122, which builds on this mission. After this mission `0` shows no page.
- `minifactory` alone, the configured-project check in `view::run`, and the `view`, `instructions`, `init` help and `notebook` command words outside the view: MIS-0116. This mission edits `view.rs` only in its module comment.
- The next command on Inbox rows, cards and the key line, and the act result panel: MIS-0118. Inbox rows gain a kind here and a next command there; nothing here adds a `next` field.
- New acts (activate, acknowledge, accept, done, abandon, hold): MIS-0119. A "Running now" row has no act.
- The Phases tab, the phase on cards and the Live tab keeping an ended log: MIS-0120.
- The note ticket and every other ticket's content (properties, tabs, Gathers): MIS-0121. Only the note ticket's breadcrumb word changes here.
- New default views on Notes (an "Alerts" tab, say): DEC-0061's defaults All, Open and Fixed stay; the new fields are reached through `n` and `e`.
- `status`'s and `view --all`'s counts: DEC-0068 changes "N running" and "done" on the sidebar and Home only. `Snapshot::running_count` and `count(_, Section::Done)` keep their meaning, since `status.rs` and `overview/model.rs` read them.
- The Questions page: it keeps its key `9`, its rows and its views.

**Accepted risks.**
- Between this mission and MIS-0122, `0` shows no page and the help lists none on it: bounded by MIS-0122, which adds the Project page on `0`, and preferred to binding `0` to Settings for one mission longer, which MIS-0122 would then undo.
- A `views.toml` written by this mission says `page = "notes"`, which an older `minifactory` refuses whole (unknown page): accepted, the file is per user and the older binary is replaced by the newer one, not run beside it.
- The Nerd Font glyphs chosen for the new kinds show as missing characters in a font without them, as every Nerd Font glyph does (DEC-0062).

**Review focus.**
- `views.toml` written before this mission with `page = "notebooks"`: read as Notes, rewritten as `notes` on the next save, never refused (milestone 1).
- A note type without the property, and a debt or defect whose stored value is none: no grade pill, and dropped by a filter on that field (milestone 1).
- Two live sessions on one mission, a steward session, and a stale session: each counts once in "N running" and is one row of "Running now" (milestone 3).
- Selection on Home after a reread removes a "Running now" row or a "Needs you" row: the selection stays on a row that exists (milestone 4).
- A digit while the answer or hold line is open, or while an act waits for `y`: unchanged, it types or cancels; only browsing with a ticket open changes (milestone 4).

## Milestones

1. **Notes, with the grade pills and their filters, tests first.** Page 7 is `Notes` everywhere the view names it: the sidebar entry, the ticket breadcrumb of a note (`Notes ›`), the help overlay, and the title bar, which reads `Notes · questions are on page 9`. The enums keep their order with the variant renamed `Notes` (`Page` and `ViewPage`), and `views.toml` names the page `notes`. A row of the page shows, after its type pill and before its status pill, a grade pill: an alert's `level` (`warning`, `critical`), a defect's or a risk's `severity` and a debt's `priority` (`critical`/`urgent`, `high`, `medium`, `low`); a note or a trap, and a debt, defect or risk with no stored value, has none. Tones: `critical` and `urgent` red, `high` orange, `warning` and `medium` yellow, `low` dim. The page's filter fields are, in this order, type, status, scope, `level` (warning, critical), `severity` (critical, high, medium, low) and `priority` (urgent, high, medium, low); a row without the field's value is dropped by a set on it, the existing rule. The values come from the read layer of `notes` (`notes.rs`, `Entry`'s properties, exists: expose what the view needs, do not read the notes again), and `notes::notebook` is renamed `notes::typed` with its comment, since the word leaves the view. `parse` in `saved.rs` reads `page = "notebooks"` as Notes, and `render` writes `notes`. Unit tests on the rows and filters, a `saved.rs` test on both page words, TestBackend tests on the sidebar, title and pills, each failing before the code.

2. **Settings on `,` and a glyph per kind in Inbox, tests first.** `Page::digit` and `Page::from_digit` become `Page::key` and `Page::from_key`; Settings' key is `,`, and `0` is no page's key. `,` in browsing shows Settings from any page, as a digit shows its page; `0` changes nothing. The key line reads `1-9 pages   , settings` where it read `1-9 pages   0 settings`, and the help overlay lists `,` for Settings and `Notes` among the pages. Three icons are added to `icons.rs`, each one cell wide: `Mission` (`\u{f0ae}`, `◆`, `M`), `Question` (`\u{f128}`, `?`, `?`) and `Alert` (`\u{f071}`, `!`, `!`); with the existing `Initiative` and `Decision` they are the five kind glyphs, pairwise different in each set. An Inbox row, and the same row in Home's "Needs you" card, draws its kind's glyph in place of `Needs`, chosen from the row's id as `ui::kind_word` reads it; a kind outside the five keeps `Needs`. TestBackend tests in Unicode with one row of each kind, a unit test that the five glyphs differ in each set, and the existing width test over the enlarged `Icon::ALL`, each failing before the code. If ratatui gives one of the three Nerd Font glyphs a width other than 1, stop and say which.

3. **"N running" counts live sessions, and Home counts done and abandoned apart, tests first.** The sidebar's `N running` and Home's `N running` are the number of rows of "Running now": the sessions the snapshot reads as running or stale, of every role, the steward's included, a mission with two live sessions counting two. Home's counts line is `need you`, `running`, `queued`, `done`, then `⊘ N abandoned` (the `Abandoned` icon, faint) when N is not zero; `done` counts the missions placed under Done whose state is `done`, and `abandoned` those whose state is `abandoned`, so the two add up to the `done` of `status`. When the line is wider than the content window, the gaps between counts narrow from four spaces to two, and if it is still wider, counts are left out from the right, whole, never cut. `Snapshot::running_count` and `count(_, Section::Done)` are unchanged. Tests on a fixture with a running steward session and no running mission, with two live sessions on one mission, and with done and abandoned missions; a TestBackend test at 80 by 24 with every count of two digits; each failing before the code. Leaves the selection of "Running now" to milestone 4.

4. **"Running now" is selectable, a page key works over a ticket, and the words go, tests first.** Home's selection runs through the "Needs you" rows, then the "Running now" rows: Down from the last "Needs you" row selects the first "Running now" row, Up from it the last "Needs you" row; with no "Needs you" row the first "Running now" row is selected first. The card that holds the selection has the accent border, and the "Running now" card scrolls to keep the selected row shown, as "Needs you" does. Enter on a "Running now" row opens that session's ticket, the steward's included; no act key (`v`, `x`, `a`, `h`, `u`, `d`) is bound on it. After a reread, a selection past the last row moves to the last row. In browsing with one or more tickets open, a digit of a page (`1` to `9`) or `,` closes every ticket and shows that page; `0` does nothing and the tickets stay. The answer and hold lines, the confirmation, the view editor and the project list read their keys as today. The comments of `view.rs` and `view/` stop saying "NEEDS YOU", "four sections" and that the view is read-only, each rewritten with the words it now means (Needs you, the sections a mission is placed in). The `minifactory view` row of `docs/getting-started.md` says Notes and its pills and fields, Settings on `,`, the kind glyphs, what "N running" and Home's done and abandoned count (its sentence that the counts agree with `status` and `view --all` keeps only `need you` and `queued`), "Running now" and Enter, and the page keys over a ticket. Scripted-key tests for each case, each failing before the code.

## Checklist

- [ ] On the pages shown by `1` to `9` and `,`, and in the help overlay, no cell holds `Notebooks`; the sidebar's seventh entry reads `Notes`, `7` shows a title bar `Notes · questions are on page 9`, and a note's ticket breadcrumb starts `Notes ›`; shown by TestBackend tests that fail before the change.
- [ ] On Notes, a critical alert's row has a pill `critical`, a high-severity defect's and a high-severity risk's rows a pill `high`, an urgent debt's row a pill `urgent`, each between the type pill and the status pill; a note, a trap and a debt with no priority have no grade pill; shown by a TestBackend test and a unit test on the rows.
- [ ] The Notes page's filter fields are type, status, scope, level, severity and priority with the values written in milestone 1, in that order; a view `level = ["critical"]` keeps the critical alert and drops the warning alert and every other type; `severity = ["high"]` keeps the high defect and the high risk and drops the debt; `priority = ["urgent"]` keeps the urgent debt and drops a debt with no priority; shown by unit tests on `filter_notes` and the updated `each_page_has_the_fields_and_values_of_dec_0061`.
- [ ] A `views.toml` with `page = "notes"` and `filter = { level = ["critical"] }` is read; one with `page = "notebooks"` is read as a view of Notes, and after a save the file holds `page = "notes"` and not `notebooks`; one with `level = ["high"]` is refused whole, naming `level` and its values; shown by unit tests in `saved_tests.rs`.
- [ ] `,` shows Settings from Home, Inbox, Missions and Sessions; `0` leaves the page, the mode and the tickets as they were; `Page::from_key('0')` is none; the key line reads `1-9 pages   , settings   Tab sidebar …`; shown by scripted-key tests and the updated key-line test.
- [ ] In Unicode, Inbox rows of a mission, a question, an alert, a draft initiative and a proposed decision start with `◆`, `?`, `!`, `▲` and `◇`, and Home's "Needs you" card draws the same glyph for the same row; the five kind glyphs differ pairwise in Nerd Font, Unicode and ASCII, and every glyph of `Icon::ALL` is one cell wide in each set; shown by a TestBackend test and unit tests in `icons_tests.rs`.
- [ ] With a running steward session and no running mission, the sidebar shows `1 running`, Home `1 running`, and "Running now" one row, while `status` still prints `running 0`; with two live sessions on one mission, all three show 2 and `status` prints `running 1`; shown by tests that fail before the change.
- [ ] With one done and one abandoned mission under Done, Home shows `● 1 done` and `⊘ 1 abandoned`, and `status` and `view --all` print `done 2` as before; with no abandoned mission, Home has no `abandoned` count; at 80 by 24 with every count of two digits, the counts line holds no partial count; shown by TestBackend tests and the updated `status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place`.
- [ ] On Home, Down from the last "Needs you" row selects the first "Running now" row, Enter opens the ticket of that session (a coder's, and a steward's), and `v`, `x`, `a`, `h`, `u` and `d` on that row leave the store unchanged; with no "Needs you" row, Enter on Home opens the first live session; after a reread with one session fewer, the selection is on a row that exists; shown by scripted-key tests.
- [ ] With a mission ticket open, and with a session ticket stacked over it, `4` closes both and shows Missions, `,` closes them and shows Settings, and `0` leaves both open; with the answer line open, digits still type (the existing `with_the_answer_line_open_the_digits_fill_the_proposed_answer_and_do_not_change_page` passes unchanged); shown by scripted-key tests.
- [ ] `git grep -n "NEEDS YOU\|four sections" -- crates/minifactory-cli/src/view crates/minifactory-cli/src/view.rs` has no hit, and the module comment of `view.rs` no longer says read-only; shown by the command.
- [ ] `git grep -n "Notebooks\|notes::notebook" -- crates/minifactory-cli/src docs/getting-started.md` has no hit, and the `minifactory view` row of `docs/getting-started.md` names `,` for Settings; shown by the command.
- [ ] Still unchanged: `status`, `view --all` and their tests (`tests/cli/status.rs`, `tests/cli/overview.rs`, `src/overview/model_tests.rs`) pass unmodified.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Context.** DEC-0068 is the authority for every point here; DEC-0060's sidebar table and DEC-0062's Settings key are changed by it. DEC-0061 is here for the `views.toml` format and the rule that a row without a field's value is dropped by a set on it. The audit cites the lines each gap lives at (`view/model.rs:253-258` for the count, `view/draw.rs:988` for the glyph, `view/app.rs:940-945` for the digit). `pages.rs` and `views.rs` hold the two enums this mission changes.

**Choices made by the author**, each a point DEC-0068 leaves open:
- A risk's severity shows and filters with a defect's: same property, same values (`Severity` in `minifactory-model/src/note.rs`), and DEC-0046 gives both types the field.
- The grade pill shows the value alone (`critical`, not `level critical`): the type pill beside it says which property it is.
- `page = "notebooks"` stays readable in `views.toml`, so a human's saved views survive the rename; it is never written again.
- The kind glyphs: `◆`, `?`, `!`, `▲`, `◇` in Unicode, from the audit's sketch with `?` and `!` in place of glyphs another kind already used; ASCII `M`, `?`, `!`, `%`, `<`; Nerd Font tasks, question, warning, rocket and gavel.
- "N running" is the length of "Running now" (the snapshot's `running` sessions, stale included), which is what makes the two agree by construction.
- `abandoned` shows on Home only when not zero, and Home's done and abandoned split the Done section, so their sum is `status`'s `done`.
- With a ticket open, `0` does nothing until MIS-0122 gives it a page.

**Existing code to reuse.** `ui::kind_word`, exists. `notes::Entry` and its properties, exist. `pages::running_now`, exists: the count is its length. `Ticket::open` opens a session by id, exists. `pages::mission_glyph` stays for the Missions page. The `first_of` scroll of "Needs you", exists.

**Tests this mission makes false**, with their new result:
- `view/ledger_draw_tests.rs`: the sidebar names at lines 82, 97 and 123 (`Notes`); `notebooks_are_listed_with_type_status_scope_and_title` (title `Notes · questions are on page 9`, renamed); the `('7', Page::Notebooks, "Notebooks")` row at 328 and `("7", "Notebooks")` at 406 (`Notes`).
- `view/ledger_tests.rs`: 517, 526 and 544 (`Page::Notes`); `the_pages_have_the_digits_of_dec_0060` (uses `key` and `from_key`, Settings on `,`, `from_key('0')` none).
- `view/pages_tests.rs`: `the_sidebar_and_home_count_what_status_and_the_overview_count` (running is `running_now`'s length; done plus abandoned is `count(_, Section::Done)`); 285 (`Page::Notes`).
- `view/place_tests.rs`: `status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place` (the `status` and `view --all` parts unchanged; Home's line has running as the live sessions of the fixture and done and abandoned apart).
- `view/shell_tests.rs`: 127 (`Notes`); `digits_show_the_pages_and_zero_shows_settings` (`,` shows Settings, `0` changes nothing; renamed); `the_key_line_has_the_prototypes_order_and_three_spaces_between_hints` (`, settings`).
- `view/settings_tests.rs`: 77, 430, 524 (`typed(",")`) and 494 (`, settings`).
- `view/icons_tests.rs`: `PAGES` at 132 (`","` for `"0"`) and the glyph table at 62 (three new rows).
- `view/pacing_tests.rs:164` (`','` for `'0'`: with `0` the view stays on Home and draws at Home's rate, so the test fails as written).
- `view/theme_tests.rs:195` and `:229` (`","` for `"0"`).
- `view/saved_tests.rs:514` and `:530` (`ViewPage::Notes`, `"notes"`).
- `view/views_tests.rs`: `each_page_has_the_fields_and_values_of_dec_0061` (three new fields), 30 and 377 (`ViewPage::Notes`).
- `view/act_tests.rs:642` asserts `!screen.contains("◆ QST-0001")`; with the question glyph `?` it would pass vacuously: assert on `? QST-0001`.

**Searches run, with their hits:** `Notebooks\|notebooks` in `src/view*`: 50 (all in `view/`, in touches). `notes::notebook`: 1 (`view/ledger.rs:137`). `running_count`: 15 (`status.rs:256` and `overview/model.rs:184` false hits, unchanged on purpose). `Section::Done`: `status.rs:260` and `overview/model.rs:187` false hits, unchanged. `\.digit()\|from_digit`: 4 (`app.rs:941`, `ledger_tests.rs`). `'0'\|"0"` in `src/view`: 22, of which `act_tests.rs:499` (`"a0"`, a typed answer) and `shell_tests.rs:434` (a digit typed into the answer line) are false hits. `Icon::Needs`: `draw.rs:766` (Home's `need you` count) and `:1272`, `:1442`, `ticket_draw.rs:356`, `pages.rs:60` stay `Needs`; only `draw.rs:893` and `:988` change. `NEEDS YOU\|four sections`: `view.rs:1`, `view/model.rs:1, 19, 98, 141, 615`, `view/act_tests.rs:800`, `view/tests.rs:405, 982, 1132` change; `status.rs:32` is a false hit (outside the view, DEC-0068 names the view's comments). Mechanical check: every file outside `touches` hit by these searches is named above as a false hit.

**Shared files.** MIS-0116 runs in the same wave and also touches `view.rs` (only `run`) and `docs/getting-started.md` (a new `minifactory` row and the two `notebook` rows): keep this mission's hunks to `view.rs`'s module comment and the `minifactory view` row. MIS-0118, MIS-0120, MIS-0121 and MIS-0122 build on this mission in `app.rs`, `draw.rs`, `pages.rs` and `model.rs`: keep hunks local to the functions each milestone names, and do not reorder or reformat neighbouring code.

**Stop conditions.** If ratatui gives a new Nerd Font glyph a width other than 1, stop and say which. If a test needs a file outside `touches`, stop and say so.
