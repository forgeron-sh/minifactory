# MIS-0178 report

This slice does the model, protocol and server part. The commands `minifactory delivery` and `minifactory initiative` and the steward's rule action are deferred: MIS-0147 PR 2 rewrites the CLI and DEC-0110 sorts its commands, so they go to a follow-up slice cut once that is merged (the mission's Deferred section says so).

A decision now has an optional `authorizes`, the delivery or strategic initiative whose `draft → planned` it authorizes. Accepting such a decision makes the server write the record's `Planned` event in the same transaction and under the same `syncId`, with the decision as the record's plan. An acceptance whose record is missing or is no longer a draft is refused whole, so the decision stays `proposed`. Rejecting writes only the decision and leaves the record a draft. A strategic initiative gets a `Retargeted` event that only the human may write, so an agent can record readings (`Measured`) and never move the target. Nothing in the model could change a target before, so this event is new.

Outside the touches there is none beyond the mission's refreshed list (`stored.rs`, `strategic_initiative.rs`, `schemas/`).

## Checklist

- A plan decision keeps its authorization through serialization and creation: `entity::tests::a_plan_decision_keeps_the_record_it_authorizes`.
- Acceptance moves the record, rejection leaves a draft: server tests `accepting_the_plan_moves_the_delivery_in_the_same_write`, `accepting_the_plan_moves_the_strategic_initiative`, `rejecting_the_plan_leaves_the_record_a_draft` (5 tests of `plans` pass).
- A record that cannot move refuses the acceptance: `an_acceptance_whose_record_cannot_move_is_refused_whole`.
- Target change refused to every agent role, open to the human, readings unchanged: `strategic_initiative::tests::a_target_change_is_refused_to_every_agent_and_open_to_the_human` and `a_target_change_keeps_the_history_and_ends_with_the_initiative`. `minifactory-model` tests: 788 pass.
- Deferred, not done: the CLI commands and the steward's draft deliveries.
