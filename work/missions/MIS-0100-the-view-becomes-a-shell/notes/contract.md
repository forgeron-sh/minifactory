# MIS-0100 contract

Rulings: row order glyph, id, title (DEC-0060, mission) over the prototype's id, glyph. Sidebar `Minifactory` on row 1, blank row 2, project row 3 (prototype, row 0 is the margin). The status, confirmation and typing line replaces the key line on the last row, at full width, so the confirmation stays readable at 80 columns. The acts stay bound only while the content has the focus and no ticket text is being typed.

| Row | Variants | Test (file) |
| --- | --- | --- |
| M1 each MissionState in DEC-0060 column with own glyph | 8 states | pages_tests::every_mission_state_lands_in_its_column_with_its_glyph |
| M1 sessions: Running, Stale, Waiting, Exited 0, Exited 1, TimedOut, Interrupted, Failed, Lost | 9 | pages_tests::every_session_end_lands_in_its_column |
| M1 sidebar counts = status and view --all | inbox, running, queued, on a seeded store | pages_tests::the_counts_equal_status_and_the_overview |
| M1 Inbox rows in status order, drafts initiatives, alerts, non-blocking questions | | pages_tests::inbox_lists_what_status_lists |
| Sidebar 22/28/32 at 120/170/200; first rows | 3 widths | shell_tests::sidebar_widths_and_first_rows |
| 80x20 draws; 79x20 and 80x19 one line | 3 sizes | shell_tests::terminal_sizes_at_the_edges |
| 1,2,4,5 change page; 3,6-9,0 nothing | 10 keys | app_tests::digits_select_built_pages_only |
| t switches board/list on Missions and Sessions; title bar Board List highlighted; none on Home, Inbox | 4 pages | shell_tests::board_and_list_in_the_title_bar |
| session card in Running has no "running", corner = duration | | shell_tests::a_running_session_card_says_no_running |
| state glyphs on rows and cards | 8 | shell_tests::rows_and_cards_show_the_state_glyphs |
| answer line open: digits fill the proposed answer, no page change | | act_tests (existing, adapted) + app_tests::digits_in_the_answer_line_do_not_change_page |
| each act from Inbox and (mission acts) from Missions board and list | 8 acts x pages | act_tests (adapted) + shell_acts_tests |
| read-only: a v x u d h write nothing on four pages, key line says read-only | 4 pages x 6 keys | shell_acts_tests::read_only_binds_nothing_on_any_page |
| Inbox lists what status lists; v on draft initiative writes nothing; non-blocking question once | | existing tests.rs + act_tests, pages_tests |
| view refuses without terminal, restores, rereads | | existing signal_tests, screen_tests |
| project opened from view --all shows the shell read-only; q returns | | overview screen_tests (existing) + shell read-only test |
| detail inside the content frame | | shell_tests::enter_opens_the_detail_inside_the_frame |
| milestone 4 guide | | docs/getting-started.md |
