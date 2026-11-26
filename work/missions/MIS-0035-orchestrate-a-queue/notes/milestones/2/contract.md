# Milestone 2 contract

| Requirement | Test |
| --- | --- |
| MIS-ID optional; with it nothing changes | a_mission_named_still_runs_as_before; the existing orchestrate tests, assertions unchanged |
| Merge: next mission; two ready merged in validation order | two_ready_missions_are_merged_in_validation_order, a_tie_on_validation_time_... |
| Question or problem: nothing recorded, next | a_mission_whose_agent_asks_..., a_mission_in_problem_...; unit: dispose |
| Interrupt: ends at once, nothing held | an_interrupt_ends_the_run_...; unit: an_interrupt_holds_nothing_... |
| Any other stop: hold, then next | a_mission_whose_coder_does_not_move_it_..., a_merge_that_is_refused_holds_the_mission_as_done |
| Summary line per mission; exit 0 only if all merged | summary assertions; assert_failed |
| Empty queue | an_empty_queue_prints_nothing_to_orchestrate_and_exits_0 |
| Held and draft not taken | held_and_draft_missions_are_not_taken |
| --json | with_json_the_run_prints_one_value |

Rulings: a mission a human changed mid-run (held, draft, abandoned) is reported "left <state>" and not held again; a failure of one mission's loop (e.g. a worktree that cannot be made) is held like any other stop; a hold that cannot be recorded is reported "not held" and the run goes on.
