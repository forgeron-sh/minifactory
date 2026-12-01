Complete: 15 of 15 checklist lines covered; format, lint and tests pass on a7a9877 (the commit before the report commit; the report adds no code).

## What was built

Milestone 1: `EntityKind::Debt` (`DBT`, `debt`, eighth in `ALL`), `DebtId` from `numbered_id!`, `EntityId::Debt`, `WorkItemId` refuses it, `state_names(Debt)` is `open`, `fixed`, `obsolete`. A `Debt` arm of its own, no `_`, in `layout.rs` (folder `debts`), `transport.rs` (no tampering finding, `counter_moved_back::<DebtId>`, no mission), `group.rs`, and the CLI's `read.rs`, `search.rs`, `logs.rs`. `show`, `log` (and the unreachable `list` and `search` arms) fail with "debts are not kept in the store yet"; `logs` joins the "only a session or a mission has a log" refusal.

Milestone 2: `note.rs` with `NoteBase`, `NoteScope`, `NoteAuthor`, `NoteLink`, `Priority`, `Effort`, `NoteError`, `check_line`, `check_body`, `check_links`, `check_scope`, `MAX_BODY_BYTES = 2048`. `EntityId` is now serialized as its text (needed by `NoteLink::Entity`).

Milestone 3: `debt.rs` with `Debt`, `DebtStatus`, `FixClaim`, `StatusRecord`, `Debt::write`, `Snapshot::validate`; `SnapshotIssue::Note*` variants name the note by `EntityId`.

Milestone 4: `DebtEvent` (four events with `by` and `at`) and `Snapshot::apply`; `Refusal::Note*` variants name the note by `EntityId`.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| 1 `DBT-0042`, kind, `ALL`, work item, states | `id/tests.rs` `a_debt_identifier_*`, `a_debt_is_no_work_item`; `flow/tests.rs` `a_debt_has_the_states_*` | parse, print, bad forms, `ALL` is 8, serde | failed to compile before the code (names `DebtId`), pass after |
| 2 store refs | `tests/store/objects.rs` `ref_names_are_exactly_those_of_dec_0009` | entity ref, counter ref, `named` on both, folder, misplaced ids | pass |
| 3 CLI refusals | `tests/cli/read.rs` `show_of_a_debt_*` (text and json), `log_of_a_debt_*`, `logs_of_a_debt_*` | three commands | pass |
| 4 preserved behaviour | whole suites; `a_debt_ref_does_not_change_*` | `log`, `list`, `search` with a hand-made debt ref | assertions of existing tests unchanged; only the `group.rs` arm and `objects.rs` rows added; diff is inside `touches` |
| 5 exhaustive matches | `cargo clippy --workspace --all-targets -D warnings` builds | every match | `git diff` has no added `_ =>` |
| 6 `note.rs` names no Debt | `grep -in debt crates/minifactory-model/src/note.rs` | prints nothing | run on the final commit |
| 7 title and body | `note/tests.rs` `a_title_*`, `a_body_*` | blank forms, control forms, 120/121 chars incl. multibyte, 2048/2049 bytes, `\r`, escape, NUL, `\n`, `\t` | pass |
| 8 links | `note/tests.rs` `a_code_or_drive_path_*`, `a_commit_*`, `two_equal_links_*`, `the_base_refuses_a_link_to_the_note_itself`; `debt/tests.rs` `a_debt_cannot_link_to_itself_*`, `a_stored_debt_that_links_to_itself_*` | Code and Drive, each path issue, commit 6/7/40/64/65, uppercase, non-hex | pass |
| 9 priority and effort | `note/tests.rs` `every_priority_*`, `every_effort_*`, `a_property_value_outside_*`; `debt/tests.rs` JSON test | every value; `xs`, `Xs`, `huge`, `critical`, empty, ` high`; also serde | pass |
| 10 author | `note/tests.rs` `an_agent_has_a_session_*`; `debt/tests.rs` writing and validate tests | four agent roles, human, with and without session | pass |
| 11 scope at writing | `note/tests.rs` five scope tests; `debt/tests.rs` `writing_applies_the_scope_rules_*` | five roles x own mission, other mission, project, initiative (DEC-0048 in the message) | pass |
| 12 `FixClaimed` | `debt/tests.rs` `a_fix_claim_is_accepted_*`, `a_fix_claim_links_*` | five roles; Code, FIX, MIL accepted; Drive and the six other kinds refused | pass |
| 13 `Fixed`, `Obsoleted`, `MovedToProject` | `fixed_obsolete_and_moved_*`, `an_obsolete_reason_*`, `moving_a_project_debt_*` | five roles x three events; blank, break, long reason; project scope | pass |
| 14 fixed and obsolete debts, time, equality | `only_an_open_debt_*`, `an_event_before_the_time_written_*`, `a_refused_event_leaves_*` | two statuses x four events; four events before, same second | pass |
| 15 `validate` | `debt/tests.rs` `a_stored_*`, `a_debt_with_no_priority_*`, JSON tests, `replaying_a_claim_then_a_fix_*` | every case of milestone 3 | pass |

Line "cargo fmt, clippy, test pass" and "the report maps": see the next section and this table.

## Commands on the final commit

| Command | Result |
| --- | --- |
| `cargo fmt --all` | no change after the last commit |
| `cargo clippy --workspace --all-targets -- -D warnings` | passes |
| `cargo test --workspace` | all pass: model 359, store 476, CLI 659 (1 ignored, as before), others 307, 1, 2; 0 failed |

## Tests run against the code before the change

The new tests name items that did not exist, so each tests commit fails to compile on the code before it, which is the failure they show. I did not run a separate worktree: no new test guards a fix. The one new test that already passed once it compiled is `a_debt_ref_does_not_change_*`, which guards preserved behaviour.

## Commits that changed tests

The milestone 1 code commit changes one assertion of my own new test (`show_of_a_debt_*`): `--json` prints the failure on stdout, so the empty-stdout assertion applies to the text form only. The `group.rs` arm and `objects.rs` rows are the changes the mission allows.

## Decisions where the mission left room

- Tests commits do not compile alone (the tests name the new items; a stub would be the code). Cost if wrong: a reviewer wants stubs.
- `validate` refuses a fixed debt whose record holds a reason. Cost if wrong: a rule the mission did not list.
- `EntityId` gains serde through its text, in `id.rs` (inside `touches`). Cost if wrong: `NoteLink` needs its own text form.
- `apply` checks time, then role, then status, then the event's own rules. Cost if wrong: a case with two faults names another one first.
- `Refusal` and `SnapshotIssue` variants are `Note*`, naming the note by `EntityId`.
- `Debt::write` has ten parameters, as the mission lists them; `#[expect(clippy::too_many_arguments)]` with a reason.
- Milestone 3's code commit has a stub `apply`; milestone 4 replaces it.

## Assumptions that turned out false

None found. The `NumberedId` doc "seven" became "eight".

## Not done, and why

Nothing in the mission's scope. The pull request is left to the orchestrator.

## Notebook candidates

None.
