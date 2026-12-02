# Review of MIS-0100

Reviewed head: `38b6534`. Code is at `91b770e` and tests at `38b6534`, on base `f8fe40b`. Lane `full`.

**Verdict: not valid.** The fix is in `fix-brief-1.md`.

**Blocking findings**

1. Below about 160 columns, the Missions board drops each card's corner fact whenever the fact and the identifier do not both fit (`view/draw.rs:794`).
   - At 120×40 no mission card shows `queued Nth`, a live duration of a minute or more, `round N` or a head.
   - At 140×40 the durations show, but `queued Nth` does not.
   - The list has no queue position either, so at these widths the queue order is nowhere on the Missions page.
   - This makes milestone 2's "Cards with the glyph before the title, and the corner fact" false at a size the mission names (120×40, and 140 in the Review focus). The prototype shows a fact on every card at 120.

**Chores:** none.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: every target passes. These counts match the report:

  | Target | Passed | Ignored |
  | --- | --- | --- |
  | cli unit | 509 | 0 |
  | cli integration | 885 | 1 |
  | model | 676 | 0 |
  | store | 385 | 0 |
  | doctests | 1 and 2 | 0 |

  The whole log is 198 kB. Apart from test lines, it holds one line, `warning: cannot write the session log …: File exists`, which comes from a test outside the view. No view test writes to the real stdout or stderr: `cargo test -p minifactory-cli --bin minifactory view::` gives 255 bytes on stdout and 0 on stderr for 127 tests.
- The cli integration binary (`deps/cli-fe9abf7242ad0562`) as uid 65534, run from `/tmp` with `setpriv --reuid=65534 --regid=65534 --clear-groups` and `HOME=/tmp/nobodyhome`: 885 passed, 1 ignored, 0 failed.
- `view::signal_tests`, five runs in a row: 5 of 5 passed each time, in 3.08, 2.92, 2.38, 2.23 and 2.15 s. The `view::` pty tests of the cli binary: 24 passed.
- The code commit `91b770e` with its adapted tests compiles alone (`cargo test --no-run` in a worktree with its own target directory: exit 0, five dead-code and unused-import warnings that `38b6534` removes).
- The new tests on the old code: `pages_tests.rs` and `shell_tests.rs` use `view::pages`, which does not exist at `f8fe40b`, so they cannot run there. In place of that, mutations of `38b6534` in a worktree:
  - `begin` ignores `read_only`: `read_only_binds_no_act_key_on_any_of_the_four_pages_…` fails.
  - `Held` placed in Draft: `every_mission_state_lands_in_its_column_…` and `the_missions_board_puts_each_mission_in_its_column_…` fail.
  - the card corner never drawn: only `a_session_card_in_the_running_column_…` fails, at 200 columns. No test covers a mission card's corner.
  - the minimum height not checked: `the_shell_draws_at_80_by_20_and_only_a_request_for_room_below` fails.

## The prototype against the view

I seeded a store from a scratch crate outside the repository, depending on the model and store crates by path. It holds one mission per state, two queued missions, sessions of every end (running, stale, waiting, exited 0, exited 1, timed out, interrupted, failed, lost), a blocking question, a non-blocking question, a proposed decision and a draft initiative. I ran `minifactory view` and `python3 docs/prototypes/view-shell.py --plain` side by side in tmux at 120×40 and 170×40, page by page.

**What matches:**
- the sidebar: `Minifactory` on row 1, the project on row 3, the entries with their glyphs, Inbox's count in the accent colour, `N running` and `N queued` at the bottom, the widths 22 and 28;
- the rounded frame, the rule joined to it on every page but Home, and the title bar with `Board  List  t`;
- the five and four board columns, with their heads, glyphs and counts;
- the state glyphs on cards and rows;
- the selection on a grey background;
- the Home cards `Needs you` and `Running now`;
- the help box;
- `Make the terminal at least 80x20.` at 79×20 and 80×19.

**What differs:**
- the corner (blocking finding 1);
- the others, listed as note 1. None of them makes a line of the mission false.
- Two differences are required by the decisions:
  - the Inbox row is one row with the reason (DEC-0060: "one row with the id, the title and its reason"), where the prototype uses two;
  - the list row reads glyph, id, title (DEC-0060 and milestone 2), where the prototype reads `···`, id, glyph.

## Checklist

S is `view/shell_tests.rs`, P is `view/pages_tests.rs` and A is `view/act_tests.rs`.

