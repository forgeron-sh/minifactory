# MIS-0100 fix round 1

Reviewed commit `38b6534`, fix brief 1 (item 1.1), and the supervisor's additions of the message that started the round: the differences (a) to (h) against `docs/prototypes/view-shell.py`, and the vacuous `refs` assertion.

## What was wrong, what changed

- **1.1, the corner fact** (`draw.rs`, `draw_card`). The corner was left out when it and the identifier did not both fit. It is now always drawn, whole up to the inner width of the card, and the identifier is cut to the room before it. At 120 and 140 columns every board card shows `queued Nth`, a live duration, `round N` or a head.
- **(a) Home** is centred as the prototype's `view_home` (its block of the counts line and the two cards in the window, `y = max(1, (h - block) / 2)`). The prototype's banner stays for MIS-0105.
- **(b) The Needs you card** shows the prototype's short facts (`InboxRow::short`): the mission of a question, `proposed`, `draft to validate`, `held: <reason>`, `needs a decision`. They are flush right and whole up to 24 cells (the prototype cuts at 16, which cuts its own `draft to validate`); the title keeps the rest. Columns 2, 4 and 14 as the prototype.
- **(c) Title bar**: the title is at column 2, aligned with the rows, and the layouts end two cells from the edge, as the prototype's `topbar`.
- **(d)** A blank row under the rule: pages start their rows and heads at row 3 of the content (`TOP`), cards two rows under the heads. The detail starts there too.
- **(e) Pills** have the grey cell behind them (colour 236 with colour on, none without), the dot in its tone, the word in dim, one cell between pills. No caps (MIS-0104).
- **(f) A waiting session card** says `on QST-nnnn`, the open question its session asked (`Snapshot::asked_by`, read with the proposals).
- **(g) Mission cards** show `done/total` milestones in the foot after the bars and the lane, except on a done or abandoned mission (`Snapshot::milestones`, read for the missions that are not closed).
- **(h) Key line**: the prototype's order (pages, `Tab sidebar`, move, open, `t list/board`, `?`, `q`), three spaces between hints. The keys of the selected item stay first, and `q quit` is kept at narrow widths.
- **Vacuous assertion**: in `the_mission_acts_work_from_missions_in_both_layouts_...` `before` is taken before the confirmation is drawn.

## Tests, and how they fail at the reviewed commit

Tests commit `172fa63`, run on the code of `38b6534` (a tests-only change on top of it): 6 new tests failed, 15 existing passed.

| Test | Fails because |
| --- | --- |
| `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns` | no card has its fact at 120 and 140 (the review's finding) |
| `home_is_centred_as_the_prototypes_home_and_its_needs_card_gives_short_facts` | Home was at the top, the card showed `open · waits for …` |
| `the_title_aligns_with_the_rows_and_a_blank_row_follows_the_rule` | title at column 0 and no blank row |
| `a_pill_has_the_grey_cell_behind_it_and_none_without_colour` | no background behind a pill |
| `a_waiting_session_card_says_which_question_it_waits_on_and_a_card_counts_its_milestones` | the waiting card showed the mission's title, and no counts |
| `the_key_line_has_the_prototypes_order_and_three_spaces_between_hints` | other order, two spaces |

After the code, the first run of four of them failed for faults in the tests themselves, which I corrected without touching a product assertion: they skipped four rows where the head now starts a row lower; `Cell::style().bg` is `Reset`, not `None`, for a cell nobody painted; one looked for the title after column 24 where the frame of a 140-column terminal is at 28; one took a sidebar word for content.

The existing `a_session_card_in_the_running_column_...` skips five rows instead of four, since the head moved down one row (setup only).

## Siblings and side effects checked

- Corner: session cards share `draw_card` and keep their corner (`shell_tests::a_session_card_in_the_running_column_...`, still passing). A corner longer than the inner width is cut. At 80 columns the card stays ten cells wide (note 3, not in scope); the new tests do not run there.
- Row start (`TOP`): Inbox, both lists, both boards, the detail and the help; `every_page_and_layout_draws_at_the_four_sizes_...` still passes at 80x24, 120x40, 170x40 and 200x50, and the `+N more` row follows the new first row.
- Reading: `read` adds one read per milestone of each open mission and one per open question already read. Done and abandoned missions add none.

## Commands on the final commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 515, 885 (1 ignored), 676, 385, 1 and 2 passed, 0 failed.
- The cli integration binary as uid 65534, `view::`: 24 passed.
- `cargo test -p minifactory-cli --bin minifactory view::`: 133 passed.

## Not done

Not run in tmux at 120x40 and 140x40: this container has no tmux session of mine; the drawing is checked on the test backend at those widths. The prototype's `0:43` duration format, the `◆` beside a waiting mission's id on a card, a `merged 2h ago` line, a `⌂` before the host on session rows, and `╭─ Title` box titles stay as listed in the review (not in the supervisor's list).

## Notebook candidates

None.
