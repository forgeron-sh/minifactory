# Milestone 1 contract

| Requirement | Variants | Test (crates/minifactory-cli/src/orchestrate/queue/tests.rs) |
| --- | --- | --- |
| Queue holds ready, running, review, done | each state | ready_running_review_and_done_missions_are_queued |
| Order: validation time, lower number on a tie | out of number order; tie; no time | missions_validated_out_of_number_order_..., a_tie_on_validation_time_..., a_mission_with_no_validation_time_goes_last |
| Leaves out draft, problem, abandoned, held | each state | draft_problem_abandoned_and_held_missions_are_left_out |
| Open question of the turn's role excludes | ready coder, review reviewer, running round 0 coder, fix round fixer | a_question_on_the_role_whose_turn_it_is_..., a_fix_round_waits_on_the_fixer_not_the_coder |
| Question on another role leaves it in | other role, other mission, answered | a_question_on_another_role_or_another_mission_or_answered_leaves_it_in |
| Done kept | done | a_done_mission_is_kept_for_its_merge |

Ruling: a mission with no `Validated` event sorts last; why: it cannot happen through the CLI; if wrong: one odd mission runs late.