| Line | Covering test | Seen |
| --- | --- | --- |
| each `MissionState` in its column, own glyph | P `every_mission_state_lands_in_its_column_with_its_own_glyph`, `the_missions_board_puts_each_mission_in_its_column_…` | read, pass; also seen on screen with the seeded store |
| sessions in their columns | P `every_session_end_lands_in_its_column` (9 cases) | read, pass; on screen: Running 3 (running, running, stale), Waiting 1, Ended 1, Failed 5 |
| sidebar counts = `status` = `view --all` | P `the_sidebar_and_home_count_…`, `place_tests::status_view_and_view_all_give_the_same_four_counts_…` | pass. By hand on the seeded store, after one act: `status` gives running 1, queued 3, waiting 6; `view --all` gives 1 running, 6 waiting, 3 queued; the sidebar gives Inbox 6, 1 running, 3 queued |
| sidebar 22, 28, 32 and its first rows | S `the_sidebar_is_22_28_and_32_columns_wide_…` | read, pass; seen at 120 and 170 |
| 80×20 draws; 79×20 and 80×19 one line | S `the_shell_draws_at_80_by_20_…` | read, pass; seen in tmux |
| digits | S `digits_show_home_inbox_missions_and_sessions_…` | read, pass |
| `t`, title bar | S `the_title_bar_shows_board_and_list_…` | read, pass |
| running session card, corner = duration | S `a_session_card_in_the_running_column_…` (at 200 columns only) | pass. The session corner also shows at 120. The mission corner does not (finding 1) |
| state glyphs | S `rows_and_cards_show_the_prototypes_state_glyphs_…` | read, pass |
| answer line, digits | S `with_the_answer_line_open_…`, A `a_digit_fills_the_answer_…` | read, pass |
| each act, same confirmation, from Inbox and Missions in both layouts | A (adapted `goto`), S `the_mission_acts_work_from_missions_in_both_layouts_…` | pass. By hand: `v` on a draft from the Missions list, then `y`, gives `mission MIS-0001 ready …` and `status` agrees; `h`, `d` and Inbox `a`/`v`/`x` show the same lines as at `f8fe40b`. See note 2 |
| read-only | S `read_only_binds_no_act_key_on_any_of_the_four_pages_…` | read, pass, killed by the read-only mutation; seen in `view --all` |
| Inbox = `status`; draft initiative; non-blocking question | P `the_inbox_lists_what_status_lists_…`, S `a_draft_initiative_and_a_non_blocking_question_…`, A `a_draft_initiative_offers_no_key_…`, `tests.rs` | pass; on screen the Inbox holds the 7 rows `status` prints, in its order |
| refuses, restores, rereads | `signal_tests`, `screen_tests`, `tests/cli/view.rs` | pass, also as uid 65534 |
| `view --all` opens the shell read-only, `q` returns | `overview::screen_tests::enter_opens_the_project_read_only_…` | pass; seen in tmux |
| fmt, clippy, tests | above | yes |
| report maps lines | the report's table | yes |

## What I tried to break

- **Acts from every page (Review focus).** The `Kind` of an item on Missions comes from its state, and `h` from `snapshot.queued`. That queue is already filtered to the missions `place` puts under QUEUED, so `h` is bound exactly where the old QUEUED section bound it. A done mission with its merge to do keeps `h`, as before. The test that checks every key on every Inbox row and every Missions card (A `a_key_acts_only_on_the_item_kind_and_page_it_names`) passes. Held.
- **Read-only.** In `view --all`, opening the project gives the key line `read-only  ↑↓←→ move …`. `a`, `v`, `x`, `u`, `d` and `h` show no prompt, and `q` comes back to the overview. Held.
- **Columns for every state and every session end.** On the seeded store each mission and session is where DEC-0060's tables put it. Held.
- **Counts.** `status`, `view --all` and the sidebar agree, before and after an act. Held.
- **Edges.** At 79×20 and 80×19 only the one line is drawn. At 80×20 and 80×24 the shell draws. Held.
- **Corner facts.** At 120 and 140 columns they are missing (finding 1). At 160 and 170 they show.

## Process checks

