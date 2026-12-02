# MIS-0083 report

Built on branch `claude/practical-feynman-nidh1x` from aa0a30c. Every checklist line is met; the stops and rulings are below. Final commit of the code: see `git log` (the last commit is the guide, after milestone 4).

## What was built

- Milestone 1: `Initiative`, `InitiativeStatus`, `InitiativeEvent` in `crates/minifactory-model/src/initiative.rs`; `EntityKind::Initiative` (`INI`, `initiative`, `initiatives`, last in `ALL`), `InitiativeId`, `EntityId::Initiative`; `Refusal::InitiativeOutOfOrder` and `OtherInitiative`; the arm of every match on a kind in the model, the store and the CLI; `Stored for Initiative` creating it draft.
- Milestone 2: `minifactory initiative new|activate|done|abandon|show|list` (`crates/minifactory-cli/src/initiative.rs`), `Kind::Initiatives` for `list` and `search --type`, `Command::writes`, the Work circle of `help.rs`.
- Milestone 3: `Mission.initiative` (serde default, skipped when none), the plan key `initiative`, the check under the lock in `mission new`, `link initiative` on a mission, `link mission` on an initiative, the check of `initiative done`.
- Milestone 4: a draft initiative in `status::gather` (`waits <INI-ID> draft activate <title>`, `next minifactory initiative activate <INI-ID>`), a NEEDS YOU row counted once, no act in `target`.
- `docs/getting-started.md` names the commands and the wait (it is in `touches`).

## Tests seen failing before the code

Each tests commit compiles alone and was run before its code commit.

- Milestone 1 (`baf1a06`, with an inert stub of `Initiative`): 6 model tests failed (`apply` of each pair, other initiative, replay, title rules, goal rules, `validate`) and 6 store tests failed (created draft, events appended, refused event, stored content rule, sync, abandon). The identifier, layout, strays and tampering tests passed on the stub: they guard the plumbing, which the stub already holds.
- Milestone 2 (`fe2dcca`): the 13 tests of `tests/cli/initiatives.rs`, `help::the_help_lists_work_then_read_in_their_order`, `marker::every_command_that_writes_refuses_a_malformed_marker_and_writes_nothing` and `race::every_write_command_waits_for_the_store_lock` failed, the command not existing.
- Milestone 3 (`a3b9add`, with the field serialized as null by the stub): 5 model tests failed (the 2 new ones and 3 older ones that read bytes), and 15 of the 30 tests of `tests/cli/initiatives.rs` failed, among them the six states under way, the unreadable ref, the plan key, the links. The 15 that passed guard milestone 2 or the accepted cases.
- Milestone 4 (`86aae4d`): the 4 new tests of `tests/cli/status.rs` and the 2 unit tests of the view failed.

## Final run, on the last commit

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: model 522, store 363 (+1 doc test), CLI unit 519, CLI end to end 806 (1 ignored before this mission), 2 doc tests. `race::` and `initiatives::` run three times in a row: 35 passed each time.

## Checklist, line by line

