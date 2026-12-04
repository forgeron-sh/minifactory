# MIS-0101 fix round 1

Reviewed commit `933e05e`, fix brief 1, item 1.1.

## What was wrong, what changed

- **1.1, the counts at 20 rows** (`view/draw.rs`, `draw_sidebar`). The sidebar needs rows 5 to 17 for its entries and section names with a blank row before each section, and the counts sit on the third and second rows from the bottom. At 20 rows the last entry took row 17, so the counts gave way. Now, when the entries, the section names, the two blank rows before the section names and the counts do not fit, those two blank rows are dropped. That frees exactly the two missing rows at 20, the minimum DEC-0060 allows, so the counts show at every allowed height. From 21 rows up the layout is the one of `933e05e`. The blank rows after the name and after the project stay: dropping them would move the selector's row, and they are not needed at 20 rows. Below 20 rows the existing one-line request is drawn instead, unchanged.

## Tests, and how they fail at the reviewed commit

Tests commit `c99ad4d`, run on the code of `933e05e` (a tests-only change on top of it).

| Test | At `933e05e` |
| --- | --- |
| `at_20_rows_every_entry_the_selector_and_both_counts_show_at_every_width` (80, 120, 140, 170, 200 columns: the nine entries, both section names, the project's name, `running` and `queued`, and `queued` below `Questions`) | fails: `running at 80x20` |
| `at_24_and_40_rows_the_sidebar_keeps_its_blank_rows_and_the_counts_at_the_bottom` | passes, as it must: it guards the layout above 20 rows |

`at_80_by_20_every_entry_shows_and_the_counts_that_would_cover_one_give_way` is replaced by the first test, the one assertion change the brief allows.

## Siblings and side effects checked

- Widths: the sidebar is 22, 28 or 32 columns wide; the five widths of the test cover the three.
- Heights: 20 (gaps dropped), 21 (gaps kept and counts shown, as at `933e05e`), 24 and 40 (layout guarded by the second test).
- Other readers of the sidebar's rows: none. The view has no mouse handling and no code maps a screen row to an entry; the sidebar's focus moves by entry, not by row. `the_sidebar_has_initiatives_under_workshop_...` and the MIS-0100 sidebar tests in `shell_tests` still pass at 40 rows.

## Commands on the final commit

In `notes/fixes/round-1/commands.md`. On `f19a55c`: fmt and clippy clean, `cargo test --workspace` 548, 929 (1 ignored), 677, 401, 1 and 2 passed, 0 failed. `view::` 165 passed. Seen in tmux at 80x20 and 80x24.

## Commits since the reviewed head

- `c99ad4d` tests (failing at `933e05e`)
- `f19a55c` the fix

## Not done

Not run as uid 65534. Not compared with the prototype at 80x20 beyond the counts: the prototype drops its last entry there, which the brief excludes.

## Notebook candidates

None.
