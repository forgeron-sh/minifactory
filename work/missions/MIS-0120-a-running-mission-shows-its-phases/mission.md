+++
id = "MIS-0120"
title = "View: a running mission shows its phases, its card names the phase and the merge round, Live keeps the last ended log"
status = "draft"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0068", "DEC-0060", "DEC-0042"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/decisions/DEC-0060-the-view-is-a-shell-of-pages.md",
  "work/spikes/2026-12-03/view-model-delta.md",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-cli/src/view/pages.rs",
]
touches = [
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-cli/src/view/ticket_draw.rs",
  "crates/minifactory-cli/src/view/ticket_tests.rs",
  "crates/minifactory-cli/src/view/pages.rs",
  "crates/minifactory-cli/src/view/pages_tests.rs",
  "crates/minifactory-cli/src/view/draw.rs",
  "crates/minifactory-cli/src/view/shell_tests.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "work/missions/MIS-0120-a-running-mission-shows-its-phases/report.md",
]
drives = []
+++

## Objective

Today the view shows no phase of a running mission: `run`'s live screen builds the phase list in `crates/minifactory-cli/src/live.rs` (`history`, `with_pending`, `render`), and nothing under `view/` uses it. A mission card's corner gives the live span but not the phase, and the merge round shows nowhere on a card or a row. The mission ticket's Live tab goes empty the moment its session ends, even between two phases of one `run` (audit gaps 2, 10 and 13). After this mission, as DEC-0068's "A running mission" rules (its first three bullets): the mission ticket has a **Phases** tab, first when the mission is `running` or in `review`, whose rows are the lines `run`'s live screen draws for the same sessions; a mission card shows the phase of its live session beside the live span, and its merge round when it has one; the Live tab keeps the last session's log after it ends, marked `ended`, until another session of the mission starts. The human sees it with `minifactory view`, page 4, Enter on a mission.

## Scope

**Out of scope.**
- Home's "Running now" selectable, and a digit while a ticket is open: the last two bullets of the same section of DEC-0068, taken by MIS-0117.
- The next command on cards, rows, ticket properties and the key line, and the act result panel: MIS-0118, in the same wave. Do not touch the card line or the key line.
- New ticket properties (touches, decided, hold reason, verdict, session facts) and the session ticket's tabs: MIS-0121.
- Changing `run`'s or `orchestrate`'s own screen, or `orchestrate.rs`: the view reuses `live.rs`; `run` draws exactly what it draws today.
- Naming each phase by its round (`fix round 2`, `merge round 1`) inside the phase list: a session records its fix round but not whether it worked a merge round, so the label cannot be derived from the session alone; phases keep the role labels `run` draws, and the rounds show where the mission's own snapshot gives them (card foot, list row, properties).
- Showing `checks` as running during a merge: no record exists while checks run (audit, "Merge in progress"); the phase stays `○ checks` until the merge is recorded.
- Making Phases rows selectable or opening a session from them: the Sessions tab does that already.

**Accepted risks.**
- A mission with a stale session and a newer ended one shows the stale one on Live, as today: stale sessions are in `Snapshot::running` and the running rule is kept unchanged.
- The card line of a live mission still says `<role> <session>` while the corner now says `<role> <span>`: the line belongs to MIS-0118's area and is left as it is.
- On a board narrower than the corner, `draw_card` clips the corner with `…` as it already does for any long corner.

**Review focus.**
- The Phases rows of the view and `run`'s screen disagreeing on a state (stale shown as running, a stopped session shown as done, pending phases on a held mission): milestones 1 and 2.
- The tab order when the mission's state changes while its ticket is open (the tab shown must keep its name): milestone 2.
- The Live tab showing an ended log while a newer session runs, or keeping a log after a new session started: milestone 3.
- The card corner of a live mission no longer fitting whole at 120 and 140 columns: milestone 4.

## Milestones

