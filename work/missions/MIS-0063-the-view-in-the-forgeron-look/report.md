Complete: 4 of 4 checklist lines covered, milestones 1 to 5 done; format, lint and tests pass on the final commit (see commands).

## What was built

1. **One vocabulary.** `ui::mark` now finds the state word in the state enums (`MissionState`, `SessionState`, `QuestionState`, `DecisionStatus`, `MilestoneState`, `FixState`), each matched without `_` by `of_mission`, `of_session`, `of_question`, `of_decision`, `of_milestone`, `of_fix` (NB-0200). New shared helpers `ui::style`, `ui::dim`, `ui::mark_span`, `ui::hints` give both screens the same colours; colour is the reader's (`form::reader`, so `NO_COLOR` and `TERM=dumb`), and `draw_with(frame, app, colour)` takes it explicitly for tests. `view::model::Item` carries `label`, `title`, `state`, `right`, `mission`.
2. **The layout.** `view/draw.rs` draws a top line (project and branch left, counts right), a left panel (`NEEDS YOU`, `RUNNING`, `QUEUED`, `DONE`, with counts; mark, identifier, title, right column; selection in reverse video, `◆` in reverse video), a right panel built by `model::panel` (state line, `MILESTONES n/m`, `SESSIONS`, `LIVE`), plain square-corner borders, and a footer made of the keys the view has. `Section::ALL` is now Waiting, Running, Queued, Done.
3. **`view --all`.** `overview::model::Line::cells` gives the pieces of a line with their tones; `overview/screen.rs` draws them with the same marks and colours, the selected line in reverse video, the footer in the same style.
4. **A mission without a session.** `Snapshot::orphans`: missions in `running` with no running or stale session and no open question. They are listed under NEEDS YOU as `<role> ended mid-way` with `minifactory run <id>` (in the panel), and removed from the queue.
5. **Guide.** The two `view` rows of `docs/getting-started.md`.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
|---|---|---|---|
| What `view` shows and its keys are unchanged, except milestone 4; DEC-0028's acts go through the commands | the whole existing `view::act_tests`, `draw_tests`, `screen_tests`, `signal_tests` and `tests/cli/view.rs` | every act key, read-only, strays, signals, detail | all pass; only the words of the old look were changed in them (see "Commits that changed tests") |
| `cargo fmt`, clippy, test | final commands | | below |
| `report.md` | this file | | |
| Milestone 1 | `ui::tests::every_state_of_every_enum_has_its_mark`; `view::tests::rows_carry_what_the_left_panel_draws_in_every_section`; `layout_tests::colour_is_on_the_states_only_and_only_when_the_flag_is_on` | each state of the 6 enums; the 4 sections; colour on and off | pass; the row test failed before the code (empty fields); the ui test passes before and after: it guards the preserved marks |
| Milestone 2 | `view/layout_tests.rs`: top line, left panel, selection, `◆`, right panel, long log line, square corners, footer, waiting panel | 80×24 and 120×40; each section; mission and non-mission items; log of 400-character lines (NB-0190: cut, one row each) | 9 of 10 failed before the code; the selection test passes before (the old list was already reversed), kept as a guard |
| Milestone 3 | `overview::screen_tests` (marks and colours, reverse selection, footer), `overview::model_tests` (cells) | readable, unreadable, strays, wrap | 5 failed before the code |
| Milestone 4 | `view::tests::a_running_mission_*`, `a_mission_that_waits_on_its_open_question_*`, `layout_tests::a_mission_that_stopped_mid_way_*` | no session, ended session, fixer round, live session, stale session, open question, other states | 3 failed before the code; the live, stale and question tests pass before and guard what must not move |
| Milestone 5 | none (text) | | `docs/getting-started.md` |

## Commands on the final commit (`2734c15`)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: unit 397 passed; CLI 590 passed, 1 ignored (second run). In the first full run `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` failed once under load; it passed alone and on the rerun, and the mission touches nothing it runs.

## Commits that changed tests

All changes are to words of the old screen, never to a weaker assertion:
- `view/act_tests.rs`: the section count is read from `NEEDS YOU · n` instead of `Waiting on you (n)`.
- `view/screen_tests.rs`: section names and order follow the prototype; the `>` marker became a check of the row in reverse video (`selected_line`, exactly one row); the first selection is the first section (Waiting), so the question test no longer presses Tab first.
- `view/tests.rs`: `Selection::first` is Waiting (3 rows), and Tab's order follows `Section::ALL`; the open-detail test starts on QST-0001.
- `overview/screen_tests.rs`, `model_tests.rs`: counts read `◆ n waiting`, `! n strays`, `✗ unreadable`; footer words follow the new hints; the `>` marker became reverse video.
- `tests/cli/view.rs`: waits for `QUEUED` instead of `Queued`.

## Decisions where the mission left room

- Milestone states keep the marks `board` gives them (`○` while under way): MIS-0062 tests bind them. If wrong: an in-progress milestone looks idle.
- A mission with only a stale session is not an orphan: the stale session is under RUNNING. If wrong: it would show under NEEDS YOU as well.
- A running mission with an open question is not an orphan: its question is already under NEEDS YOU.
- The top line has no `read HH:MM:SS` and no `minifactory view` (not in the prototype); `view --all` keeps both in its header.
- The right column of QUEUED is the role whose turn it is (`reviewer`, `coder`, `you`, `closed`), short enough for 80 columns; titles are cut with `…` on a narrow screen.
- Hints: `↑↓ move  Tab section  ⏎ open  Esc back  r read now  q quit` after the keys of the selected item; no `l`, `/` or `?`.
- The Enter detail is not restyled: not asked.

## Assumptions that turned out false

- NB-0185 said the orphan showed under QUEUED. True, but a running mission with a live session also shows under both RUNNING and QUEUED (the queue of orchestrate holds it). Left as it is: not asked.

## Not done, and why

- Nothing of the checklist. No screenshot, as asked; the view was not run on a real terminal here beyond the pty tests, which draw it.

## Notebook candidates

- `crates/minifactory-cli/src/view/model.rs`: a running mission with a live session is listed under RUNNING and under QUEUED.
- `crates/minifactory-cli/src/overview/model.rs`: `waiting` of a project line (and its plain and JSON forms) does not count the missions that ended mid-way, so it can differ from the `need you` count of that project's view; changing it changes a machine form.
- `crates/minifactory-cli/tests/cli/orchestrate_queue.rs`: the signal test above failed once under full-suite load.
