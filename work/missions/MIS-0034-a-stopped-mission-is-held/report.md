# MIS-0034 report

Complete: 12 of 12 checklist lines covered; format, lint and tests pass on d50161b.

## What was built

**Milestone 1 (model).** `MissionState::Held`, `MissionEvent::{Held, Released}`, `MissionStep::{Held, Released}`, `Declaration::{Hold, Release}` and `flow::Hold { from, round, reason, next }` in `flow.rs`. `MissionSnapshot` has a new optional field `held`, not written when absent, so an old snapshot reads back with none. A hold is accepted from ready, running, review and done; a release gives back the state and round recorded. A held board is read as the state it was held in by `flow_issue`. Arms were added to `drive.rs` (held is not closed), `store/src/group.rs` (neither event moves past an item), `inbox.rs`, `run.rs` (new `Turn::Held`) and `orchestrate.rs`.

**Milestone 2 (commands).** `mission hold <MIS-ID> <REASON> --next <COMMAND>` and `mission release <MIS-ID>`, both through `require_human` and the `declare` board pattern. The inbox shows a held mission with its reason and next command in text and JSON. `run` refuses every role on a held mission, naming the reason and `minifactory mission release <MIS-ID>`; `orchestrate` stops on the first read, with the hold's reason and the release command, so no session starts.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| `held` entered from ready, running, review, done; release gives back state and round | model `a_hold_is_accepted_from_ready_running_review_and_done_and_a_release_gives_them_back`, `the_fix_round_survives_a_hold_and_its_release`, `a_hold_group_applies_as_read_back_from_the_refs` | ready, running r0, running r1, review r0 and r1, done r0 and r1 | failed in dc2e091 (stub), pass in 90a6e11 |
| hold refused from draft, problem, abandoned, held; release of a mission not held; every other event on a held mission | model `a_hold_is_refused_from_draft_problem_abandoned_and_held`, `a_release_is_refused_when_the_mission_is_not_held`, `every_other_event_is_refused_while_held`, `every_declaration_but_the_release_is_refused_while_held` | 4 states; 7 states; 8 events and 13 declarations from each of 7 holdable boards | the first and the last two failed in dc2e091; the release test passes there too because the stub refused every release, and guards it |
| old snapshot reads back with no hold | model `a_snapshot_written_before_holds_existed_reads_back_with_no_hold` | legacy JSON literal, then held and released | failed in dc2e091 |
| every exhaustive match has its arm, no `_` | tree builds; unit tests `every_state_is_covered`, `a_held_mission_is_refused_to_every_role_...` (run), `a_held_mission_stops_with_its_reason_and_the_release` (orchestrate); the arms are in `flow.rs`, `drive.rs`, `group.rs`, `inbox.rs`, `run.rs`, `orchestrate.rs` | all rounds | `cargo clippy --workspace --all-targets -- -D warnings` clean |
| hold and release record the events for the human, refused to each agent role | e2e `hold_and_release_are_refused_to_every_agent_role_with_nothing_recorded`, `a_held_review_mission_...`, `a_held_done_mission_...`, `a_held_ready_and_a_held_running_...`, `a_fix_round_is_not_lost_by_a_hold` | author, coder, reviewer, fixer, both commands; refs unchanged | all failed in 5b5e9bf, pass in 6d989fb |
| inbox lists a held mission with reason and next, text and JSON | e2e `a_held_review_mission_is_in_the_inbox_...`, `hold_release_and_the_inbox_item_have_their_json` | text and JSON | same |
| `run` refused on a held mission for every role, accepted after release | e2e `a_held_review_mission_is_in_the_inbox_...`, `a_fix_round_is_not_lost_by_a_hold` | 4 roles, dry run too, reviewer after release, fixer after a held fix round | same |
| `orchestrate` stops before any session | e2e `orchestrate_on_a_held_mission_stops_before_any_session` | no agent ran, no ref written | same |
| reason or next of more than one line refused, nothing recorded | e2e `a_reason_or_a_next_command_of_more_than_one_line_is_refused_with_nothing_recorded` | `\n`, `\r\n` in each, blank in each, `--next` missing | same |
| preserved behaviour | the existing model, mission, inbox, run, orchestrate and store tests | no assertion changed | all pass |
| fmt, clippy, workspace tests; `held` end to end five times | see below | | below |
| this report maps each line | this table | | |

## Commands on the final commit (d50161b)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | cli unit 144, cli end to end 334 (1 ignored, as before), model 247, store 193 + 1 + 2, all pass |
| `cargo test -p minifactory-cli --test cli held::` five times | 10 passed each time |

## Tests against the code before the change

Not applicable: no test guards a fix. New tests failed on their own tests commit (dc2e091 for the model, 5b5e9bf for the end to end tests), for the reason their line gives: the stubbed transition refuses every hold, and the commands do not exist.

## Commits that changed tests

Setup only, no assertion touched: a `held: None` field in the `MissionSnapshot` literals of `run/tests.rs` and `orchestrate/tests.rs`; `Held` added to the state lists of `run::tests::turns`, `orchestrate::tests::merge_is_called_only_for_a_done_mission` and `store/tests/store/clean.rs` (`ALL_STATES`, `UNFINISHED`, its two exhaustive matches).

## Decisions where the mission left room

- The hold records the reason and the next command beside the state and round; the inbox and `run` read them without replaying history. Cost if wrong: two snapshot fields.
- A blank reason or next command is refused with the multi-line ones. Cost if wrong: a hold with an empty reason is refused.
- The one-line check is in the CLI: `Refusal` is in `progress.rs`, outside the touches.
- `Hold` is reached as `minifactory_model::flow::Hold`: `lib.rs` is outside the touches.

## Assumptions that turned out false

None. The search for exhaustive matches found nothing outside `touches` (`tests/cli/orchestrate.rs` needed no arm and is untouched).

## Not done

- No validation that a snapshot is `held` exactly when it has a hold: it needs a new `SnapshotIssue` in `progress.rs`, outside the touches. A held snapshot without a hold is refused on release as out of order.

## Notebook candidates

- `crates/minifactory-model/src/progress.rs`, `SnapshotIssue`: add "held without a hold, or a hold outside held" and call it from `MissionSnapshot::validate` (commit 90a6e11).
- `crates/minifactory-model/src/lib.rs`: re-export `Hold` with the other flow types.
- `tests/cli/roles.rs` lists the human gates; `mission hold` and `mission release` could join its list (they are covered in `held.rs`).