1. **One phase list for a mission's sessions in `live.rs`, tests first.** New `pub fn phases(sessions: &[minifactory_model::Session], merged: bool, now: minifactory_model::Timestamp) -> Vec<Phase>` in `crates/minifactory-cli/src/live.rs`: the phases `history` gives (exists, reuse it, unchanged), followed by one `PhaseState::Running { session, seconds }` phase per session of the slice whose state at `now` is `SessionState::Running`, in identifier order, labelled with its role as `history` labels, `seconds` from its `started_at` to `now`. The caller filters the sessions to one mission; `phases` does not. Cases, each with a unit test in `live.rs`'s test module written first: no session gives an empty list; a session ended `exited 0` is `Done`; one ended `interrupted` is `Stopped` with `how = "interrupted"`; a stale one is `Stopped` with `how = "lost"`, as `history` draws it, and never `Running`; a running one comes last as `Running` with the seconds to `now`; `merged = true` ends the list with `merge` `Settled` after the past phases. `history`, `with_pending`, `render` and `elapsed` keep their behaviour: `run`'s screen does not change. Leaves the view to milestone 2.

2. **The mission ticket's Phases tab, first while running or in review, tests first.** A mission ticket's tabs are `Phases, Overview, Activity, Sessions, Live, Drive` when the mission is `running` or `review`, and `Overview, Activity, Sessions, Live, Drive, Phases` in the six other states (Phases last, so the other tabs keep their places). A ticket opens on its first tab. When a re-read finds the state changed and the tab list with it, the ticket stays on the tab of the same name. The tab's rows are the lines `live::render(&frame, false, width)` draws after its header (the identifier line, and the blank line that follows it since `meta` is empty), for a `live::Frame` whose `phases` are `live::phases` of the mission's sessions (from `Snapshot::sessions`), passed through `live::with_pending` when the state is `running`, `review` or `done`, and whose `tail` is the last `live::TAIL_LINES` lines of the Live tab's log while a phase runs; `merged` is `store.branch_merged(id)` for a `done` mission, false otherwise and when the store cannot say, as `orchestrate::history_of` reads it. Running times are measured to `App::now`. Glyphs take the theme's tones: `✓` green, `●` yellow, `✗` red, `○` and the tail dim. No phase at all draws `No phase yet.` dimmed. Up and Down scroll the tab as text. Tests in `ticket_tests.rs`, first: the tab list for each of the eight `MissionState::ALL`, one row per state; the seeded `MIS-0002` (review) opens on Phases and shows `✗ reviewer` with `SES-0002` and `lost`, `✓ fixer` with `SES-0003` and `1m40s`, then `○ reviewer`, `○ checks`, `○ merge`, in that order and each equal to the matching `live::render` line; a running mission with an ended coder and a live reviewer shows `●`, `running` and its log's last lines; a merged `done` mission ends with `✓ merge` and no `○`; a held mission shows its past phases and no `○`; the draft `MIS-0005` shows `No phase yet.`; the state change keeps the tab's name. Update the existing tests listed in Notes in this milestone.

3. **The Live tab keeps the last ended log, tests first.** When a session of the mission is in `Snapshot::running`, Live is unchanged: the newest of those, its spinner and its header. Otherwise Live shows the log of the mission's newest session of `Snapshot::sessions` by `(started_at, id)`, read with `crate::logs::shown` (exists, reuse it: the local file, else the log kept in the store), under a header `<session> · <role> · ended · <how>` drawn dim with no spinner, where `<how>` is `crate::shown::session_words` (`exited 0`, `interrupted`, `lost`, ...). An ended session with no log anywhere shows the header and `<session> has no log on this machine or in the store.` A mission with no session keeps `No session is running for this mission.` When a new session of the mission starts, the next reading shows its log and the header without `ended`. Tests in `ticket_tests.rs`, first: a mission whose only session ended `exited 0` with a log shows that log and `ended` and `exited 0`; the same mission after a second session starts, with its own log, shows the new log and no `ended` and none of the first log's lines; a lost session shows `ended` and `lost`; an ended session with no log says so; `MIS-0004` and `MIS-0005` still say `No session is running for this mission.`

