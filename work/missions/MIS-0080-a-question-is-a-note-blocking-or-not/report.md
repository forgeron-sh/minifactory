# MIS-0080 report

Complete: 15 of 15 checklist lines covered; format, lint and tests pass on the commit that adds this report (code unchanged since 93103f1).

Started from cdd48fb (MIS-0078 valid at review 1). Final checks: `cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets -- -D warnings` 0, `cargo test --workspace` 0: 486 (cli unit), 739 (cli e2e, 1 ignored), 507 (model), 353 (store) tests, no failure. `git diff --stat cdd48fb` lists files of `touches` and this folder only. No concurrency suite was touched, so none was repeated.

## What was built

1. Model (`question.rs`): `Question` gains `links` and `blocking` (serde default true) and `mission`/`session` become optional (skipped when none); `scope()`, `author()`, `Question::write`, `check_content`, `QuestionError::{Note, CannotBlock}`; `validate` reports a stored question that cannot block. CLI readers print `project` and `-` (`shown::mission_word`, `session_word`).
2. `question ask` (`question.rs`): `--scope`, `--link`, `--blocking`, the human asks; parsing and existence checks are those of `note write` (`parse_scope`, `parse_link`, `point_at`, `present` made `pub(crate)`). Help and guide follow.
3. `run.rs`: `waiting_on`, `session_ending` and `answers` keep blocking questions only; the queue and the orchestrator's stop follow through `waiting_on`.
4. `status.rs` and `view/model.rs`: `Waiting::non_blocking`; sort key `(non_blocking, since)`; a non-blocking question places no mission in NEEDS YOU, leaves an orphan row, and counts once on its own.
5. `notes.rs`, `cli.rs`, `read.rs`, `shown.rs`: `ListedType` (six types and question) for `notes --type`, `--blocking`, `Noted for Question`, JSON `blocking` as boolean; `show` of a question prints `blocking`, `scope`, `link about` lines and `paths`.

## Checklist, line by line

| Line | Tests | Evidence |
| --- | --- | --- |
| 1 old-shape ref | `store/questions.rs`: `a_question_ref_in_the_old_shape_reads_back_*`, `an_answer_appended_to_an_old_question_*`, `an_old_question_pushed_to_an_authority_*` (hand-written commit with exactly the eight keys; read, `verify`, answer, push, second clone, `tampered == []`) | 5 store tests failed on the stub ("missing field blocking"), pass |
| 2 `Question::write` | `question/tests.rs`: `write_accepts_*` (4 roles x true/false, reviewer project, human project and mission), `write_refuses_*` (other mission, project x3, initiative x5 actors, no session, human with session, links, text and option rules), `only_an_agent_at_a_mission_can_block`, `ask_is_a_blocking_question_*` | 13 failed on the stub; `only_an_agent_at_a_mission_can_block` passed at once (the stub always refuses with CannotBlock) |
| 3 serialization, `validate` | `a_written_question_serializes_*`, `a_question_in_the_shape_before_the_base_*`, `validate_reports_a_stored_question_that_cannot_block`, `a_stored_question_that_no_ask_makes_is_invalid` | failed on the stub, pass |
| 4 run, ending, answers | `run/tests.rs`: `the_end_is_waiting_only_for_an_open_blocking_question_of_the_session`, `a_role_waits_on_a_blocking_question_only`, `the_answers_name_the_blocking_questions_*`; `run_questions.rs`: three e2e tests (only non-blocking: `exited 0`, not refused; non-blocking then blocking and the reverse: waiting, refusal and `MINIFACTORY_ANSWERS` name the blocking one); existing tests unchanged | 3 e2e + 3 unit failed before the code |
| 5 queue and stop | `queue/tests.rs`: `only_a_blocking_question_of_the_turn_leaves_the_mission_out`, `a_stop_beside_a_non_blocking_question_is_not_waiting_*` | failed before the code |
| 6 agent `question ask` | `questions.rs`: `an_agent_with_no_new_option_asks_as_before_*`, `an_agent_records_blocking_false_and_true_as_asked`, `a_reviewer_asks_at_the_project_*`, `the_project_scope_is_refused_to_author_coder_and_fixer_and_another_mission_to_all_four`, `a_question_that_cannot_block_is_refused_and_the_initiative_names_its_decision` | failed on the stub (all but the first) |
| 7 human `question ask` | `the_human_asks_at_the_project_and_at_a_mission_*`, `the_human_cannot_block_and_a_scope_or_link_that_names_nothing_fails`, `a_malformed_command_line_of_the_human_is_a_usage_error_that_writes_nothing`, `a_link_of_each_form_is_recorded_*`, `a_refusal_moves_no_counter` (`state_of` equal around each refusal) | failed on the stub |
| 8 JSON, `answer` | `the_json_of_ask_holds_the_scope_blocking_and_links`, `answer_closes_a_non_blocking_question_and_refuses_each_agent` | failed on the stub |
| 9 `status` order | `status.rs`: `a_non_blocking_question_waits_after_every_other_item_oldest_first` (exact `waits` and `next` lines, `waiting 5`), `an_answered_non_blocking_question_is_not_listed`, `a_human_question_at_the_project_waits_*` | 3 failed before the code |
| 10 view | `view/tests.rs`: `a_running_mission_with_a_live_session_and_a_non_blocking_question_stays_running`, `the_same_mission_with_a_blocking_question_is_under_needs_you` (passed at once: guards behaviour), `a_mission_whose_agent_ended_stays_an_orphan_*`, `the_view_lists_a_non_blocking_question_after_what_is_newer` | 3 failed before the code |
| 11 `show`, `list questions` | `questions.rs`: `show_of_a_human_question_at_the_project_*`, `the_json_of_show_holds_blocking_links_and_scope`, `show_of_a_question_asked_before_the_options_*`, `list_questions_prints_project_and_a_dash_*` (passed at once: milestone 1 readers) | 3 failed on the stub |
| 12 `notes` | `notes.rs`: `notes_lists_open_questions_among_*`, `a_status_a_type_lacks_is_a_usage_error_*`, `a_question_row_is_*`, `questions_come_in_written_order_*`, `the_json_of_a_question_has_blocking_as_a_boolean`, `blocking_keeps_the_questions_*`, `blocking_with_another_type_or_another_value_*`, `scope_and_for_keep_the_questions_that_match`, `a_question_is_not_written_by_note_write_*` (passed at once: guard) | 8 failed on the stub |
| 13 preserved behaviour | see "Commits that changed tests" | full suite passes |
| 14 fmt, clippy, tests | commands above | exit 0 |
| 15 this report | | |

