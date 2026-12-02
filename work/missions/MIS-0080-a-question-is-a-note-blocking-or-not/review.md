# MIS-0080 review

Reviewed head: 3483f63 (coder's work cdd48fb..3483f63). Lane `full`. While I reviewed, the branch gained ed7db15 (`MIS-0081 draft`, one new `mission.md`, no code); it is not part of this review and changes nothing reviewed.

Verdict: **valid**.

Blocking findings: none. Chores: none.

## Commands (at 3483f63)

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 486, cli e2e 739 (1 ignored), model 507, store 353, doc tests 3; 0 failures. Same counts as the report.
- `git diff --stat cdd48fb..3483f63`: 24 files, every one in `touches` or in the mission folder. No `Cargo.toml` or lock file changed.
- `cargo test -p minifactory-cli --test cli -- orchestrate run_questions` five times: 61 passed each time, 15 s, 16 s, 15 s, 15 s, 14 s.

## Checklist and covering tests

| Line | Covering test |
| --- | --- |
| 1 Old-shape ref: read, verify, answer, push, fetch | `store/questions.rs`: `a_question_ref_in_the_old_shape_reads_back_blocking_at_its_mission_with_no_links`, `an_answer_appended_to_an_old_question_reads_back_answered_and_verifies`, `an_old_question_pushed_to_an_authority_reaches_a_second_clone_untampered` (the commit is written by hand with exactly the eight keys) |
| 2 `Question::write` table, `ask` unchanged | `question/tests.rs`: `write_accepts_each_agent_at_its_mission_blocking_or_not`, `write_accepts_a_reviewer_at_the_project_and_the_human_at_the_project_or_a_mission`, `write_refuses_an_agent_at_another_mission`, `write_refuses_the_project_scope_to_author_coder_and_fixer`, `write_refuses_the_initiative_scope_to_everyone`, `only_an_agent_at_a_mission_can_block`, `write_refuses_an_agent_without_a_session_and_the_human_with_one`, `write_refuses_a_malformed_or_repeated_link`, `write_applies_every_text_and_option_rule_of_check`, `ask_is_a_blocking_question_at_its_mission_with_no_links` |
| 3 Serialization, `validate` | `a_written_question_serializes_what_it_holds_and_reads_back_equal`, `a_question_in_the_shape_before_the_base_reads_back_blocking_at_its_mission`, `validate_reports_a_stored_question_that_cannot_block` |
| 4 `run`, ending, `MINIFACTORY_ANSWERS` | `run/tests.rs`: `the_end_is_waiting_only_for_an_open_blocking_question_of_the_session`, `a_role_waits_on_a_blocking_question_only`, `the_answers_name_the_blocking_questions_of_the_waiting_session_only`; `run_questions.rs`: `an_agent_that_asks_only_non_blocking_questions_ends_exited_and_its_role_is_not_refused`, `a_non_blocking_then_a_blocking_question_ends_waiting_and_only_the_blocking_one_refuses`, `a_blocking_then_a_non_blocking_question_ends_waiting_and_names_the_blocking_one`; existing tests unchanged |
| 5 Queue and orchestrator stop | `queue/tests.rs`: `only_a_blocking_question_of_the_turn_leaves_the_mission_out`, `a_stop_beside_a_non_blocking_question_is_not_waiting_and_a_blocking_one_still_is` |
| 6 Agent `question ask` | `questions.rs`: `an_agent_with_no_new_option_asks_as_before_*`, `an_agent_records_blocking_false_and_true_as_asked`, `a_reviewer_asks_at_the_project_with_no_mission_and_no_blocking`, `the_project_scope_is_refused_to_author_coder_and_fixer_and_another_mission_to_all_four`, `a_question_that_cannot_block_is_refused_and_the_initiative_names_its_decision` |
| 7 Human `question ask` | `the_human_asks_at_the_project_and_at_a_mission_with_no_session_and_no_blocking`, `the_human_cannot_block_and_a_scope_or_link_that_names_nothing_fails`, `a_malformed_command_line_of_the_human_is_a_usage_error_that_writes_nothing`, `a_link_of_each_form_is_recorded_for_the_human_and_an_agent`, `a_refusal_moves_no_counter` |
| 8 JSON of `ask`, `answer` | `the_json_of_ask_holds_the_scope_blocking_and_links`, `answer_closes_a_non_blocking_question_and_refuses_each_agent` |
| 9 `status` order | `status.rs`: `a_non_blocking_question_waits_after_every_other_item_oldest_first`, `an_answered_non_blocking_question_is_not_listed`, `a_human_question_at_the_project_waits_with_the_non_blocking_ones` |
| 10 View | `view/tests.rs`: `a_running_mission_with_a_live_session_and_a_non_blocking_question_stays_running`, `the_same_mission_with_a_blocking_question_is_under_needs_you`, `a_mission_whose_agent_ended_stays_an_orphan_beside_its_non_blocking_question` |
| 11 `show`, `list questions` | `show_of_a_human_question_at_the_project_prints_project_a_dash_blocking_and_its_links`, `the_json_of_show_holds_blocking_links_and_scope`, `show_of_a_question_asked_before_the_options_prints_what_it_printed_and_blocking_true`, `list_questions_prints_project_and_a_dash_*` |
| 12 `notes` | `notes.rs`: `notes_lists_open_questions_among_the_live_notes_and_all_lists_the_answered_too`, `a_status_a_type_lacks_is_a_usage_error_*`, `a_question_row_is_*`, `the_json_of_a_question_has_blocking_as_a_boolean`, `blocking_keeps_the_questions_*`, `blocking_with_another_type_or_another_value_is_a_usage_error`, `scope_and_for_keep_the_questions_that_match`, `a_question_is_not_written_by_note_write_*` |
| 13 Preserved behaviour | Diff of existing tests below |
| 14 fmt, clippy, tests | Commands above |
| 15 Report maps lines | `report.md`, "Checklist, line by line" |

## What I tried to break

**Old stored questions read back blocking at their mission.** From a scratch crate depending on `minifactory-model` by path: the exact eight-key JSON deserializes with `mission` and `session` set, `blocking` true, no links, and `validate` returns `Ok`. Re-serialized, it gains only `"blocking":true`. The store tests cover the ref, its answer, push and fetch. Held.

**The table of who asks where (scratch crate, every role x every scope x `blocking`).** The four agents at their own mission are accepted with true and false. At another mission they get `NotItsMission`, and author, coder and fixer get `ProjectScope` at the project. The initiative is refused for everyone, naming DEC-0048. A reviewer at the project is accepted with false and gets `CannotBlock` with true. The human is accepted at a mission and at the project with false, gets `CannotBlock` with true and `HumanWithSession` with a session. An agent without a session is refused. For stored questions: blocking at the project, blocking by the human and an agent without a session are invalid; a non-blocking human question at a mission is valid; a coder at the project with false is valid (an accepted risk of the mission). Held.

**The human gate.** On the binary, in a scratch repository: `MINIFACTORY_ROLE=coder minifactory answer QST-0002 …` on a non-blocking human question exits 3 ("answer is a human gate"). The human's `answer` on a non-blocking question exits 0. `answerable` and `require_human` are unchanged by the diff. Held.

**The human asking.** `--scope project` and `--scope MIS-0001` exit 0, print `project -` or `MIS-0001 -`, and record no session, even with `MINIFACTORY_SESSION` set in the human's shell. `--blocking true` at either scope exits 1. These exit 2: no `--scope`, `--blocking maybe`, a link of no form. `--scope MIS-0099` exits 1. A blank text exits 1. Held.

**A non-blocking question never stops anything.** The diff checks `blocking` in every reader of open questions in `run.rs` (`session_ending`, `waiting_on`, `answers`). The queue and the orchestrator's stop reach questions only through `waiting_on` (`orchestrate/queue.rs:82`, `orchestrate.rs:1139`). The orchestrator's stop runs only when the ending is `Waiting`, and only a blocking question produces that ending. No other caller filters open questions: `grep -rn "QuestionState::Open\|waiting_on" crates/minifactory-cli/src`. Held.

**`status` and `notes`.** Three human questions and one answered on the binary: `status` lists the three open ones with `waits … open a-non-blocking-answer …` and `next minifactory answer …`. It drops the answered one and counts `waiting 3`, then `waiting 2`. `notes --all` prints `false` in the blocking column. Held.

**New tests against the code before the change.** Each tests commit (ca3f79b, 5e30a61, baad2ff, f6ff2fb, 19a9b4f) was checked out in a worktree outside the repository with its own build directory. Each compiled alone and the full suite ran there. The new tests that fail are those the report lists: 13 model and 5 store at ca3f79b, 11 e2e at 5e30a61, 3 e2e and 5 unit at baad2ff, 3 e2e and 3 unit at f6ff2fb, and 11 e2e at 19a9b4f. The tests that passed at once are the guards the report names.

## Process checks

- Tests before code: five tests commits each precede their code commit. The stubs in ca3f79b, 5e30a61 and 19a9b4f only parse or refuse; they implement nothing.
- Existing tests changed. `ask_refuses_the_human` was removed, as the mission allows. The `Some(...)` wrappings of `mission` and `session` in `questions.rs`, `run/tests.rs` and `model/question/tests.rs` change only the type. In the store test `a_refused_answer_writes_nothing` the issue variant is now `Note(HumanWithSession { .. })`, as the mission allows. The model test `a_stored_question_that_no_ask_makes_is_invalid` changes the same variant for the same human-with-session question, a case the mission's list does not name (note 1). The new pattern is no weaker: it names the variant and the session. The asking agent of `run_questions.rs` gains two variables, and the existing tests do not set them.
- Code rules: no `unwrap`, `panic` or `let _ =` was added outside tests. The match on `(QuestionState, bool)` is exhaustive with no `_`. `#[expect(clippy::too_many_arguments, reason = …)]` is used, not `allow`.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0080 review 1, note 1"
file = "crates/minifactory-model/src/question/tests.rs"
commit = "3483f63"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Checklist line 13, read literally, lists the store's human-role snapshot test as the only issue variant that may change. The model test `a_stored_question_that_no_ask_makes_is_invalid` also changes, from `NotAnAgent` to `Note(HumanWithSession { session })`, for the same stored question: a human with a session. The change is forced by the author check of DEC-0046 running first, the report names it, and the new assertion is as precise as the old one.

Nothing to do unless the human wants `NotAnAgent` kept for that case; one line in `check_stored`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0080 review 1, note 2"
file = "crates/minifactory-cli/src/notes.rs"
commit = "3483f63"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Milestone 5 and checklist line 11 ask for "a `path` line for each other" link "as `show` of a note does". Plain `show` of a note prints `paths <link>` (one line per link, key `paths`), and `show QST-0004` prints the same. Only the human form prints `path`. The two halves of the sentence disagree; the coder followed the existing note output (ruling in the report). Reproduced: `minifactory show QST-0004` printing `paths a.rs at <sha>` and `paths DRV-0001:a.rs`.

A human picks one word for notes and questions together; trivial either way.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0080 review 1, note 3"
file = "crates/minifactory-cli/src/shown.rs"
commit = "3483f63"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`show <QST-ID>` of a project-scope human question prints `mission project` and `session -`. Its JSON carries the strings `"mission":"project"` and `"session":"-"`, while the JSON of `question ask` gives `null` for both. A consumer of `show --json` must know `project` is not a mission identifier. The `scope` key already carries `project`. This is the coder's ruling; milestone 1 asks for the plain words, and the JSON of `show` is not specified.

A later mission could give `null` in `show --json` for both keys; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0080 review 1, note 4"
file = "crates/minifactory-cli/src/help.rs"
commit = "3483f63"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`minifactory --help` still lists `answer  Answer a question an agent asked` (`help.rs:31`). After this mission the human asks too. `answer --help` was updated in `cli.rs`; `help.rs` is outside `touches`, so the coder could not change it.

One string in a later mission that touches `help.rs`; trivial.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0080 review 1, note 5 (from the coder's report)"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "3483f63"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The orchestrator's stop names the question through `waiting_on`, which now keeps blocking questions only. A non-blocking question is never named there. That is correct, since it stops nothing, but it leaves the `None` branch ("the role waits for an answer") reachable only if a session ended `Waiting` without an open blocking question of its role and mission. Under this mission's rules that cannot happen.

Nothing to do now; a later mission that lets a question change `blocking` should revisit the branch.
```

## Notebook upkeep

Open notes whose file this mission touched: NB-0095, NB-0165, NB-0169, NB-0187, NB-0188, NB-0191, NB-0195, NB-0197, NB-0199, NB-0213, NB-0222, NB-0226, NB-0231, NB-0232, NB-0233, NB-0234, NB-0236, NB-0237, NB-0238, NB-0239. None is fixed or made obsolete by this mission. NB-0226 (waiting missions told by the `MIS-` prefix) still holds: `waiting_missions` keeps the prefix test and only adds the non-blocking filter. NB-0234 also still holds: `question ask` reuses `point_at` with the same refusal text.
