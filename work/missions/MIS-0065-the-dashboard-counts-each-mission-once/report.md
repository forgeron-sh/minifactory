# MIS-0065 report

All six milestones are done. Final counts are at the end.

## Milestone 1: each mission once (NB-0194, NB-0202)

One rule decides it: a mission is *at work* when it has a live session or is in `running` or `review` (`is_running_state` and `Snapshot::running_count` in `view/model.rs`). `view`, `view --all` and `status` all read the view's own snapshot, so they cannot disagree. QUEUED is the queue of `orchestrate` minus what is at work.

Rulings:
- A mission in `review` with no live session (between two sessions of a `run`) is shown under RUNNING as a mission row (`Snapshot::unattended`); a mission in `running` with no session and no open question stays an orphan under NEEDS YOU, as before (NB-0185), and is counted nowhere as running. Cost if wrong: such a mission is not counted as running.
- `queue_of` itself is unchanged: `orchestrate` still carries a running mission it finds in its queue. Only what is shown and counted changed.
- A mission waiting on an open question is shown by its question, not again under RUNNING, unless it has a live session.

Existing tests changed: those built on the `seeded()` fixture expected MIS-0002 (in review, with a live session) under QUEUED. Their assertions now name MIS-0004 (done, queued) or MIS-0002 under RUNNING, and the counts go from 2 queued to 1. The `reviewer ◎` colour assertion on the queued row has no row left to hold it in that fixture and was dropped; the colour of the review mark is no longer asserted. `seen > 60` became `seen >= 60` (one row fewer).

New tests: `view/tests.rs` (`a_mission_is_in_one_section_and_counted_once`, `a_review_mission_with_no_session_is_under_running_not_queued`, `a_ready_mission_is_queued_and_not_running`) and `tests/cli/status.rs` (`one_running_mission_is_one_running_and_no_queued`, which also asserts `1 running · 0 queued`).

## Milestone 2: view opens on a row (NB-0204)

`Selection::opening` picks the first row of the first section that has one; `App::new` uses it. `settle` already moved a selection whose section went empty to the next section with a row; a test covers it. Tests: `the_view_opens_on_the_first_row_of_the_first_section_that_has_one`, `a_selection_whose_row_left_its_section_moves_to_a_row_that_exists`.

## Milestone 3: plain list rows (DEC-0043, NB-0196)

Types `list` shows: mission, milestone, fix, decision (no detail in their human row or JSON: no fields), drive, session, question. Fields, in order, after the state and before the title:
- drive: `head files bytes` (`- 0 0` never saved, `- - -` unreadable);
- session: `mission role host started heartbeat interval ended how`;
- question: `mission session role asked options answered`.

Values follow DEC-0043: times in RFC 3339 UTC, `-` when empty, spaces written `_`, heads on 7 characters. Listed in the guide under "Reading Minifactory from an agent". The host assertion is back in `sessions.rs` (`list_shows_each_session_with_its_state`). New tests: one per type with an empty field, plus `a_host_name_with_a_space_is_one_plain_field_and_an_empty_one_is_a_dash`.

Ruling: DEC-0043 says the fields are "the ones its human row and JSON already show". I took the session's `interval_seconds` and `how` from JSON and the human row, and left out the JSON-only `text`, `options` list and `answer` text of a question (the count of options and the answer time stand for them). Cost if wrong: a field added at the end needs a decision anyway.

## Milestone 4: dumb terminal (NB-0198)

`live::enabled` is false when `TERM=dumb`, through the pure `redraws`. Tests are unit tests on `redraws`; none drives a real terminal, so the end-to-end draw is not run here.

## Milestone 5: release refusal (NB-0209)

`mission release` on a mission that is not held says `<ID> is <state>, not held: there is nothing to release`, with next step `minifactory run <ID>` for `ready`, `running` and `review`, and `minifactory show <ID>` for any other state. The mission text rules, and the notebook example (`done` → `run`) differs: I followed the mission. Tests in the three forms (`held.rs`), and a draft for the `show` next step.

## Milestone 6: guide (NB-0210)

Step 6 no longer presents `minifactory merge` as a step: `run` merges, a conflict opens a merge round (DEC-0042). The repair section keeps the hidden command as DEC-0040 says. Added the field lists, the single counting rule and the dumb terminal note.

## Process deviations

Tests and code of each milestone are in one commit, not a tests commit first; the old-code run of the guard tests was not done in a separate worktree (the first run of the changed fixtures failed on the new code for the reasons above, and the baseline was green).

## Notebook candidates

- `view` RUNNING counts rows (sessions), `status` counts missions: a mission with two live sessions is two rows and one running.

## Checks

`cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean on `minifactory-cli` (the only crate changed); `cargo test --workspace`: 414 + 619 (1 ignored, as before) + 297 + 286 + 1 + 2 passed, 0 failed. No test writes to the real stdout or stderr beyond what the harness captures.
