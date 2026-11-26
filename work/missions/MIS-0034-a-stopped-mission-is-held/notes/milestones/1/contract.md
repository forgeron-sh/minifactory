# Milestone 1 contract

| Requirement | Variants | Test (file) | Guards a fix |
| --- | --- | --- | --- |
| `MissionState` gains `Held`, shown `held` | name, `ALL`, `state_names`, serde | `a_held_mission_has_a_name_and_two_steps_and_round_trips` (model flow) | new |
| Events `Held`/`Released`, steps | step text, serde of both events | same | new |
| Snapshot keeps state and round held from, optional field | held from ready, running r0, running r1, review r0/r1, done r0/r1; absent in old snapshot | `a_hold_is_accepted_...give_them_back`, `a_snapshot_written_before_holds_existed_...` | new |
| `Held` accepted from ready, running, review, done; release returns state and round | each of the four, two rounds | `a_hold_is_accepted_...`, `the_fix_round_survives_...`, `a_hold_group_applies_...` | new |
| Refused from the four other states | draft, problem, abandoned, held | `a_hold_is_refused_from_...` | new |
| Release only from held | all seven other states | `a_release_is_refused_when_the_mission_is_not_held` | new |
| While held every other event refused | each mission event (8), each declaration (13), from each holdable state | `every_other_event_...`, `every_declaration_but_the_release_...` | new |
| Every exhaustive match gets its arm, no `_` | flow.rs, drive.rs (model), store group.rs, cli inbox.rs, run.rs, orchestrate.rs, store clean.rs tests | tree builds; `run::tests::every_state_is_covered`, `orchestrate::tests::a_held_mission_stops_...` | arms |
| `Turn::Held`; orchestrate stops with hold reason and release | all rounds | cli unit tests | new |

Rulings
- The hold also records the reason and the next command (the inbox and `run` read them without replay). Cost if wrong: two more fields in the snapshot.
- `SnapshotIssue` lives in `progress.rs`, outside touches: no snapshot validation of "held iff hold present". A release on a held snapshot with no hold is refused as out of order. Notebook candidate.
- One-line check of reason and next is done in the CLI (`Refusal` is outside touches too).
