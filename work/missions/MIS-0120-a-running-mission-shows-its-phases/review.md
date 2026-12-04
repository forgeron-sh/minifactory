# Review, MIS-0120

Reviewed head: d61e024 (branch mis-0120, base 5619d49).
Verdict: valid.
Blocking findings: none.
Chores: none.

Judgment call (corner widened by one column in `draw_card`): within the mission. The stop condition is "if the new corner cannot be drawn whole at 120 columns without changing that test"; it was drawn whole without changing the test, and `draw.rs` is in `touches`. The mission's note that `draw_card` already gives the corner room was wrong by one column, and the coder said so in the report. Cost: a full-width corner starts in the padding column next to the left border, and only when the corner fills the card (`reviewer 2h00m` in a 17-column card). Cosmetic, a note.

## Checks, case applied (DEC-0093)

Case 1: `notes/checks.md` names 23ba616 and is complete; the only commit after it (d61e024) adds files under the mission folder. No CI red reported. The whole suite was not rerun.

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy -p minifactory-cli --all-targets -- -D warnings`: exit 0.
- `cargo test -p minifactory-cli --bin minifactory -- --test-threads=2`, filters `phases` 12 passed, `live_` 15, `ticket_tests` 49 (36.6 s for the group), `pages_tests` 8, `shell_tests` 23, `tab` 29, `corner` 3, `merge_round` 14: 0 failed. No single test near 10 s.

## Checklist

| Line | Covering test |
|---|---|
| `live::phases`, six cases | five `phases_*` tests in `live.rs`; failed against the stub (commit bb91388) |
| `run`'s screen unchanged | `history`, `with_pending`, `render`, `elapsed` untouched in the diff; `run_screen.rs` unmodified, in the recorded run |
| Tabs for eight states, opening tab | `the_tabs_of_a_mission_ticket_put_phases_first_...`, `a_ticket_opens_on_its_first_tab_...` |
| MIS-0002 rows equal `live::render` | `the_phase_rows_of_a_mission_in_review_are_the_lines_run_draws_...` |
| Running, merged, held, draft | `a_running_mission_shows_its_running_phase_...`, `a_merged_done_mission_ends_with_its_merge_...`, `a_held_mission_shows_its_past_phases_...`, `a_draft_with_no_session_has_no_phase_yet` |
| Review to done keeps Live | `when_the_state_of_the_mission_changes_the_ticket_stays_on_the_tab_of_the_same_name` |
| Live after end, new session | four `live_*` tests in `ticket_tests.rs` |
| Preserved Live | `the_live_tab_follows_the_log_of_a_running_session`, `the_live_tab_says_so_when_no_session_runs` |
| Corner `<role> <span>` | `a_card_with_a_live_session_has_its_phase_and_its_span_in_the_corner` |
| `merge round M` foot and pill | `a_mission_with_a_merge_round_says_so_...`, `a_card_carries_the_merge_rounds_...`, `a_mission_with_no_merge_round_...` |
| Corner whole at 120 and 140 | `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns`, unmodified, passes |
| fmt, clippy, tests | above and `notes/checks.md` |
| Report maps lines to tests | `report.md` table |

## Attacks

- Stale session on Phases: `phases` gives it `Stopped`/`lost`, never `Running`, and the tail is drawn only when a `Running` phase exists. Held. Live still shows it as running: the accepted risk.
- State change review to done with the ticket on Live or Phases: `reread` looks the tab up by name. Held (test above).
- Pending phases on held, problem, abandoned, draft, ready: only `running`, `review`, `done` call `with_pending`. Held.
- Row and `render` disagreeing: rows are taken from `live::render` itself, not rebuilt; only the glyph is recoloured. Held.
- Live with newer running session beside an older ended one: `Snapshot::running` is tried first. Held.

## Process checks

Tests committed before code in each milestone (commit order: bb91388, 1f54a9e, 0563e2c, 0ab8f30 before their code). All changed files are inside `touches` plus the mission folder (`live.rs`, six `view/` files). No dependency added. Removed test lines are tab counts and tab lists the mission names, plus `the_mission_drive_tab_says_so_...` (one more Tab, reported) and `the_live_tab_says_so_when_no_session_runs` moved from `ledger()` to `seeded()` with the same assertions (reported; `ledger()` gives MIS-0004 an ended session). No assertion weakened. `every_state` made `pub(super)` for reuse.

## Notebook candidates

- id: none blocking. Note, kind `design`, actor `normal use`, evidence `read only`: `draw_card` (`crates/minifactory-cli/src/view/draw.rs`, 23ba616) lets a card-wide corner start in the padding column beside the left border; a later mission may widen the board's cards or shorten the corner instead. Small.

## Notebook upkeep

No open note on the files this mission touched was checked beyond the mission's own `notes/notes.md`, which is closed.
