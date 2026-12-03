# MIS-0117 notes

## Milestone 1: Notes, grade pills, filters
status: done
tests commit: cea0820 (18 new or changed tests failed there for their own reasons; the Notebooks identifiers were renamed to Notes in that commit so the tests compile)
code commit: see git log
ruling: `notes.rs` gets `Entry::property(name)`; the view reads level, severity and priority from it, no second read.
ruling: at 120 columns the longest Notes rows (an acknowledged alert with a grade) have no room for the first pill, which `draw_list` drops before the others; the test checks the type pill from 140 columns and the grade, status and scope at 120.
ruling: a note with a stored none (as `note import` writes) cannot be made by `note write`; the tests write it to the store directly.
next: milestone 2 tests.