4. **The card names the phase and the merge round, tests first.** On the Missions board and Home, a mission with a live session has the corner `<phase> <span>`, where `<phase>` is the label the Phases tab gives its running phase (the newest live session's role, the one whose span is shown today) and `<span>` is today's live span; with no live session the corner keeps today's order (queued place, merge head, `round N`). When `MissionSnapshot::merge_rounds > 0`, the card foot ends with `merge round M` (after the difficulty, the lane and the milestone count, joined by ` · ` as the foot already joins them) and the mission's list row has a pill `merge round M` after the `round N` pill; with no merge round neither appears. Tests first: in `pages_tests.rs`, the seeded `MIS-0001` has the corner `coder 2m00s` and `MIS-0002` the corner `reviewer 2h00m`; a mission with one merge round has `merge_rounds` on its card and no merge round text otherwise; in `shell_tests.rs`, the drawn board at 170 columns shows `merge round 1` on that card's foot and the list layout shows the pill, and the existing `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns` still passes unchanged. If the new corner cannot be drawn whole at 120 columns without changing that test, stop and say so in the report.

## Checklist

- [ ] `live::phases` gives, for the six cases of milestone 1 (no session, exited 0, interrupted, stale, running, merged), the phase list written there, shown by unit tests in `live.rs` that fail before the change.
- [ ] `run`'s live screen is unchanged: the existing tests of `live.rs` and `crates/minifactory-cli/tests/cli/run_screen.rs` pass unmodified.
- [ ] For each of the eight states of `MissionState::ALL`, a mission ticket's tabs are `Phases, Overview, Activity, Sessions, Live, Drive` when the state is `running` or `review` and `Overview, Activity, Sessions, Live, Drive, Phases` otherwise, shown by a test in `ticket_tests.rs` with one row per state; and the ticket opens on its first tab, shown by `TestBackend` tests opening `MIS-0002` (review: Phases), `MIS-0001` (ready: Overview) and `MIS-0007` (problem: Overview).
- [ ] Each phase row of the Phases tab of the seeded `MIS-0002` equals, in text and order, the line `live::render` draws for the same phases with colour off (`✗ reviewer … lost`, `✓ fixer … 1m40s`, `○ reviewer`, `○ checks`, `○ merge`), shown by a `TestBackend` test that compares the two.
- [ ] A running mission's Phases tab shows its running phase with `●`, `running` and its log's last `TAIL_LINES` lines; a merged `done` mission ends with `✓ merge` and shows no `○`; a held mission shows no `○`; a draft with no session shows `No phase yet.`, shown by `TestBackend` tests.
- [ ] When the mission's state changes from `review` to `done` while its ticket is open on Live, the next reading keeps the ticket on Live, shown by a test in `ticket_tests.rs`.
- [ ] After the mission's only session ends, Live shows its log under a header with `ended` and its ending (`exited 0`, `lost`); after a new session of the mission starts, Live shows the new session's log without `ended` and without the old lines, shown by `TestBackend` tests.
- [ ] Preserved: a mission with a running session shows that session's log with its spinner as today, and a mission with no session at all still says `No session is running for this mission.` (`MIS-0004`, `MIS-0005`).
- [ ] A mission card with a live session has the corner `<role> <span>` (`coder 2m00s` for the seeded `MIS-0001`); with no live session the corner is unchanged, shown by a test in `pages_tests.rs`.
- [ ] A mission with `merge_rounds = 1` shows `merge round 1` on its board card's foot and as a pill on its list row; a mission with no merge round shows neither, shown by `TestBackend` tests in `shell_tests.rs`.
- [ ] Preserved: every mission card's corner is drawn whole at 120 and 140 columns (`every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns` passes unmodified).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Context.** DEC-0068 is the authority; only its "A running mission" section, first three bullets, is yours. DEC-0060 sets the ticket shell and its tabs. DEC-0042 is where merge rounds come from (`MissionSnapshot::merge_rounds`). The audit cites the code each gap comes from: rows 23, 24, 97 to 100 and findings 2, 10 and 13.

**Existing code to reuse.** `live::history`, `live::with_pending`, `live::render`, `live::elapsed`, `live::TAIL_LINES`, `live::Frame`, `live::Phase`, `live::PhaseState` exist in `crates/minifactory-cli/src/live.rs`; reuse them, do not copy their logic into `view/`. `orchestrate::history_of` (`orchestrate.rs:1014`) shows how `merged` is read; do not change `orchestrate.rs`. `crate::logs::shown` and `crate::shown::session_words` exist. The ticket already re-reads on every refresh (`app.rs:1433` calls `Ticket::reread`), so Phases and Live follow a run without new timers. `mission_body` in `view/ticket.rs` already holds a `Store`: read `branch_merged` there. `draw_card` in `view/draw.rs` already gives the corner room before the identifier.

**Choices made by the author.**
- Phases is last for a mission that is neither running nor in review, so every existing tab keeps its index for those missions and only tests of review or running missions change.
- Pending phases (`with_pending`) only for `running`, `review` and `done`: on a held, problem, abandoned, draft or ready mission `○ checks` and `○ merge` would claim a future that needs a human first.
- The phase label is the role, as `run` draws it; rounds stay where the snapshot gives them (see Out of scope).
- The merge round goes on the card foot, not in the corner: `merge round 1 · reviewer 2h00m` does not fit a card corner at 120 or 140 columns, and the corner must stay whole there.
- The ended header uses `session_words`, the words `run` and `logs` already use for an ending.

**Existing tests this mission makes false** (all in `crates/minifactory-cli/src/view/ticket_tests.rs`; `MIS-0002` of the `seeded`/`ledger` fixture is in `review`, so its ticket now opens on Phases):
- `tab_and_shift_tab_wrap_on_a_mission_ticket`: tabs become `["Phases", "Overview", "Activity", "Sessions", "Live", "Drive"]`; Tab six times from Phases gives `Overview, Activity, Sessions, Live, Drive, Phases`; BackTab six times from Phases gives `Drive, Live, Sessions, Activity, Overview, Phases`; the strip names all six.
- `the_current_tab_is_the_one_highlighted`: three Tabs to reach `Sessions` (was two).
- `enter_on_a_session_of_the_sessions_tab_opens_its_ticket_and_esc_goes_back_twice`: three Tabs to reach Sessions, and the mission ticket is left on tab index 3 (was 2).
- `the_activity_tab_lists_the_events_of_log_newest_first`: for `MIS-0002`, two Tabs to reach Activity; `MIS-0001` (ready) and `MIS-0007` (problem) keep one.
- `the_overview_reads_the_store_of_the_snapshot_and_not_the_process_directory`: one Tab to Overview before each screen is read.
- `every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24`: its last part ("The body of the first tab of a mission fits") presses one Tab on `MIS-0002` before looking for `Done when`; the six tab names of `MIS-0001` must fit the strip at 80 columns.
Stay true unchanged: `a_mission_with_sessions_a_fix_round_and_an_open_question_shows_each_of_its_five_tabs` (`MIS-0007`, problem: Phases is sixth), `the_live_tab_follows_the_log_of_a_running_session` (`MIS-0001`, ready, running session), `the_live_tab_says_so_when_no_session_runs` (no session), `a_card_says_what_its_column_does_not` in `pages_tests.rs` (the corner still ends in `s`), `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns` in `shell_tests.rs`. If any other test fails because a running or in-review mission's ticket now opens on Phases, its new expected result is the same assertion after one more Tab: make that change and name the test in the report.

**Searches run** (hit counts in `crates/`): `git grep -n 'tabs()'` 13 (ticket.rs, ticket_draw.rs, ticket_tests.rs, and one test name in tabs_tests.rs about saved views: a false hit); `git grep -n 'live::'` outside `live.rs` 25, all in `orchestrate.rs` and one in `logs.rs` (the quiet variable), none in `view/`; `git grep -n 'MissionCard\b'` outside `pages.rs` 8 in `app.rs`, `draw.rs`, `views.rs` (read-only uses: adding a field breaks none; `app.rs` and `views.rs` are false hits); `git grep -n 'No session is running'` 2 (ticket_draw.rs, ticket_tests.rs); `git grep -n '\.corner\b'` in view tests 8 (pages_tests.rs, shell_tests.rs). `Kind::tabs` has no caller outside `ticket.rs`. No file outside `touches` is hit by a symbol this mission changes.

**Siblings on the same files.** MIS-0118 (same wave B) also touches `view/pages.rs`, `view/draw.rs`, `view/ticket.rs` and `view/ticket_draw.rs` (next command on cards, rows, properties, key line). Keep your hunks to the corner, the foot, the row pills, the tab list, `live_of` and the Phases and Live drawing; do not reorder or reformat neighbouring code. MIS-0117 (wave A, merged before you start) renamed Notebooks to Notes and moved Settings to `,`: build on its tree.

**Stop conditions.** If `live::render`'s phase lines cannot be reproduced in the ticket without changing `render` itself, stop and say so in the report. If the corner of milestone 4 cannot fit whole at 120 columns, stop and say so.