1. `Initiative::apply` pairs: `initiative/tests.rs` `each_event_is_accepted_or_refused_on_each_status` (4 accepted, 8 refused with `InitiativeOutOfOrder`), `an_event_of_another_initiative_is_refused_on_every_status`.
2. Content rules: `the_title_is_one_line_of_at_most_120_characters`, `the_goal_is_a_non_blank_text_of_at_most_2048_bytes`, `a_stored_initiative_is_checked_by_the_same_rules`.
3. `INI-0001`: `id/tests.rs` `an_initiative_identifier_is_an_entity_kind_of_its_own`, `flow/tests.rs` `an_initiative_has_the_states_...`, `tests/store/objects.rs` `ref_names_are_exactly_those_of_dec_0009`.
4. Store: `tests/store/initiatives.rs` (11 tests: allocation, draft creation, events and replay, refused event, stale head, strays, sync to a second clone, tampered state).
5. `initiative new`: `the_human_creates_...`, `each_agent_role_creates_...`, `a_title_or_a_goal_the_model_refuses_...` (6 refusals, `state_of` equal, then `INI-0001` is the first allocated).
6. Gates refused to agents: `the_three_gates_are_refused_to_every_agent_role_before_the_store_is_opened` (3 gates x 4 roles x existing and `INI-0099` x inside and outside a repository).
7. Human moves: `the_human_activates_then_finishes_and_abandons`, `with_an_authority_a_gate_ends_with_the_unsent_lines`, `a_move_the_life_cycle_does_not_allow_...` (8 pairs), `an_identifier_that_names_nothing_or_another_kind_...`.
8. Reads: `show_and_initiative_show_...`, `list_initiatives_and_initiative_list_...`, `log_prints_the_creation_...`, `search_finds_an_initiative_...`.
9. Generic arms: `the_generic_reads_and_note_moves_know_the_initiative_kind` (also `--scope initiative` still naming DEC-0048).
10. Marker, lock, help: `marker.rs` (4 rows), `race.rs` (4 rows), `help.rs` Work list; the unit test of `src/help.rs` passes.
11. Older mission bytes: `entity/tests.rs` `a_mission_names_an_initiative_and_an_older_one_reads_back_with_none_unchanged`, `a_mission_snapshot_with_or_without_an_initiative_survives_its_events`.
12. `mission new`: `a_plan_naming_a_draft_or_an_active_initiative_...`, `a_plan_naming_nothing_...`, `a_plan_naming_an_initiative_that_does_not_exist_or_is_closed_...`, `a_malformed_initiative_in_a_plan_...`.
13. Links: `show_of_an_initiative_lists_the_missions_naming_it_in_identifier_order`, `show_of_a_mission_ends_its_links_with_its_initiative`, `a_mission_ref_naming_an_initiative_that_does_not_exist_shows_it_as_missing`.
14. `initiative done`: `done_is_refused_by_a_{draft,ready,running,review,problem,held}_...` (6 tests), `done_names_every_mission_under_way_...`, `done_is_refused_naming_a_mission_ref_that_cannot_be_read`, `done_is_accepted_with_only_done_and_abandoned_missions_...`, `abandon_checks_no_mission_...`.
15. `status`: the 4 tests added to `tests/cli/status.rs`.
16. View: `view/tests.rs` `a_draft_initiative_is_a_needs_you_row_counted_once`, `view/act_tests.rs` `a_draft_initiative_offers_no_key_and_v_runs_nothing_while_a_draft_mission_keeps_v`.
17. Preserved behaviour: see the changes to existing tests below; `git diff --stat aa0a30c` lists only files in `touches` and this folder.
18. fmt, clippy, tests: above.

## Existing tests changed, by name

- `id/tests.rs`: three `EntityKind::ALL.len()` assertions, 13 to 14.
- `debt/tests.rs` and `defect/tests.rs`: `refused.len()` `1 + 11` to `1 + 12` and `12` to `13` (an initiative is no claim link).
- `tests/cli/help.rs`: `initiative` added to the Work list.
- `tests/cli/marker.rs`: `WRITING` 43 to 47 entries. `tests/cli/race.rs`: four rows, and one `initiative new` in the setup before the lock is taken.
- `tests/cli/common.rs`: `mission` calls the new `mission_of` with none; no assertion touched. `view/tests.rs`: one import.

## Rulings

- The test-first commit of milestones 1 and 3 holds a compiling stub (the kind and its arms; the field without its skip), so tests of the identifier, layout and strays pass on it; this is said above.
- `done` refuses on any ref `list` reports as a stray of the missions folder (misnamed, symbolic, other entity, unreadable), not only on a listed mission whose read fails: the check cannot be made, so the safe answer. Cost if wrong: a stray ref blocks `done` until it is removed.
- `show <INI-ID>` leaves out a mission it cannot read, as `list` does; only `done` refuses on it.
- `ui::kind_word` reads `INI` in milestone 2, not 4: the rows of `list initiatives` need it.
- The check of an initiative in `mission new` runs at the start of `create`, so it also applies when a creation that stopped half way is resumed.
- `is_under_way` lives in `initiative.rs` of the CLI as an exhaustive match on `MissionState`, not in the model, to keep the change inside the mission's files.
- No `contract.md` or `notes.md` was written: this report and the commit messages are the record.

## Stopped on

Nothing. No file outside `touches` was needed, `view/model.rs` included: `waiting_missions` already counts an item that is no mission once.

## Notebook candidates

- None outside the mission.
