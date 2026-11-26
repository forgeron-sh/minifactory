# milestone 1 contract

Tests: `crates/minifactory-cli/src/orchestrate/tests.rs` (unit). Rows marked (guard) must fail on the stub.

| # | requirement (verbatim, shortened) | variants | test |
| --- | --- | --- | --- |
| 1 | `Agent(Coder)`, `Agent(Reviewer)` and `Agent(Fixer)` launch that role | ready/coder; review/reviewer; running round 1,2,3/fixer | `each_agent_turn_launches_its_role`, `a_fix_round_launches_the_fixer_at_every_round` |
| 2 | `Closed` on a `done` mission merges | done | `a_done_mission_merges` |
| 3 | `Closed` on an `abandoned` mission stops: "abandoned" | abandoned | `an_abandoned_mission_stops` |
| 4 | `Human` stops: "a human decides", with `minifactory mission resolve` | problem | `a_problem_mission_stops_for_a_human` |
| 5 | `Agent(Author)` stops: "a draft is written and validated by the human first" | draft | `a_draft_stops_for_its_validation` |
| 6 | `Milestones` stops: "the coder ended with milestones under way", with `minifactory board` | running, round 0 | `running_at_round_zero_stops_for_the_board` |
| 7 | each stop has a reason and the command the human runs next | every stop above | asserted in 3-6 and 8 (next starts with `minifactory `, names the mission) |
| 8 | state and fix round same as before the session: stop "the <role> ended without moving the mission", `minifactory board <MIS-ID>` | coder (ready), reviewer (review), fixer (running, rounds 1-3); same state with a different round is "moved" | `an_unmoved_mission_stops_for_each_agent_role`, `a_new_round_in_the_same_state_is_a_move` |
| 9 | a `done` mission after a reviewer's session merges | last = reviewer, before = review round 0; also round 3 | `a_done_mission_after_a_review_merges` |
| 10 | the rule does no I/O | module has no I/O in `next_step` | by construction (pure fn over values) |
| 11 | loop launches at most 8 sessions; ninth is a stop "more than 8 sessions" (checklist: unit test of the loop bound) | fake ports whose state always moves | `the_loop_launches_at_most_eight_sessions` |
| 12 | merge only on `done` (review focus) | every non-done state never calls merge | `merge_is_called_only_for_a_done_mission` |
| 13 | a stop after a session (interrupt, question, refused launch) launches nothing more (review focus) | After::Stop | `a_stop_after_a_session_launches_nothing_more` |

Rulings:
- The bound counts launched sessions, not merges: a merge ends the loop, so it is never a ninth session. Cost if wrong: a merge after 8 sessions is allowed where "8 steps" could read as refusing it.
- The mission's "seven sessions" is eight: `MAX_FIX_ROUNDS` is 3 and a `not valid` after round 3 is a fourth review. Coder + 4 reviews + 3 fixers = 8. Bound kept at 8 as written; no spare session.
- `loop` is written once over a `Ports` trait so the bound and the stop paths have unit tests with no process.
