# Notes of MIS-0101

## Milestone 1
status: closed
tests commit: 28ffbc8   code commit: 4dc5168
counts: 9 new tests (ledger_tests), 9 pass; the digits test passed on the declarations, by design
ruling: notes and questions newest first by time then id, the others by id descending; why: the model has no creation time for initiatives, drives and decisions; if wrong: swap one sort
ruling: a cleaned drive shows no last save; why: its content ref is gone (DEC-0014); if wrong: show the last save from before cleaning, which needs the history kept
ruling: no cleaned project drive in the tests; why: a project drive is permanent and `clean_drive` refuses it (DEC-0047); if wrong: none
ruling: the bar rounds half to even (the prototype's Python `round`); why: the prototype is the authority; if wrong: one comparison in `ledger::bar`
surprise: `seeded()` already holds an open question (QST-0001); evidence: ledger_tests counts 5 questions, 3 open

## Milestone 2
status: closed
tests commit: 11176ae, a33b934   code commit: 9619612
counts: 13 new tests (ledger_draw_tests 11 + 2 changed tests of shell_tests and 1 of pages_tests), all pass
ruling: on a terminal of 20 rows the two bottom counts give way to the last entry; why: 5 + 13 sidebar rows leave row 17 to both; if wrong: shift the sidebar up one row at that height
ruling: the key line says `1-9 pages` (the prototype says `1-0 views`; 0 is Settings, MIS-0104); why: it must not name a key that does nothing; if wrong: one string
surprise: MIS-0100's tests had to change in expected values only: digits (3, 6-9 now show pages), sidebar lines, `Down` count in the tab test, key line

## Milestone 3
status: closed
tests commit: d1bf803, e1fe162   code commit: 288c13e
counts: 8 selector tests + 1 overview test + 2 pty tests; all pass
ruling: an unreadable entry keeps the list open and its line is the result line; why: nothing was opened; if wrong: close the list on Enter
ruling: an invalid `projects.toml` lists only the starting repository with the failure on one line; why: same as a missing file, and the reason is shown; if wrong: refuse to open the list
ruling: a project listed twice (the start and a toml entry for it) is not deduplicated; why: DEC-0060 lists both sources; if wrong: skip entries whose workdir equals the start
ruling: a switch lands on Home with default cursors; why: the cursors of one project mean nothing in another; if wrong: keep the page
surprise: the pty tests read the terminal word by word (cursor moves between words); evidence: first run of view_all_* failed on a test cause, fixed by waiting for the last word `stay.`

## Milestone 4
status: closed
code commit: a6e98b9
next: report
