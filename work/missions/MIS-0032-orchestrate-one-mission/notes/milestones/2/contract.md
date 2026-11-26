# milestone 2 contract

Tests: `crates/minifactory-cli/tests/cli/orchestrate.rs` (end to end, `cfg(unix)`, fake agent in `agent.toml`). All guard new behaviour: the command does not exist on the old code, so each fails there (usage error).

| # | requirement | variants | test |
| --- | --- | --- | --- |
| 1 | carried ready -> coder -> reviewer valid -> merge, base advanced, exit 0 | text and `--json`; the merged file is in the base; mission stays `done` | `a_ready_mission_is_carried_to_its_merge`, `with_json_it_prints_one_value` |
| 2 | not-valid review, fixer, valid review, merge | one refusal | `a_not_valid_review_leads_to_a_fixer_then_a_second_review` |
| 3 | reviewer refuses three rounds: `problem`, stop says "a human decides" + `mission resolve` | four refusals (rounds 0-3), eight sessions, no merge | `a_reviewer_that_refuses_every_round_ends_in_problem` |
| 4 | coder ends without doing milestones: unmoved stop, no second launch | exit 0 and no work | `a_coder_that_does_nothing_stops_the_run` |
| 5 | coder asks a question: stop names it | waits; names QST id, the question and `question answer` | `a_coder_that_asks_stops_the_run_naming_the_question` |
| 6 | INT during the coder: session `interrupted`, no reviewer, exit 1 | INT to the process group, as a terminal sends it | `an_interrupt_stops_the_session_and_the_run` |
| 7 | failing check at merge: stop with the check, base unchanged | mission still `done`, no merge commit | `a_failing_check_stops_the_merge_and_leaves_the_base` |
| 8 | draft mission refused as a stop before any session | no session recorded, no agent run | `a_draft_is_a_stop_before_any_session` |
| 8b | mission that does not exist | one-line failure, exit 1 | `a_mission_that_does_not_exist_is_refused` |
| 8c | agent role refused | each of author, coder, reviewer, fixer; nothing launched | `an_agent_role_is_refused` |
| 9 | each session runs in the mission's worktree, one at a time | pwd of every session; start/end times do not overlap; four sessions | `every_session_runs_in_the_worktree_one_at_a_time` |
| 10 | `--timeout` passed to each `run` | session ends timed out, then the unmoved stop | `the_timeout_reaches_run` |
| 11 | stop prints reason and next command; exit 1 for every stop | asserted in 3-7 | same tests |
| 12 | checklist: no more than 8 sessions | unit test of the bound (milestone 1) + test 3 (exactly 8) | `the_loop_launches_at_most_eight_sessions` |

Rulings:
- A refused launch (no new session) stops with `run`'s exit code and a pointer to its message on stderr, which is inherited and so printed above. Capturing `run`'s stderr would hide the agent's. Cost if wrong: the stop line does not repeat `run`'s text.
- A merge that finds the branch already merged counts as merged (exit 0).
- No `--lane`: the mission gives only `--timeout`. A prompt that uses `{lane}` makes `run` refuse, and the orchestrator stops with that refusal. Notebook candidate.
- Step lines are printed as they happen in text mode; with `--json` one value at the end holds them.
