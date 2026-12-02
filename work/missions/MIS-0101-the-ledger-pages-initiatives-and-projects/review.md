# Review of MIS-0101

Reviewed head: `933e05e`, on base `e02dc1c`. Lane `light`.

**Verdict: not valid.** The fix is in `fix-brief-1.md`.

**Blocking findings**

1. At 80×20, the sidebar's `N running` and `N queued` are gone (`view/draw.rs`).
   - Breaks DEC-0060, a decision the mission lists: "The bottom shows `N running` and `N queued`" and "The terminal must be at least 80×20".
   - Reproduced: `minifactory view` in tmux at 80×20 on a seeded store. The sidebar ends at `◆ Questions 3`, one row above the frame's bottom, with no counter. At 80×24 both show.
   - The prototype at 80×20 keeps both counters and gives up its last entry instead.
   - The coder reported this (point 2) and wrote a test that asserts the absence. Both counters are required by the decision at the one size the decision names as the minimum, and the layout can spare two rows by dropping blank rows.

**Chores:** none.

## The coder's three points

1. **MIS-0100 tests changed.** Judged: no assertion weakened. I read the diff against `e02dc1c`.
   - `shell_tests::digits_show_*`: `3 6 7 8 9` moved from "do nothing" to "show their page", with the page asserted for each; `0` still does nothing. This follows from milestone 2.
   - The sidebar test: the "not yet" list became a "now present" list with the same words, and `Settings` stays absent. The counts assertions are unchanged.
   - The `tab_moves_*` test gains one `Down` and one assertion for Initiatives.
   - The key line `1 2 4 5 pages` became `1-9 pages`. `0` is not bound yet (MIS-0104), so `1-9` is the true range.
   - `pages_tests`: the expected list gains the new entries and their counts, computed from the snapshot.
   - The `overview` screen tests only gain tests.
2. **Counters at 80×20.** Confirmed and blocking (finding 1).
3. **NB-0150 and NB-0151 fixed.** Confirmed.
   - NB-0150: `view_all_answers_ctrl_c_*` and `view_all_stays_after_*` in `tests/cli/view.rs`. I also ran `view --all` in tmux: Ctrl-C shows "Quit minifactory view --all? Ctrl-C again or y to quit, any other key to stay.", a second Ctrl-C exits with `EXIT=0`.
   - NB-0151: an opened project of `view --all` has no selector, and the key line reads `read-only … q back`. `q` returns to the overview.

