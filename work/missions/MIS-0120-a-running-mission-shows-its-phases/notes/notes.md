status: closed
tests commits: bb91388 (m1), 1f54a9e (m2), see git log for m3 and m4
ruling: Ticket keeps its tab list in a private field set at open and at every reread; why: `tabs()` needs the mission's state and callers have no snapshot; if wrong: a caller that built a Ticket by struct literal breaks (none exists)
ruling: the tab shown keeps its name when the list changes, and goes to the first tab when the name is gone (cannot happen for a mission); why: spec
ruling: `live::phases` puts `merge` after the running phases; why: "ends the list with merge"; if wrong: a merged mission with a live session would list the session first, which cannot happen in practice
ruling: Live reads the newest session of `Snapshot::sessions` only when `Snapshot::running` holds none of the mission's; Live.lines became `Option<Vec<String>>` so "no log anywhere" is not an empty log
ruling: the Phases tail is the log of the newest live session, drawn under every running phase (as `render` does); why: `render` puts the tail under each `Running` phase; if wrong: a mission with two live sessions shows the same tail twice
ruling: the_live_tab_says_so_when_no_session_runs moved from `ledger()` to `seeded()`; why: `ledger()` gives MIS-0004 the session of a cleaned session drive (ledger_tests.rs `drive`), so MIS-0004 there has an ended session and Live now shows it; same assertions
ruling: draw_card's corner may start one column further left; why: `reviewer 2h00m` is 14 columns and the card gave 13 at 120 columns, so the corner would have been clipped; if wrong: the corner touches the card border by one column on a full-width corner
surprise: tests named in the mission notes plus `the_mission_drive_tab_says_so_without_a_drive_and_with_an_empty_one` needed one more Tab for MIS-0002 (not listed in the mission)
next: none