## Tests seen failing

Each tests commit compiled alone and was run before its code: ca3f79b (stub: struct shape and readers, `write` refuses, no serde defaults), 5e30a61 (options parsed and ignored), baad2ff and f6ff2fb (no stub: the existing binary), 19a9b4f (`ListedType` and `--blocking` parsed and ignored). Counts per commit are in `notes/notes.md`. Tests that passed at once and why: `only_an_agent_at_a_mission_can_block` (stub always refuses), `the_same_mission_with_a_blocking_question_is_under_needs_you`, `list_questions_prints_project_and_a_dash_*`, `a_question_is_not_written_by_note_write_*`, and the milestone 1 `ask_*` readers: they guard behaviour that did not change. No test guards a fix, so there is no old-code run.

## Commits that changed tests

- `ask_refuses_the_human` (`questions.rs`) removed in 5e30a61: the human asks; replaced by the human tests, whose assertions are new.
- Field comparisons `question.mission`/`question.session` wrapped in `Some` (`questions.rs`, `run/tests.rs`, `model/question/tests.rs`): type change only, assertion unchanged.
- The store test of a human-role question (`a_refused_answer_writes_nothing`) and the model test `a_stored_question_that_no_ask_makes_is_invalid`: the issue variant is `Note(HumanWithSession)` instead of `NotAnAgent` (one assertion each; a human-role question with a session is still refused at its creation).
- `show_of_a_human_question_*` (own new test): the human-form assertion said `session -`, the form prints `session: -`; corrected in the code commit 93103f1.

## Decisions where the mission left room

- A stored human question with a session reports `HumanWithSession` (the author check precedes the blocking check). If wrong: one issue variant.
- Refusal order of `question ask`: usage (2), session, text, model (scope rules before `CannotBlock`), scope existence, link existence. So a coder with `--scope project --blocking true` exits 3, a reviewer exits 1.
- `show` prints `mission project` and `session -` as text in plain and JSON (not null); `ask` JSON uses null. Non-entity links print as `paths` lines in plain (as `show` of a note) and `path` lines in the human form; `paths` appears only when there is one. Cost if wrong: a consumer wanting null or `path` lines.
- `answers` returns none, not an empty variable, when the waiting session asked no blocking question.
- The `--status` message for no type says "none of the note types has it" (was "six"). `ListedType` is a separate enum so `note write question` stays clap's refusal (exit 2).
- A non-blocking question keeps its `mission` in `status` lines and JSON; `Waiting::non_blocking` decides sorting, placing and counting.

## Assumptions that turned out false

- Milestone 1 says a compiling stub is not needed for the model; in fact the optional `mission`/`session` forced every reader to change, so the stub commit carries those mechanical readers.

## Not done

Nothing of the checklist. Out of scope items stay out: notebook import, role instructions, initiative, drive scopes, links on answers, caps, changing a question after asking.

## Notebook candidates

- `orchestrate.rs` calls `waiting_on` for its stop message; it needed no change, but a non-blocking question can never be named there (`crates/minifactory-cli/src/orchestrate.rs`, commit 8ab6dc1).
- `show` plain prints `mission project` for a project question, which reads as a mission name; `scope` carries the same word (`crates/minifactory-cli/src/shown.rs`, commit 93103f1).