## Commands

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli unit 547 passed, cli integration 929 passed and 1 ignored, model 677 passed, 0 failed. store 401 passed, doctests 1 and 2 passed, 0 failed. Every target passes.
- The cli test binary as uid 65534: run from `/tmp` with `setpriv --reuid=65534 --regid=65534 --clear-groups` and `HOME=/tmp/nobodyhome`. Filter `view::`: 26 passed. Whole binary: I stopped waiting at 512 of 930 tests; one failure so far, `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` (`tests/cli/checks.rs:435`, a timing test of 20 rounds of a SIGINT race). It passed alone as uid 65534 and failed once with the `checks::` filter; it passes as root in the full run. `checks.rs` is not in this mission's diff (NB-0304).
- Output: no test added by the mission calls `println!`, `eprintln!`, `print!` or `dbg!`. The pty tests write to a pseudo-terminal drained by a thread, not to the runner's streams.
- Order of commits: tests before code in each milestone (`28ffbc8` before `4dc5168`; `11176ae` before `a33b934` and `9619612`; `d1bf803` before `e1fe162` and `288c13e`). Every changed file is inside `touches` (plus the mission's own folder). No dependency was added.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Decisions in four states, glyph, state, count | `ledger_tests::a_decision_row_*`, `ledger_draw_tests::decisions_in_all_four_states_*` | covered. Seen in tmux: five rows in the four states, count 5, glyphs in the prototype's colours (proposed accent, accepted green, superseded faint, rejected red) |
| Questions open and answered, blocking or not, pill, open count | `ledger_tests::a_question_row_*`, `the_sidebar_counts_*`, `ledger_draw_tests::questions_open_and_answered_*` | covered. Seen: `blocking` pill on QST-0001, 0002 and 0003 only; sidebar 3 open of 5 |
| Notes of six types, open and closed | `ledger_tests::a_note_row_*`, `ledger_draw_tests::notebooks_*` | covered. Seen: 13 rows, type and status; sidebar 7 (not closed) |
| Drives of each scope, active and cleaned | `ledger_tests::a_drive_row_*`, `ledger_draw_tests::drives_*` | covered. Seen: 7 drives, scope and state |
| Initiative with 2 of 4 done: half bar and `2/4` | `ledger_draw_tests::initiatives_are_listed_*` | covered. Seen: `▮▮▮▮▮▯▯▯▯▯ 2/4` |
| Keys 3, 6, 7, 8, 9 | `ledger_draw_tests::keys_3_6_7_8_and_9_*`, `shell_tests::digits_show_the_pages_*` | covered. Seen in tmux |
| `v` `x` on a proposed decision, `a` on an open question: same confirmation lines, same records | `ledger_draw_tests::v_and_x_*`, `a_on_an_open_question_*` | covered. Seen: `v` on DEC-0001 shows `minifactory decision accept DEC-0001  [y] run, any other key cancels`, `y` accepts it and the count drops; `a` on QST-0004 shows `answer QST-0004: _ …`, then the confirmation, and the answer is stored. |
| Selector opens a second project's missions | `selector_tests::choosing_another_project_*` | covered. Seen: projects.toml with two entries, `other` opens with its missions and the key line `other  read-only` |
| No act key writes there | same | covered. Seen: `a v x u d h y` on Inbox, Missions, Decisions, Questions, Initiatives and on two tickets; the refs of both repositories are byte-identical before and after |
| Back to the starting repository restores acts | `selector_tests::coming_back_*` | covered. Seen: `v` on a draft mission shows `minifactory mission ready MIS-0005 [y] …` again |
| No `projects.toml` | `selector_tests::without_a_projects_file_*` | covered. Seen: the starting repository, then one line `no projects.toml: create <path> to list other projects` (NB-0303) |
| `view --all` opened project: no selector, `q back` | `selector_tests::a_project_of_view_all_*` | covered. Seen: no chevron on the sidebar's project, key line ending `q back` |
| Ctrl-C of `view --all` through a pty | `tests/cli/view.rs` two tests | covered, and seen by hand in tmux |
| Unreadable entry | `selector_tests::an_unreadable_entry_*` | covered. Seen: `bad  unreadable: cannot open the git repository: …`; Enter shows the error on the status line and opens nothing |
| MIS-0100's tests unmodified but for sidebar lines | diff above | holds |
| fmt, clippy, tests | above | see Commands |
| Report maps each line | `report.md` | present |

## What I tried to break

- A `projects.toml` that is not TOML: the list shows the starting repository and one line starting `cannot use <path>/…`. At 120 columns with a long path the reason is cut off (NB-0303).
- Opening the unreadable project, then another one: the second opens, the first leaves nothing behind.
- The act keys on a project opened from the selector, from rows and from tickets: nothing is written (table above).
- `view --all`, `Enter` on a project, `Tab`, `Up` four times: no selector appears.

## The prototype against the view

I ran `python3 docs/prototypes/view-shell.py --plain` and `minifactory view` side by side in tmux at 120×40 and 170×40, on a store seeded from the coder's own `ledger()` fixture (copied to disk by a throwaway test, not committed): four initiatives (one per status, one with 2 of 4 missions done), seven drives (four scopes, active and cleaned), thirteen notes, five decisions in the four states, five questions (blocking and not, open and answered), missions of every state.

**What matches:** the sidebar (project, Workshop with Initiatives, the Ledger section and its four entries in DEC-0060's order, counts on the right, `N running` and `N queued` at 24 rows and above), the frame and title bar, the digits, the Linear row form (glyph, id, title, pills right, age at the far right), the glyph colours of decisions and initiatives, the ten-cell bar and `done/total`, and the `blocking` pill.

**What the decisions require, not a difference:** the row reads glyph, id, title where the prototype reads `···`, id, glyph (DEC-0060); the rows are listed newest first (mission); there is no view-tab row and no `[ ] view  n new …` header (saved views are MIS-0103, DEC-0061).

**What differs and no decision requires** (none of them makes a mission line false, so they are notes, see NB-0301):
- Initiatives: no `N running` and no `N need you` pills, no age.
- Questions: an answered question shows `✓ answered`, where the prototype shows the answer's text; an open one shows `open`, where the prototype shows `waits on you`; the asking role (`▸ coder`) is absent; the mission pill has no state glyph.
- Drives: a cleaned drive keeps its glyph and shows the `cleaned` pill, where the prototype writes `(cleaned)` after the name in a faint glyph; the prototype also shows the writers, the file count, the size and the head (the mission names id, name, scope, state and last save).
- Decisions: no `architecture` kind pill.
- Notebooks: the prototype shows the kind and state; the view shows type, status and scope (DEC-0060 asks for the type's prefix and the status in words).

## Process checks

- The branch is not moving. The report does not start with `Blocked:`.
- No existing assertion weakened (see the coder's point 1).
- Leaked processes: during my own tmux runs a `minifactory view` whose terminal was closed kept running at 30 to 60 % CPU, reading `read(0, "", 1024) = 0` in a loop (NB-0302). It is not in this mission's diff.

## Notebook candidates

```markdown
+++
id = "NB-0301"
status = "open"
source = "MIS-0101 review 1, differences from the prototype"
file = "crates/minifactory-cli/src/view/ledger.rs"
commit = "933e05e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Side by side with the prototype at 120 and 170 columns, the Initiatives, Questions, Drives and Decisions rows show fewer facts than the prototype, and the mission's milestone 1 names fewer fields than DEC-0060 allows ("the prototype is the authority on everything the view shows"). Initiatives lack the `N running` and `N need you` pills and the age. Questions show `open` and `answered` where the prototype shows `waits on you` and the answer's text, and lack the asking role. A cleaned drive reads `(cleaned)` in the prototype. Decisions lack the kind pill. None makes a line of MIS-0101 false.

A later mission, with MIS-0102's tickets or alone, adds them row by row; small each. The human decides which of them DEC-0060's authority clause requires.
```

```markdown
+++
id = "NB-0302"
status = "open"
source = "MIS-0101 review 1, tmux runs"
file = "crates/minifactory-cli/src/view.rs"
commit = "933e05e"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

When the terminal of `minifactory view` goes away without the process receiving SIGHUP (here `tmux kill-session`), the view stays alive, reads `read(0, "", 1024) = 0` in a loop and takes 30 to 60 % of a CPU. Ten such processes loaded the machine to a load average of 14 and slowed the test run to a crawl until I killed them. The input path is not in this mission's diff.

A later mission makes `Keys` treat a zero-byte read of the terminal as a hang-up and end the view with the code of SIGHUP; small. Pre-existing.
```

```markdown
+++
id = "NB-0303"
status = "open"
source = "MIS-0101 review 1, selector line"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "933e05e"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The selector's one line about `projects.toml` (missing or invalid) is cut with `…` at the box's width. With a long configuration path at 120 columns, `no projects.toml: create <path>` loses the file's name, and `cannot use <path>/…` loses the reason. The mission asks for "one line naming the file's path". Normal home directories are shorter, so this shows with deep paths only.

A later mission cuts the middle of the path instead of the end, or wraps the line to two rows; small.
```

```markdown
+++
id = "NB-0304"
status = "open"
source = "MIS-0101 review 1, unprivileged run"
file = "crates/minifactory-cli/tests/cli/checks.rs"
commit = "933e05e"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` races a SIGINT against the end of a check over several rounds. As uid 65534 it failed in two of three runs (once in the whole binary, once with the `checks::` filter, on a loaded machine) and passed alone. It is not in MIS-0101's diff. It may be a flake that depends on load and not on privilege.

A later mission reruns it ten times as root and as uid 65534 to see which, then widens the window or the deadline; small.
```

## Notebook upkeep

- NB-0150 (the overview wiring has no pty test): propose `fixed`, by `d1bf803`.
- NB-0151 (an opened project's footer says `q quit`): propose `fixed`, by `288c13e` (the context's `back`, with its tests in `d1bf803`).
- NB-0300 (MIS-0100 leftovers): still open. The 80-column board remark is untouched by this mission.