- **Outside `touches` (coder's point 1).** Three files were changed outside `touches`:
  - `status.rs`: `Waiting::line` and its import put under `cfg(test)`;
  - `ui.rs`: `mark_span` deleted;
  - `tests/cli/view.rs`: the pty test waits for `Minifactory` instead of `QUEUED`.

  Each change is the smallest one possible, and the mission makes each one necessary. Replacing the four-section screen leaves the first two functions dead, which `clippy -D warnings` refuses, and it removes the word the pty test waited for. The `touches` were too narrow. CLAUDE.md says that needing a file outside them is a reason to stop, and the coder went on instead. This does not block, because no fix can be made inside `touches`: reverting the changes would fail the checklist's clippy line or the pty test. It is a note for the human (note 4).
- **Tests after code (coder's point 2).** The code and the adapted tests are in `91b770e`, and the new tests are in `38b6534`, after the code. The report says so. It cannot be undone, and it does not block. The new tests cannot run on `f8fe40b`, and the mutations above stand in for that check.
- **The coder's rulings (point 3), all accepted:**
  - List row as glyph, id, title: DEC-0060 says "the state glyph, then the id, then the title", and so does milestone 2.
  - `Minifactory` on row 1: the prototype puts it on row 1 (`put(win, 1, 4, "Minifactory")`), with the blank row and the project on rows 2 and 3.
  - The confirmation line over the full width: the old view also had its confirmation as a line of its own over the full width, and at 80 columns the command stays readable. At 120 columns the `hold` confirmation is still cut (`… [y] run, any other key canc`), as it was before the mission.
- **Changed existing tests.**
  - The tests of `Selection`, of the opening selection and of the right panel were deleted with those types, an accepted risk of the mission.
  - `goto`, the section loop, `waiting_count`, `place_tests` and the two `overview` tests changed their setup or the words they look for, and their expectations are the same.
  - One assertion is weaker: `a_draft_initiative_offers_no_key_…` went from `!contains("ready")` to `!contains("mission MIS-0005 ready")`. The `refs` equality after `v` then `y` still guards the store, so I see no loss.
  - One check is vacuous: in S `the_mission_acts_work_from_missions_…`, `let before = refs(&f); assert_eq!(refs(&f), before);` compares a value with itself (note 2).
- **Dependencies:** `Cargo.toml` and `Cargo.lock` are unchanged.
- **Code rules:** no unwrap or panic outside tests. The matches on `Page`, `Layout`, `MissionState`, `MissionColumn`, `SessionColumn`, `Action` and `Kind` are exhaustive. One wildcard remains: `(kind, c)` in `begin`, which was there before.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0100 review 1, note 1"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "38b6534"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The shell differs from `docs/prototypes/view-shell.py --plain` in smaller ways, seen side by side in tmux at 120×40 and 170×40 on a seeded store.
- Home: the counts line and the cards are at the top, where the prototype centres them vertically. The `Needs you` card's right column is the status reason cut at 18 cells (`open · waits for …`), where the prototype shows a short fact (`MIS-0008`, `proposed`, `draft to validate`, `held: …`). `Running now` lists stale sessions with the running glyph. Durations read `57s` and `3h00m`, where the prototype reads `0:43`.
- Every titled box starts `╭ Title`, where the prototype starts `╭─ Title`.
- The page title sits two cells left of the rows, where the prototype aligns it with them. No blank row separates the rule from the first row or the column heads.
- Mission cards: no `◆` beside the id of a mission that waits on the human. The foot has no `done/total` milestones. A done card has an empty third row, where the prototype shows `merged 2h ago`. The default column is Draft, where the prototype's is In progress.
- Rows: the pills have no grey background. The needs pill says `needs you`, where the prototype names the question. A done row shows its age, where the prototype shows its head. Session rows use `·` before the host, where the prototype uses `⌂`.
- A Waiting session card shows the mission's title, where the prototype shows what the session waits on (`on QST-0002`).
- Key line: the hints are two spaces apart, where the prototype puts three, and they are in another order.
None of these makes a line of MIS-0100 false.

A later view mission, or MIS-0101 to MIS-0105 when they touch `draw.rs`, aligns these with the prototype. Small, one at a time.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0100 review 1, note 2"
file = "crates/minifactory-cli/src/view/shell_tests.rs"
commit = "38b6534"
kind = "defect"
actor = "maintainer"
evidence = "read only"
disposition = "none"
+++

In `the_mission_acts_work_from_missions_in_both_layouts_with_the_line_of_the_command`, `let before = refs(&f); assert_eq!(refs(&f), before);` compares the refs with themselves right after the confirmation was drawn. It cannot fail, so the test does not prove that showing the confirmation writes nothing from Missions. Read only; the act tests of `act_tests.rs` check this from Inbox.

Cheap: take `before` before `play(&f, go.clone())`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0100 review 1, note 3"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "38b6534"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

At 80 columns a Missions board card is ten cells wide, with six cells of text. The id is cut, titles keep about four characters, and no corner fact fits. The board is barely readable, and the list is the usable layout at that width. MIS-0100 checks only that the shell draws at 80×24.

A later mission could open Missions as a list below some width, or narrow the board to fewer columns. A design choice for a human.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0100 review 1, note 4"
file = "crates/minifactory-cli/src/status.rs"
commit = "91b770e"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

MIS-0100 changed three files outside its `touches`: `status.rs` (`Waiting::line` under `cfg(test)`), `ui.rs` (`mark_span` deleted) and `tests/cli/view.rs` (the pty test waits for `Minifactory`). Each change was forced by the mission: dead code under `clippy -D warnings`, and a word the new screen no longer draws. CLAUDE.md says to stop in that case. The coder went on and reported it. The touches of a mission that replaces a screen should name the callers of its old code.

The human ratifies the three changes, or not. The authoring skill could check the callers of removed code when it writes `touches`.
```

## Notebook upkeep

- **NB-0151** (`view/draw.rs`, the opened project's key line says `q quit`): still open. Opened from `view --all`, the shell's key line ends `q quit` while `q` goes back.
- **NB-0226** (`view/model.rs`, waiting missions told apart by the `MIS-` prefix): still open. `pages::inbox` uses the same prefix test for `mission`.
