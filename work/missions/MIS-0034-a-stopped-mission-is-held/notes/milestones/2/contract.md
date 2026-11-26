# Milestone 2 contract

All tests in `crates/minifactory-cli/tests/cli/held.rs`; all fail before the change because the commands do not exist.

| Requirement | Variants | Test |
| --- | --- | --- |
| hold a review mission, inbox shows it, `run` as reviewer refused, release, `run --dry-run` accepted | all four agent roles refused (also in dry run), text inbox line has state, "waits for release", reason, next | `a_held_review_mission_is_in_the_inbox_refused_by_run_and_released_to_review` |
| hold a done mission, release, done again | done | `a_held_done_mission_is_released_to_done` |
| released to where it was | ready, running; fix round kept (running round 1, fixer accepted) | `a_held_ready_and_a_held_running_...`, `a_fix_round_is_not_lost_by_a_hold` |
| hold refused on a draft | draft, problem, already held; nothing recorded | `a_hold_is_refused_from_draft_problem_and_held_...` |
| release refused when not held | ready | `a_release_is_refused_when_the_mission_is_not_held` |
| hold and release by an agent role refused | author, coder, reviewer, fixer; both commands; nothing recorded | `hold_and_release_are_refused_to_every_agent_role_...` |
| reason of two lines refused; next of two lines refused | `\n`, `\r\n`, empty; `--next` missing | `a_reason_or_a_next_command_of_more_than_one_line_is_refused_...` |
| orchestrate on held stops with no session | no agent started, no ref written | `orchestrate_on_a_held_mission_stops_before_any_session` |
| `--json` of hold, release, inbox item | fields id, state, reason, next, waits_for, since | `hold_release_and_the_inbox_item_have_their_json` |

Rulings
- A blank reason or next is refused as well as a multi-line one: a hold with nothing to read is no more useful than none.
- `tests/cli/orchestrate.rs` needs no arm: nothing there matches the enums. Left untouched.
