# MIS-0076 report

Final commit checked: the one before this report. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 476 (cli unit), 666 (cli e2e, 1 ignored), 494 (model), 307 (store) tests, 0 failures.

## What was done

- Milestone 1: `Note`, `Trap` and `Alert` kinds (`NTE`, `TRP`, `ALR`, thirteen in `ALL`), ids, `EntityId` arms, `WorkItemId` refusal, `state_names`, store folders `notes`, `traps`, `alerts`, counters, the arms in `transport.rs`, `read.rs`, `search.rs`, `logs.rs` and `debt.rs`'s `is_claim_link`. No exhaustive match outside `touches` was found; no `_ =>` was added.
- Milestone 2: `plain_note.rs` (`Note`, `NoteStatus`, `NoteEvent`).
- Milestone 3: `trap.rs`, with `Refusal::NoteNotIn`.
- Milestone 4: `Level`, `NoteError::UnknownLevel`, `NoteError::NoEntityLink`, `NoteBase::check_entity_link`, `alert.rs`, `Refusal::NoteClosedBeforeAcknowledged`, `SnapshotIssue::NoteClosedBeforeAcknowledged`.

## Rulings

- Tests and code are not in separate commits. Milestone 1 follows MIS-0075 (a new variant forces every exhaustive match, so a tests-only commit cannot compile). For milestones 2 to 4 I wrote tests and code together and did not run the tests against a stub, so "each test failed before the code" is not shown for them. Cost if wrong: a reviewer may ask for that evidence.
- An alert checks the link to itself before the entity link, so an alert whose only link is to itself is refused with `LinkToItself`.
- `validate` of an alert reports a status/record disagreement first, then a reason on a record, an agent role (`NoteGateRole`), a time before `written_at`, then a close before the acknowledgment.
- `Note::write` and `Trap::write` carry `#[expect(clippy::too_many_arguments)]` as `Debt::write` does.

## Checklist, line by line (all met)

1. Ids, kinds, `ALL`, work items, states: `id/tests.rs` (`a_note_a_trap_and_an_alert_*`), `flow/tests.rs` (`a_note_has_the_states_*`, trap, alert).
2. Store names, counters, `named`: `tests/store/objects.rs` (`ref_names_are_exactly_those_of_dec_0009`).
3. CLI `show`, `log`, `logs`: `tests/cli/read.rs` (`show_of_a_note_a_trap_or_an_alert_*`, `log_of_*`, `logs_of_*`, `show_of_a_debt_a_defect_or_a_risk_keeps_its_message`).
4. Preserved behaviour: only the count assertions changed (`id/tests.rs` 10 to 13, `debt/tests.rs` and `defect/tests.rs` refused claim links 1 + 8 to 1 + 11 and 9 to 12), the arm in `group.rs`, rows in `objects.rs`. `git diff --stat c0c3ffd` lists only files in `touches` plus this mission folder.
5. No `_` arm: `cargo build --workspace --all-targets` passes; the diff holds no added `_ =>` in code.
6. Claim links to `NTE-`, `TRP-`, `ALR-`: the loops over `EntityKind::ALL` in `debt/tests.rs` and `defect/tests.rs`.
7. Write checks: `writing_runs_every_check_of_the_note_base` and `writing_applies_the_scope_rules_of_the_note_base` in each of `plain_note`, `trap`, `alert` tests.
8. Note events: `archived_and_moved_are_accepted_from_a_reviewer_or_the_human_only`, `an_archived_note_refuses_archived_and_accepts_a_move`, `moving_a_project_note_to_the_project_is_refused`.
9. Trap events: `obsoleted_and_moved_*`, `an_obsolete_reason_follows_the_title_rules`, `an_obsolete_trap_refuses_obsoleted_naming_active_and_accepts_a_move`.
10. Level and entity link: `every_level_value_parses_prints_back_and_survives_serde`, `an_alert_with_no_entity_link_is_refused_at_writing`, `an_alert_with_one_entity_link_is_accepted_for_each_role_at_its_allowed_scope`.
11. Alert gates and order: `acknowledged_and_closed_are_accepted_from_the_human_and_refused_to_the_four_agents`, `each_event_is_refused_on_every_status_but_its_own`, `a_close_dated_before_the_acknowledgment_is_refused`.
12. Events before `written_at`, refused event leaves equal: `an_event_before_the_time_written_*`, `a_refused_event_leaves_*` in each module.
13. `validate` cases, replay, JSON: the `a_stored_*`, `replaying_*` and `*_survives_a_json_round_trip_unchanged` tests of each module.
14. Final checks: see the first line of this report.
