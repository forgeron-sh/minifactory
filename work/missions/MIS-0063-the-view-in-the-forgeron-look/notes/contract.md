# Contract MIS-0063

Rulings (where the mission leaves room):
- R1 Milestone states keep the marks `board` gives them today (`○`): MIS-0062 tests bind them. Cost if wrong: in-progress milestones look idle.
- R2 A mission with only a stale session is not an orphan: its stale session is listed under RUNNING.
- R3 A running mission with an open question is not an orphan: its question is already under NEEDS YOU.
- R4 `Section::ALL` becomes Waiting, Running, Queued, Done (the prototype's order); Tab follows it and the first selection is the first section that has a row. Keys unchanged.
- R5 The top line drops the "read HH:MM:SS" of the old header (not in the prototype); `view --all` keeps its own.
- R6 Log lines are cut to the panel width, one row each (NB-0190, option "cut it").
- R7 Footer words: `↑↓ move  Tab section  ⏎ open  Esc back  r read now  q quit`, after the act keys of the selected item; no `l`, `/`, `?`.
- R8 The detail screen (Enter) is not restyled: not asked.

| # | Requirement | Variants | Test |
|---|---|---|---|
| M1.a | marks/words/colours from ui.rs | every state of MissionState, SessionState, QuestionState, DecisionStatus, MilestoneState, FixState | ui::tests::every_state_of_every_enum_has_its_mark |
| M1.b | exhaustive match on state enums | a new variant is a compile error (code) | compile; ui tests |
| M1.c | NO_COLOR / TERM=dumb | draw with colour false has no colour; with colour true has | draw_tests colour_* |
| M1.d | unit tests on model rows | each of 4 sections | view/tests.rs rows_* |
| M2.a | top line project+branch left, counts right | 80x24, 120x40 | draw_tests::top_line_* |
| M2.b | left panel sections NEEDS YOU/RUNNING/QUEUED/DONE · n, rows mark id title right, selected reverse | 80x24, 120x40; each section; selected in each | draw_tests::left_panel_* |
| M2.c | right panel: id+title bold, state line, MILESTONES n/m, SESSIONS rows, LIVE log cut to width | mission from each section; with/without session; long log line | draw_tests::right_panel_* |
| M2.d | plain square-corner panels | no rounded corner glyph | draw_tests |
| M2.e | footer keys only real ones | selected kinds; read-only | draw_tests::footer_* (existing + new) |
| M3 | view --all marks, colours, reverse selection | ok line, unreadable line, strays | overview/screen_tests |
| M4 | running mission without a session under NEEDS YOU with `coder ended mid-way` + run command, not RUNNING/QUEUED | round 0 (coder), round>0 (fixer), with live session (stays), stale session, open question | view/tests.rs orphan_* |
| M5 | guide | doc | review of text |
| C1 | keys/shows unchanged | existing tests | existing suites |
