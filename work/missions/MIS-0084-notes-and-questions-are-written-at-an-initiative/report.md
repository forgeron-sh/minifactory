# MIS-0084 report

Complete: 13 of 13 checklist lines covered; format, lint and tests pass on 114ac80 (before this report's commit). The tests were run once on that commit; the concurrency tests of the `full` lane (store) ran inside that one run only, not several times in a row.

## What was built

**Milestone 1.** `NoteScope::Initiative(InitiativeId)` (serialized `{"initiative":"INI-0001"}`), `SessionPlace { mission, initiative }` in the model's `note.rs`, replacing `session_mission` in `check_scope`, `NoteBase::new`, the six `write` functions and `Question::write`. `check_scope` accepts the human and an agent whose place names the initiative, else `NoteError::NotItsInitiative`. `InitiativeScope` is gone, and the six `validate` accept an initiative scope. `Question` gains `initiative` (serde default, skipped when none), `scope()` gives `Initiative`, `validate` reports `QuestionError::TwoScopes`, and `Question::write` stores it and refuses `blocking` there with `CannotBlock`. CLI: `parse_scope` takes `project`, `MIS-ID` or `INI-ID`; `scope_text` prints the `INI-ID`; `place_of` reads the session mission's `initiative` under the lock.

**Milestone 2.** `check_scope_exists` (in the CLI's `note.rs`) replaces the mission-only existence check of `note write` and `question ask`: a missing initiative exits 1 naming `minifactory list initiatives`; `draft`, `done` and `abandoned` exit 1 naming the status. `NotItsInitiative` exits 3 for both commands. The bare word `initiative` is a usage error (exit 2) naming the three forms. Help text and `docs/getting-started.md` name the initiative.

**Milestone 3.** `notes --scope` shares the CLI's `parse_scope`. `shown::mission_word` is removed: a question's row, detail line and `mission` and `scope` JSON fields print `scope_text(question.scope())`. `notes::live_at` (the gather and sort of `notes`, factored out of `run`) feeds `links_of_initiative`, so `show <INI-ID>` and `initiative show` list `link <type> <ID> <status> <title>` after the `link mission` lines. `status` needed no change.

## Checklist

| line | tests | variants | evidence |
|---|---|---|---|
| 1 `check_scope` | `note/tests.rs`: `the_human_and_an_agent_at_its_missions_initiative_write_at_an_initiative`, `check_scope_gives_each_author_the_answer_it_had_at_the_project_and_at_a_mission` | human; 4 roles each with place naming INI-0001, INI-0002, none, no place; 5 authors at project, own mission, other mission, place with and without initiative | model: 528 pass |
| 2 six `write`, `Question::write`, `validate`, serde | `writing_applies_the_scope_rules_of_the_note_base` and the stored tests in each of `debt`, `defect`, `risk`, `plain_note`, `trap`, `alert`; `question/tests.rs`; `note/tests.rs` scopes test | per type: 4 roles at own initiative, at another, with a mission naming none; human; stored note at an initiative; JSON `{"initiative":"INI-0001"}` and round trip | model: 528 pass |
| 3 question | `question/tests.rs`: `write_accepts_each_agent_at_its_missions_initiative_and_the_human_at_any`, `a_question_at_an_initiative_never_blocks`, `..._is_stored_without_a_mission_and_reads_back_equal`, `a_question_of_the_shape_before_the_initiative_field_reads_back_with_none`, `a_stored_question_holding_a_mission_and_an_initiative_is_invalid`; `tests/store/questions.rs`: `a_question_at_an_initiative_is_stored_...`, the old-shape test now asserts `initiative == None` | 4 roles and the human; `blocking` true by agent and human; old shape with and without `mission` | model 528, store 364 pass |
| 4 `note write` at INI-0001 | `notes.rs`: `the_human_writes_each_type_at_an_active_initiative_...`, `each_agent_role_writes_each_type_at_its_missions_initiative`, `an_agent_is_refused_another_initiative_and_a_mission_that_names_none` | 6 types x human, 4 roles; exit 3 for another initiative, a mission naming none, a mission naming a draft one; line and JSON | e2e: 822 pass |
| 5 refusals | `notes.rs`: `a_write_at_a_missing_or_not_active_initiative_exits_1_and_moves_no_counter`; `questions.rs`: `a_question_at_a_missing_or_not_active_initiative_...`; `a_command_line_that_makes_no_sense_is_a_usage_error`; `a_question_that_cannot_block_is_refused_and_the_bare_word_initiative_is_a_usage_error` | INI-0099, draft, done, abandoned, human and agent; `initiative` and `INI-1` exit 2; `state_of` equal (via `fails` and `refused`), next write gets number 1 | e2e pass |
| 6 `question ask` | `questions.rs`: `the_human_and_each_agent_of_its_missions_initiative_ask_there_without_blocking`, `a_question_at_an_initiative_cannot_block`, `a_question_at_another_initiative_or_by_a_mission_naming_none_is_refused` | human and the four roles; JSON `mission` null, `scope` INI-0001; `--blocking true` exit 1; answer sets answered | e2e pass |
| 7 `notes --scope` | `notes.rs`: `notes_scope_names_an_initiative_and_keeps_its_notes_and_questions_only`, `scope_keeps_the_notes_at_that_scope_and_the_bare_word_initiative_is_a_usage_error` | INI-0001 lists trap, alert, question and none at project, a mission or INI-0002; scope field plain and JSON; `initiative` and `INI-1` exit 2 | e2e pass |
| 8 `list questions`, `show QST` | `questions.rs`: `list_questions_prints_the_initiative_where_a_project_question_prints_project`, `show_of_a_question_at_an_initiative_...` | project, initiative, mission question; plain, human form, JSON `mission` and `scope` | e2e pass |
| 9 `show INI-0001` | `initiatives.rs`: `show_of_an_initiative_lists_its_live_notes_and_open_questions_after_its_missions`, `a_note_written_at_an_initiative_is_still_listed_when_it_is_done` | live debt, trap, acknowledged alert, open question listed; obsolete debt, archived note, answered question, project, other-initiative and mission notes not; order of `notes`; JSON `links`; `initiative show` equal | e2e pass |
| 10 move and status | `notes.rs`: `a_reviewer_moves_a_debt_at_an_initiative_to_the_project`; `initiatives.rs`: `status_lists_a_raised_alert_and_an_open_question_at_an_initiative_with_no_mission` | reviewer move exit 0, scope project, second move exit 1; alert line, `next minifactory note acknowledge ALR-0001`, no mission in JSON | e2e pass |
| 11 preserved behaviour | the whole suite | see the list of changed tests below | all pass; `git diff --stat 897d26a HEAD` lists only files of `touches` and this folder |
| 12 fmt, clippy, tests | commands below | | pass |
| 13 this report | | | |

## Commands on the final commit (114ac80)

| command | result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warning |
| `cargo test --workspace --no-fail-fast` | cli unit 519, cli e2e 822 (1 ignored, as before), model 528, store 364, others 1 and 2; 0 failed |

## Tests run before the code

Milestone 1: tests commit 8e143df holds a stub (`check_scope` refuses every initiative write with `NotItsInitiative`, `validate` still refuses the scope with `InitiativeScope`, `Question::scope()` ignores `initiative`). Seen failing there (model, 17): the six `writing_applies_the_scope_rules_of_the_note_base`, the stored tests of `debt`, `defect`, `alert`, `plain_note`, `risk`, `trap`, `the_human_and_an_agent_at_its_missions_initiative_write_at_an_initiative`, and the four question tests that write, store or validate at an initiative. The store test `a_question_at_an_initiative_is_stored_...` was not run on the stub; it cannot pass there, since the write is refused. Two model tests of the same milestone passed on the stub: the preserved-answers test and the old-shape question test (they guard preserved behaviour), and `a_question_at_an_initiative_never_blocks`, which the stub's refusal satisfies by `CannotBlock`... it failed in the list above, so only the first two passed.

Milestone 2: ed4214e. Seen failing on the binary (5): `an_agent_is_refused_another_initiative_...` (exit 1 instead of 3), `a_write_at_a_missing_or_not_active_initiative_...` and its question twin, `a_question_at_another_initiative_or_by_a_mission_naming_none_is_refused`, `a_note_at_an_initiative_stays_when_it_is_done_...`. Passing already, because milestone 1 changed `parse_scope` and the model: the positive writes for the human and the four roles, the question asks, `a_question_at_an_initiative_cannot_block` and the reviewer move.

Milestone 3: 4b58dd3. Seen failing (6): `notes_scope_names_an_initiative_...`, `scope_keeps_...`, the two question readers, the two `show` of an initiative tests. `status_lists_a_raised_alert_...` passed already: it guards that `status` needs no change.

No old-code worktree run was made: no test guards a fix of existing behaviour.

## Existing tests changed

- Setup only (`session_mission` argument to `SessionPlace`): the six `*/tests.rs` of the note types, `question/tests.rs`, `note/tests.rs`, `tests/store/notes.rs`, `view/tests.rs`; `tests/cli/notes.rs` match arm `NoteScope::Initiative(initiative)`.
- Assertion replaced, named by the mission: model tests that expected `InitiativeScope` (now an accepted write or `NotItsInitiative`, the stored tests now `validate() == Ok`); the two scope serialization assertions of `note/tests.rs` (the `"initiative"` text became `{"initiative":"INI-0001"}`); `a_write_the_model_or_the_clone_refuses...` (case `--scope initiative` exit 1 DEC-0048 removed, `initiative` and `INI-1` added to the usage test); `a_question_that_cannot_block_...` (DEC-0048 exit 1 became exit 2); `a_malformed_command_line_of_the_human...` (two cases added); `the_generic_reads_and_note_moves_know_the_initiative_kind` (exit 2); `scope_keeps_the_notes_at_that_scope...` (DEC-0048 text became a usage error naming `INI-0001`). No assertion was weakened: each moved to the exit code and message the mission states.

## Decisions where the mission left room

- Stub for tests first: kept `InitiativeScope` in the stub commit only, removed in the code commit; why: the tests commit must compile and fail for the stated reason; if wrong: none, the final state has no trace.
- `SessionPlace` is built by `note::place_of` from the stored mission, read under the lock; a mission with no stored snapshot gives `initiative: None`.
- `check_scope_exists` covers mission and initiative in one function; the mission refusal and its text are unchanged.
- A question at an initiative has no `link initiative` line in its `show` (not asked); cost if wanted: one line in `read.rs`.
- `show <INI-ID>` reads every note ref (as `notes` does) on each call; a ref that cannot be read is left to `notes`, which names it as a stray.
- A mission created from a plan naming an initiative is the setup of the new end-to-end tests (`with_initiatives` in `tests/cli/common.rs`); `mission_of` is not used there.

## Assumptions that turned out false

None found. The mission's `touches` list `tests/cli/status.rs` nowhere, so the status test is in `initiatives.rs`.

## Not done

- The concurrency tests were not run several times in a row (one workspace run only).

## Notebook candidates

- `crates/minifactory-cli/src/question.rs`: `ask` keeps `place_of` per retry, one extra ref read each; no problem seen, noted only for the cost of reads under the lock (commit bae654a).
