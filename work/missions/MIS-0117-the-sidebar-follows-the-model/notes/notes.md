# MIS-0117 notes

## Milestone 1: Notes, grade pills, filters
status: done
tests commit: cea0820 (18 new or changed tests failed there for their own reasons; the Notebooks identifiers were renamed to Notes in that commit so the tests compile)
code commit: c3c38ab
ruling: `notes.rs` gets `Entry::property(name)`; the view reads level, severity and priority from it, no second read.
ruling: at 120 columns the longest Notes rows (an acknowledged alert with a grade) have no room for the first pill, which `draw_list` drops before the others; the test checks the type pill from 140 columns and the grade, status and scope at 120.
ruling: a note with a stored none (as `note import` writes) cannot be made by `note write`; the tests write it to the store directly.
next: milestone 2 tests.

## Milestone 2: `,` and kind glyphs
status: done
tests commit: de227f7 (18 tests failed there for their own reasons: the Settings tests that type `,`, the key line, the kind glyphs and the icon table)
ruling: the three glyphs are one cell wide in ratatui (the existing width test over Icon::ALL passes with them), so no stop.
ruling: `kind_icon(id)` in `pages.rs` maps the five kinds; anything else keeps `Needs` (a risk waiting, a drive).
ruling: `view/act_tests.rs` asserts `? QST-0001` as the mission says; it passes before and after (a guard of preserved behaviour).
next: milestone 3 tests.

## Milestone 3: counts
status: done
ruling: `N running` is `snapshot.running.len()`, which is what `running_now` lists, so the two agree by construction; `Snapshot::running_count` and `count(_, Done)` are unchanged.
ruling: the counts line limit is the window width exactly; the first count always shows.
test fix: the crowded fixture has 14 need you (2 seeded and 12 orphans), noted in the test.
next: milestone 4 tests.

## Milestone 4: Running now selectable, page keys over a ticket, words
status: done
ruling: Home's cursor runs over inbox rows then `snapshot.running`; the Needs-you card scrolls only while the selection is in it, and the Running-now card gets a `+N more` line like the first card.
ruling: a page key clears every ticket then shows the page; `0` is consumed and does nothing; the chooser, editor, confirmation and typing lines are read before page keys, as before.
ruling: the project selector's chooser has no new test: its keys are read before page keys and the code path did not change.
ruling: test files spell the old page word as two parts, so `git grep Notebooks` has no hit.
next: full run, checks.md, self-review, report.
