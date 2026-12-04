# Review of MIS-0102

Reviewed head: `a18b38a`, on base `0662d00`. Lane `light`.

**Verdict: valid.**

**Blocking findings:** none.

**Chores:** none.

The one checklist line that cannot hold in every case, "a cleaned drive's History still lists its saves", is a question for the human, not a block: after `drive clean` the saves no longer exist anywhere (DEC-0014), so no code inside `touches` can list them. See "The coder's four points" and note 1.

## The coder's four points

1. **Edit outside `touches`.** `crates/minifactory-cli/src/overview/screen_tests.rs`, test `a_detail_opened_in_a_project_that_is_not_the_process_directory_shows_that_pro…`. Confirmed. It is the only file outside `touches` in `git diff --stat 0662d00 a18b38a` (besides the mission's own folder). The test asserted the text of the old detail screen, which milestone 1 removes, so the workspace tests cannot pass without the edit. The new assertions still check what the test is about: the ticket's title and every milestone id of `board`, read from that project's store while the process is in another repository. Not blocking: the omission is the mission's, and no fix is left to ask for. Note 2.
2. **Cleaned drive.** Confirmed. `Store::drive_history` walks the content ref (`crates/minifactory-store/src/drive.rs:713`); saves are recorded nowhere else: the `Drive` snapshot holds no save, `DriveEvent` has only `Cleaned` and `CapsChanged`, and sessions record no drive head. DEC-0014 deletes the content ref when the drive is cleaned: "Its content is gone for good." So the line holds only while a clone still holds the content ref of a drive another clone cleaned, which `a_cleaned_drive_says_it_was_cleaned_and_its_history_still_lists_its_saves` tests. After `drive clean`, the ticket says it was cleaned and "No save is kept: …" (`a_drive_cleaned_with_drive_clean_says_so_and_has_no_save_left_to_list`). The code does the only thing an accepted decision allows. Making the saves outlive a clean would need a new decision. Not blocking. Note 1 asks the human to say which reading the line meant.
3. **Old tests changed because `App.detail` became `App.tickets`.** Read in the diff against `0662d00`. No assertion was weakened beyond what DEC-0060 removes:
   - `view::tests::the_screen_opens_and_refreshes_a_detail_from_its_own_repository`: the question's id; a milestone's ticket (still `show` text) equal to `show`; the mission ticket's milestones equal to those of `board_in`, before and after a refresh, from another directory. The "read from the snapshot's repository" property is still asserted.
   - `shell_tests::enter_opens_the_detail_inside_the_frame_…`: it lost the lines of `show` and `minifactory answer QST-0001`, which were the detail's text and its list of commands. DEC-0060 removes that list. It gained the page's frame and the sidebar mark behind the card.
   - `ledger_draw_tests::enter_opens_the_detail_…` and `act_tests::act_keys_work_from_the_detail_…`: same assertions on `tickets`, plus the id on the rendered screen.
4. **Flaky test.** `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` failed in my workspace run too, and passed alone in 1.65 s. `checks.rs` and `tests/cli/` are not in the mission's diff. This is NB-0304, not this mission.

## Commands (at `a18b38a`, `CARGO_TARGET_DIR` of my own)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, no warning.
- `cargo test --workspace --no-fail-fast`: cli unit 588 passed; cli integration 928 passed, 1 failed (NB-0304 above), 1 ignored; model 677 passed; store 401 passed; doctests 1 and 2 passed.
- `cargo test -p minifactory-cli --test cli checks::an_interrupt_just_after`: 1 passed.
- `git diff --quiet 0662d00 a18b38a -- crates/minifactory-cli/tests crates/minifactory-cli/src/drive.rs`: no change. `read.rs` and `logs.rs` only gain functions (`events_in`, `note_view_in`, `NoteView`, `EventLine`, `logs::shown`); none of their tests changed.

## Checklist

| Line | Covering test (`view/ticket_tests.rs` unless said) | Result |
| --- | --- | --- |
| Enter on each of the seven kinds opens its ticket, title and glyph on the first lines | `enter_opens_the_ticket_of_each_kind_with_its_glyph_and_title_on_the_first_lines` (12 rows, asserts `kind`, one ticket, `glyph title` and id in the card's first 7 rows), `every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24` | covered. Seen in tmux for a drive and a mission |
| Frame at column 4 row 1 at 170×40, column 1 row 0 at 80×24 | `ticket_draw_tests::the_card_is_inset_by_four_and_one_above_100_columns_and_by_one_and_zero_below` | covered. Seen in tmux at both sizes |
| Behind the ticket only the faint colour | `ticket_draw_tests::outside_the_card_only_the_faint_colour_is_used` (every cell outside the card, fg, bg and modifiers) | covered |
| Tab and Shift-Tab wrap on a mission ticket | `tab_and_shift_tab_wrap_on_a_mission_ticket` (six presses each way) | covered. Seen: Shift-Tab from Live four times lands on Drive |
| Activity: the events of `log MIS-ID`, newest first | `the_activity_tab_lists_the_events_of_log_newest_first` (each `event` line of `read::log`, in reverse, matched in order on the screen, three missions) | covered |
| Enter on a session in Sessions; Esc to the mission, Esc to the page | `enter_on_a_session_of_the_sessions_tab_opens_its_ticket_and_esc_goes_back_twice` | covered |
| Live shows lines appended after the ticket opened | `the_live_tab_follows_the_log_of_a_running_session` | covered. Seen: a line appended to `SES-0001.log` with the ticket open appears without a key |
| Drive `a/b/c.txt` and `d.txt` | `the_checklists_drive_with_a_b_c_and_d_shows_a_closed_first_then_b_then_the_text_of_c`, `the_drive_tree_shows_folders_first_…` | covered. Seen at 80×24: `▸ a/` first, Enter shows `▸ b/`, Enter on `c.txt` its two numbered lines, Esc the tree, Esc the Drives page |
| Cleaned drive says so, History lists its saves | `a_cleaned_drive_says_it_was_cleaned_and_its_history_still_lists_its_saves`, `a_drive_cleaned_with_drive_clean_says_so_and_has_no_save_left_to_list` | covered where the store still has the saves; see point 2 and note 1 |
| Two open questions: `a` answers the older | `a_on_a_mission_ticket_answers_its_oldest_open_question` (the older has the higher id; only it is answered) | covered. Seen: `a` on MIS-0001 opens `answer QST-0002 …` |
| `v` on a draft mission's ticket, `a` on an open question's: same lines and records as from the pages | `acts_from_a_ticket_write_what_the_pages_write` (all eight acts, twin stores) | covered |
| `--read-only`: `a v x u d h` write nothing from any ticket | `read_only_binds_no_act_key_on_any_ticket` (12 tickets over the seven kinds, a control without read-only, refs compared) | covered |
| `log`, `logs`, `drive` unchanged, their tests unmodified | the diff check above and the full run | holds |
| fmt, clippy, tests, code rules | Commands above | holds |
| The report maps each line | `report.md` | present |

## What I tried to break

- **Milestone 1 at 80×24 and 170×40** in tmux, on a store seeded from the coder's `ledger()` fixture plus `nested_drive`, a mission drive and an empty drive (copied to disk by a throwaway test, reverted, not committed). The card's corner is at column 1 row 0, then column 4 row 1; the properties card's text column is aligned; nothing overflows the card.
- **Drive tree and Esc order**: nested folders, then a file, then Esc twice. Holds. The repository had no `.minifactory/` folder afterwards: the view restored nothing (the mission's stop condition).
- **Live tab**: lines appended while it is open show on the next automatic reading, in order.
- **Wildcards**: `ticket.rs` matches `(Kind, &str)` with `_` in `picks` and `drive_body`; a new kind gets no selection and no drive, the safe answer. `app.rs` `begin` keeps its `_ => None`. No `unwrap`, `panic!` or `let _ =` in non-test code of the diff.

## Process checks

- Tests before code in each milestone: `c6784f9` before `0ba7e37`, `d5a9d40` before `0df7720`, `386c8ef` before `43d9fb1`. The report names the tests that passed before their code, and why.
- Files: all inside `touches` except `overview/screen_tests.rs` (point 1). No dependency added (no `Cargo.toml` or `Cargo.lock` change).
- Guide: the `view` row of `docs/getting-started.md` names tickets, their tabs, Tab and Shift-Tab, and Esc.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0102 review 1, note 1"
file = "crates/minifactory-cli/src/view/ticket.rs"
commit = "a18b38a"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

MIS-0102's checklist line "A cleaned drive's ticket says it is cleaned, and its History still lists its saves" holds only while a clone still holds the content ref of a drive cleaned elsewhere. After `drive clean`, DEC-0014 deletes the content ref, and saves are recorded nowhere else, so the History tab says "No save is kept" (`a_drive_cleaned_with_drive_clean_says_so_and_has_no_save_left_to_list`). The human decides whether the line meant the case that is tested, or whether saves must outlive a clean.

If saves must outlive a clean: a decision that keeps a save list (commit, role, moment, message) in the drive entity before the content ref is deleted, then a small change to `drive_history`'s callers. Medium.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0102 review 1, note 2"
file = "crates/minifactory-cli/src/overview/screen_tests.rs"
commit = "a18b38a"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

MIS-0102 removed the view's detail screen but its `touches` left out `overview/screen_tests.rs`, whose test `a_detail_opened_in_a_project_…` asserted that screen's text. The coder had to edit it to keep the workspace green. The new assertions keep the test's subject. Same pattern as NB-0300 for MIS-0100: a mission that removes a screen should list the tests of the screens that open it.

Nothing to fix in code; an author's check when writing `touches`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0102 review 1, note 3 (reported by the coder)"
file = "crates/minifactory-cli/src/read.rs"
commit = "a18b38a"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`read::note_view_in` repeats, per note type, the list of properties `notes.rs` keeps private in `Entry` (priority, effort, severity, evidence, actor, level). A property added to a type in one place can be missed in the other, and the ticket would not show it.

A later mission with `notes.rs` in its touches exposes the per-type property list once and has both call it. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0102 review 1, note 4 (reported by the coder)"
file = "crates/minifactory-cli/src/view/ticket_tests.rs"
commit = "a18b38a"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The cli unit tests took 346 s in my workspace run; the view's ticket tests are a large part of it, and `acts_from_a_ticket_write_what_the_pages_write` builds 16 stores. Slow suites push agents to filter tests and miss failures.

A later mission shares one store per act between page and ticket runs, or snapshots a seeded store once and copies it. Small.
```

## Notebook upkeep

Open notes on files this mission touched: NB-0151 and NB-0300 (`view/draw.rs`), NB-0165 and NB-0197 (`read.rs`), NB-0189 (`logs.rs`), NB-0226 (`view/model.rs`), NB-0253 (`drive.rs`), NB-0302 (`view.rs`). This mission changes none of their behaviour: each stays `open`. NB-0151 was confirmed fixed in MIS-0101's review and could be closed there, not here.
