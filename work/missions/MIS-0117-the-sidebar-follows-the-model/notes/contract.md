# MIS-0117 contract

One row per checklist line and milestone sentence; variants listed where the text ranges over several. Tests are in `crates/minifactory-cli/src/view/`.

## Milestone 1 (Notes, grade pills, filters)

| Requirement | Variants | Test (file) | Guards a change |
| --- | --- | --- | --- |
| No cell holds `Notebooks`; sidebar 7th entry `Notes`; `7` title `Notes · questions are on page 9`; breadcrumb `Notes ›` | every page 1-9, `,` page, help overlay, ticket of a note | `ledger_draw_tests`: the_ticket_of_a_note_has_notes_in_its_breadcrumb_and_no_screen_says_notebooks, notes_are_listed_..., sidebar tests, keys_3_6_7_8_and_9, pages_say_so | yes |
| Grade pill between type and status | critical alert; high defect; high risk; urgent debt; no pill: note, trap, debt no priority, defect no severity | `ledger_draw_tests`: a_row_of_notes_shows_...; `ledger_tests`: a_note_row_has_the_grade_... | yes |
| Tones | critical/urgent red, high orange, warning/medium yellow, low dim | `ledger_draw_tests`: a_grade_is_red_... | yes |
| Filter fields in order type, status, scope, level, severity, priority with values | each field | `views_tests`: each_page_has_the_fields_and_values_of_dec_0061 | yes |
| level/severity/priority sets keep/drop | level critical (drops warning, other types); severity high (defect and risk, drops debt); priority urgent (drops debt without priority); intersection with type | `views_tests`: a_view_on_level.., a_view_on_severity.., a_view_on_priority.., the_new_fields_combine.. | yes |
| views.toml `notes` read, `notebooks` read as Notes and rewritten `notes`, `level=["high"]` refused naming level and values | read, legacy read, save rewrite, refusal | `saved_tests`: a_file_with_page_notes..., a_save_rewrites_a_notebooks_page... | yes |
| `notes::notebook` renamed `notes::typed` | grep | command in checklist | n/a |
| Ruling: grade value read from `notes::Entry` properties through an accessor, no second read | | | |

## Milestone 2 (`,` and kind glyphs)

| Requirement | Variants | Test | Guards |
| --- | --- | --- | --- |
| `Page::key`/`from_key`; Settings `,`; `0` no page | all ten pages; `from_key('0')` none | `ledger_tests`: the_pages_have_the_digits_of_dec_0060 (updated) | yes |
| `,` shows Settings from Home, Inbox, Missions, Sessions; `0` leaves page, mode and tickets | four pages; mode Browse | `shell_tests`: digits_show_the_pages_and_comma_shows_settings_and_zero_changes_nothing | yes |
| Key line `1-9 pages   , settings   Tab sidebar …`; help lists `,` and Notes | key line, help | `shell_tests` key line test; `ledger_draw_tests` breadcrumb/help test | yes |
| Three icons Mission, Question, Alert, one cell each; five kind glyphs pairwise different per set | Nerd, Unicode, ASCII; width of every `Icon::ALL` | `icons_tests` | yes |
| Inbox row and Home Needs-you row draw their kind's glyph; kind outside the five keeps `Needs` | mission, question, alert, initiative, decision, other | `ledger_draw_tests`/`home_tests`: kind glyphs in Inbox and Home | yes |

## Milestone 3 (counts)

| Requirement | Variants | Test | Guards |
| --- | --- | --- | --- |
| Sidebar and Home `N running` = rows of Running now | running steward, no running mission; two live sessions on one mission; a stale session; status keeps `running 0`/`running 1` | `pages_tests`, `place_tests` | yes |
| Home line: need you, running, queued, done, `⊘ N abandoned` only when not zero | zero abandoned; one done + one abandoned; sum equals status `done` | `pages_tests`, `home_tests` | yes |
| Narrow gaps four to two, then drop counts from the right, whole | 80x24 two-digit counts; wide terminal | `home_tests` | yes |
| `running_count` and `count(_, Done)` unchanged | status/overview tests unmodified | existing tests | n/a |

## Milestone 4 (Running now selectable, page key over ticket, words)

| Requirement | Variants | Test | Guards |
| --- | --- | --- | --- |
| Down from last Needs-you row selects first Running-now row, Up returns; none waiting: first running row first | with and without Needs you rows | `home_tests`/`shell_tests` scripted keys | yes |
| Accent border follows selection; Running-now card scrolls | selection in either card; many sessions | `home_tests` drawn | yes |
| Enter opens that session's ticket: coder, steward; no act key binds (`v x a h u d`) store unchanged | each of six keys | scripted keys | yes |
| After a reread a selection past the last row moves to last row | one session fewer; one waiting row fewer | scripted keys | yes |
| Browsing with ticket(s): `1`-`9` and `,` close every ticket and show the page; `0` does nothing, tickets stay | one ticket; two stacked | scripted keys | yes |
| Answer/hold line, confirmation, editor, project list unchanged | answer line digits (existing test), hold line, confirm cancel, editor, chooser | existing tests + new for hold line and confirm | preserved |
| Comments: no `NEEDS YOU`, `four sections`, read-only in module comment | grep | command | n/a |
| getting-started row | docs | command + read | n/a |
