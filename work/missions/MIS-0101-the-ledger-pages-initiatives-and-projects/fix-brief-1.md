# Fix brief 1 for MIS-0101

Mission MIS-0101, reviewed commit `933e05e`, round 1 of 3.

Items in working order: 1.1.

Everything not listed here is a note in the notebook, and is not to be touched in this round. Keep every existing assertion.

### Item 1.1: Keep `N running` and `N queued` in the sidebar at 80×20

- **Blocks because:** DEC-0060, listed in the mission's `decided`: "The bottom shows `N running` and `N queued`" and "The terminal must be at least 80×20". The view at 80×20 is the supported minimum, and there the two counters are gone. The new sidebar entries (milestone 2) are what pushed them out.
- **Evidence:** at `933e05e`, `minifactory view` in tmux at 80×20 on a store with any content: the sidebar ends at `◆ Questions 3` on row 17, and the rows below, down to the frame's bottom, hold no `running` and no `queued`. At 80×24 both show. The prototype at 80×20 keeps both counters (it gives up its last entry instead). The coder's test `at_80_by_20_every_entry_shows_and_the_counts_that_would_cover_one_give_way` (`view/ledger_draw_tests.rs`) asserts the absence, so it passes.
- **Actor:** anyone with a terminal at the minimum size DEC-0060 names, in normal use, from the first screen.
- **Expected:** at every height from 20 up and at every width from 80 up, the sidebar shows all nine entries (Home, Inbox, Initiatives, Missions, Sessions, Drives, Notebooks, Decisions, Questions), both section names, the project selector and both counters `N running` and `N queued`. Below 20 rows the existing one-line request is unchanged.
- **Scope:** `crates/minifactory-cli/src/view/draw.rs`, and `crates/minifactory-cli/src/view/ledger_draw_tests.rs` for the test.
- **Proof of done:** replace the assertion of `at_80_by_20_every_entry_shows_and_the_counts_that_would_cover_one_give_way` (it contradicts DEC-0060; this is the one allowed change to an assertion) with a test that fails at `933e05e` and passes after: on the ledger fixture, at 80×20, 120×20, 140×20, 170×20 and 200×20, every entry, the selector's project name, `running` and `queued` are on screen, and `queued` is below `Questions`. Keep a test at a taller height (24, 40) that checks the sidebar layout there is unchanged (blank row before each section name, counters at the bottom). Commands: `cargo test -p minifactory-cli --bin minifactory view::`, and `minifactory view` in tmux at 80×20.
- **Non-goals:** the other differences from the prototype (NB notes of this review); the truncated path in the selector's file line at 120 columns; the prototype's choice of dropping the last entry at 80×20 (do not copy it).
- **Suggestion:** when the sidebar's rows exceed the height, drop the blank rows between sections first. The sidebar has four blank rows (after the name, after the selector, before each section name) and two rows are missing at 80×20.
- **Depends on:** none.
