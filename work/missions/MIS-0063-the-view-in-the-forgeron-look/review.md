# Review, MIS-0063

- Reviewed head: `62a5dda` (base `cf222b4`, 10 code and test commits, then report and notes).
- Verdict: **valid**.
- Blocking findings: none. Chores: none.

## Commands (at `62a5dda`)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: unit 397 passed; CLI 590 passed, 1 ignored; model 283 passed; store 277 passed; the rest passed. The signal test that failed once for the coder did not fail here.
- `cargo test -p minifactory-cli --bins -- --nocapture`: no escape sequence on the runner's stdout or stderr. The new tests draw on ratatui's `TestBackend` and add no `print!`, `stdout()`, `stderr()` or `CrosstermBackend`.

## Checklist

| Line | Covering test | Result |
|---|---|---|
| What `view` shows and its keys are unchanged, except milestone 4 | the existing `act_tests`, `screen_tests`, `tests/cli/view.rs` pty tests, plus my own pty runs below | holds (one note: first selection) |
| fmt, clippy, tests | commands above | pass |
| `report.md` | present | ok |
| M1 marks, words, colours; exhaustive match | `ui::tests::every_state_of_every_enum_has_its_mark`; `view::tests::rows_carry_*`; `layout_tests::colour_is_on_the_states_only_*` | the `_` arms left in `ui.rs` match strings (check results, entity kinds), not state enums |
| M2 layout | `view/layout_tests.rs` at 80×24 and 120×40 | matches the description; my pty runs agree |
| M3 `view --all` | `overview::screen_tests`, `overview::model_tests` | ok |
| M4 orphan | `view::tests::a_running_mission_*`, `layout_tests::a_mission_that_stopped_mid_way_*` | covered by tests; I could not make an orphan through the CLI with a stand-in, so I did not see it on a terminal |
| M5 guide | text | updated, two rows |

Process: tests came before code in each milestone (`7b9244a`→`1d06af2`, `7934f7e`→`ab829f3`, `b937e5d`→`f33a104`, `deafaf0`→`d5f0d0d`). Every touched file is inside `touches`. No `Cargo.toml` or lockfile change. Assertions changed only where the old look's words changed (`Waiting on you (n)` to `NEEDS YOU · n`, `>` to the reverse-video row); none was loosened.

## Pseudo-terminal runs

Scratch repository with three ready missions and a stand-in coder session on MIS-0001 that prints 40 lines of 150 characters then sleeps. Run on tmux panes, a real pty, at 80×24 and 120×40 (`script` was not needed).

- Layout at 80×24: top line, square-corner panels, `NEEDS YOU · 0`, `RUNNING · 1`, `QUEUED · 3`, `DONE · 0`; right panel with state line, `MILESTONES 0/2`, `SESSIONS`, `LIVE · SES-0001 CODER`, 7 log rows, each cut to the panel width and one row each. The footer is `↑↓ move  Tab section  ⏎ open  Esc back  r read now  q quit`, with `h hold` in front when the selected item takes it. No `l`, `/`, `?`.
- Keys: Down, Tab, Enter (detail), Esc (back), q (leaves; alternate screen restored). Enter on nothing selected does nothing.
- Selection is in reverse video with colour and with `NO_COLOR=1`. With `NO_COLOR=1` no colour escape reaches the pty; with colour there are some. `TERM=dumb` draws the same layout, uncoloured.
- Against the base binary (built at `cf222b4`, same scratch repository): the keys and the footer words are the same; the detail screen (Enter) is the same, as the report says.
- `view --all` (two projects, one unreadable): marks, `◆ 0 waiting`, `✗ unreadable`, the first line in reverse video, footer `↑↓ move  ⏎ open  r read now  q quit  Ctrl-C quit (asks first)`.

## The coder's points

1. **Running mission with a live session listed under RUNNING and QUEUED.** Real, and visible on the first screen (`RUNNING · 1` and `QUEUED · 3` with MIS-0001 in both). But it is **not new**: the base binary shows the same thing (`Running (1)` with SES-0001, `Queued (3)` with MIS-0001) in the same repository. The queue is read from `orchestrate`'s queue unchanged. The checklist says what `view` shows does not change except milestone 4, so removing it here would break that line. Note, not a block. The fix is cheap (drop from `queued` the missions that have a live session, as the orphans already are), but it is a decision about what the queue means, for the human.
2. **`waiting` of a `view --all` line leaves out missions that ended mid-way.** Confirmed in the code (`overview/model.rs`, `waiting: snapshot.waiting.len()`); the view's `need you` count includes them. The two screens can disagree for one project. Not a line of the mission: `view --all` showed the old count before, and the same number is in the plain and JSON forms, which this mission does not change. Note.
3. **Milestone states under way keep the idle mark.** Consistent with milestone 1 ("the ones MIS-0062 made") and with the MIS-0062 tests. Accepted as ruled; a note only because a human may find an idle mark on a milestone in progress odd.
4. **Old tests changed only for the words of the old look.** Checked in the diff: no assertion removed without an equivalent; the `>` checks became exactly-one reverse row.

One more difference I found: **at start, with nothing under NEEDS YOU, nothing is selected and the right panel is empty** until the first Down (the first section is NEEDS YOU, which is empty in the common case of an agent at work). The base started on RUNNING. It follows from milestone 2's section order (`Selection::first` is the first section, and `contract.md` R4 says "the first section that has a row", which the code does not do). Not blocking: no data is wrong, the keys are the same, and the order comes from the mission. A note with a cheap fix (start on the first section that has a row).

## Notebook candidates

- `crates/minifactory-cli/src/view/model.rs` (kind: defect, pre-existing): a mission with a live session is listed under RUNNING and under QUEUED, and the top-line `queued` count includes it. Seen on a pty. Cheap fix: remove from `queued` the missions that have a live session. Decision for the human: changes what the queue shows.
- `crates/minifactory-cli/src/overview/model.rs` (kind: question): `waiting` of a project line does not count missions that ended mid-way, so `view --all` and that project's view can disagree; the plain and JSON forms carry it.
- `crates/minifactory-cli/src/view/model.rs` (kind: question): `Selection::first` is NEEDS YOU even when it has no row, so the view opens with nothing selected and an empty right panel; `contract.md` R4 says the first section that has a row. Cheap fix.
- `crates/minifactory-cli/tests/cli/orchestrate_queue.rs` (kind: flake, from the report): the signal test failed once under load. Passed in my full run.

## Notebook upkeep

NB-0185: the orphan is now under NEEDS YOU (`d5f0d0d`), proposed `fixed`. NB-0190: long log lines are cut to one row (`ab829f3`), proposed `fixed`. NB-0200: `ui::mark` matches the state enums without `_` (`1d06af2`), proposed `fixed`.
