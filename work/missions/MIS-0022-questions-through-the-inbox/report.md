Complete: 10 of 10 checklist lines covered; format, lint and tests pass on b7ea4a5.

## What was built

**Milestone 1, model.** `EntityKind::Question` (prefix `QST`, name `question`), `QuestionId` and `EntityId::Question`. The new module `minifactory_model::question` has:
- `Question`, with `id`, `mission`, `session`, `role`, `text`, `options`, `asked_at` and `answer`;
- `Answer { text, at }`;
- `QuestionEvent::Answered { at, text }`;
- `QuestionState` (`open`, `answered`);
- `QuestionError` for the field rules, with `MAX_OPTIONS = 9`.

`Question::check` holds the rules on who asks and what. `Question::ask` applies them. `Snapshot::apply` refuses:
- a second answer (`Refusal::QuestionAnswered`, naming when);
- an answer earlier than `asked_at` (`Refusal::AnswerBeforeQuestion`);
- a blank answer (`Refusal::BlankAnswer`).

`validate` checks the same rules on a stored snapshot.

**Milestone 2, store.** Questions are stored at `refs/minifactory/questions/QST-NNNN` with the counter `counters/questions`. `Stored for Question` creates a question as it is asked, with no answer. `Question` arms were added to:
- the snapshot identity of `read`;
- sync's tamper and counter checks;
- `mission_of`, which returns `None`, as for sessions;
- every exhaustive match in the CLI (list, show, log, search);
- the `unreachable!()` arm of `tests/store/group.rs`.

**Milestone 3, commands.** `crates/minifactory-cli/src/question.rs` (`cli::QuestionCommand`) has two commands.
- `question ask` takes `<TEXT>` and `--option` up to nine times. It refuses the human, then reads `MINIFACTORY_SESSION` (`run::SESSION_VAR`, read only). Before the lock, it checks the field rules. Under the lock, it requires a session that exists, has no end and runs the actor's role, and only then allocates and writes.
- `question answer <QST-ID> <TEXT>` is a human gate through `require_human`. It refuses a blank answer before the store is opened. Under the lock, it refuses an unknown question and an answered one, naming the time of the answer in UTC.

Neither command pushes.

**Milestone 4, reads.**
- `inbox` lists open questions with `waits for an answer`, their mission and their first line. The `waiting` helper gained an `own` closure, so a question is ordered by `asked_at` rather than by its commit time. Its JSON item adds `mission`.
- `list questions` accepts `--where state=open|answered` and `--where mission=<MIS-ID>` (`read::Filter`). Its rows carry `shown::question_detail`.
- `show QST-…` prints `shown::question_lines`: session, role, mission, the options numbered from 1, and the answer with its time. It links to the mission and the session.
- `log` names `created` and `answered`.
- `board` ends with a `questions` section, or `questions: none`, and its JSON has a `questions` array.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Model accepts text, 0–9 options, agent role; refuses blank text, ten options, blank option, line break, two equal, human | `minifactory-model/src/question/tests.rs`: `a_question_is_asked_by_each_agent_role`, `a_human_does_not_ask`, `text_of_one_or_more_lines_is_accepted`, `blank_text_is_refused`, `zero_to_nine_options_are_accepted`, `ten_options_are_refused`, `a_blank_option_is_refused`, `an_option_with_a_line_break_is_refused`, `two_equal_options_are_refused`, `a_stored_question_that_no_ask_makes_is_invalid` | 4 agent roles; human terminal and via MCP; empty, spaces and newline-only text; 0..=9 and 10 options; empty, spaces and tab options; `\n`, `\r\n`, `\r` and a leading newline; equal options adjacent and apart | The refusal tests failed on 8cea0ce. The two acceptance tests passed there, because the stub accepts everything. All pass on 6dfcc33 |
| One answer accepted, second and earlier refused; state open then answered | `an_answer_is_accepted`, `a_second_answer_is_refused`, `an_answer_before_the_question_is_refused`, `a_blank_answer_is_refused`, `each_state` | answer at `asked_at` and later; a second answer, the same and a different one; earlier by 1 s; blank; both states, their names and `parse_state` | Failed on 8cea0ce; pass on 6dfcc33 |
| Store creates, reads, replays, lists, answers, syncs; snapshot = replay; refused answer writes nothing | `minifactory-store/tests/store/questions.rs`: `a_question_lives_at_its_ref_and_its_counter`, `allocate_create_answer`, `a_creation_is_an_asking`, `questions_are_listed_with_their_strays`, `a_refused_answer_writes_nothing`, `a_question_reaches_a_second_clone_through_sync` | ref and counter, `named` both ways; read, replay, verify, history, log, list; misnamed and other-entity strays; refused: second answer (2 forms), earlier, blank, no creation, human creation; sync of the ref and the counter | Did not build on 6fcca70; 6/6 pass on 3c7ff3c and 5 runs in a row |
| `question ask` by a live session of its role creates the question and prints its identifier; refuses the human, unset/malformed/unknown variable, ended/lost/other-role session, each field rule; exit 1, one line, `state_of` unchanged | `minifactory-cli/tests/cli/questions.rs`: `ask_creates_a_question_on_the_session_mission_for_each_role`, `ask_with_options_records_them`, `ask_refuses_the_human`, `ask_refuses_without_a_known_session`, `ask_refuses_a_session_that_is_not_live_or_not_its_role`, `ask_refuses_each_field_rule` | 4 roles × text and `--json`, mission taken from a session on MIS-0002, not MIS-0001; 2 and 9 options; unset; `SES-1`, `MIS-0001`, `""` and `ses-0001`; `SES-0009`; ended; lost; author, reviewer and fixer on a coder session; 7 field cases | 11/11 failed on 513eb3f; pass on 0f1f780. Each refusal goes through `refused()`, which asserts exit 1, one line and `state_of` unchanged |
| `question answer` by the human records the answer; refused for each agent role, answered (naming when), unknown, blank | `answer_records_the_answer`, `answer_refuses_each_agent_role`, `answer_refuses_an_answered_question_naming_when`, `answer_refuses_an_unknown_question_and_a_blank_answer`, `ask_and_answer_push_nothing` | text and `--json`, multi-line answer; author, coder, reviewer, fixer; a second answer, different and the same, with the UTC time printed by the first; `QST-0009` and `QST-1`; `""`, spaces, newline; authority refs unchanged | Failed on 513eb3f; pass on 0f1f780 |
| `inbox` lists an open question with `waits for an answer`, in asking order, drops it once answered, text and JSON | `minifactory-cli/tests/cli/inbox.rs`: `an_open_question_waits_between_older_and_newer_items`, `an_answered_question_leaves_the_inbox`, `two_questions_in_their_asking_order`, `inbox_with_questions_writes_nothing` | between DEC-0001 (older) and MIS-0002 (newer); `since` = `asked_at`; only the first line shown; gone after the answer; two questions whose asking order is the reverse of their numbers | `an_open_question…` and `two_questions…` failed on 75d6fbc. The other two passed there, because no question was listed yet: they guard the drop and the read-only behaviour. All pass on b7ea4a5 |
| `list questions` with each `--where` filter, `show`, `log`, `board`: options and answers, text and JSON, write nothing | `questions.rs`: `list_filters_by_state_and_mission`, `show_an_open_and_an_answered_question`, `log_gives_the_question_and_its_answer`, `board_lists_the_mission_questions`, `reading_questions_writes_nothing` | no filter; `state=open` and `state=answered`; `mission=` for MIS-0001, MIS-0002 and MIS-0003 (none); refused filters `state=closed`, `mission=MIS-1`, `role=coder` and `mission`; open and answered under `show`, `log` and `board`; a board without questions; 12 reads compared with `state_of` | 4 of 5 failed on 75d6fbc. `log_gives…` passed there, because `log` got its arm in milestone 2. All pass on b7ea4a5 |
| Preserved behaviour; the four MIS-0024 paths untouched | the whole suite; `git diff --stat 9ad1a88 HEAD -- crates/minifactory-cli/src/run.rs crates/minifactory-cli/src/run crates/minifactory-cli/src/session.rs crates/minifactory-cli/tests/cli/run_sessions.rs` | — | The diff is empty for those paths. The only existing test changed is `group.rs` (setup only). All existing tests pass on b7ea4a5 |
| fmt, clippy, tests; code rules; sync and race 5 times | commands below | — | all pass |
| Report maps each line | this table | — | — |

## Commands on the final commit (b7ea4a5)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warning |
| `cargo test --workspace` | model 234, store 150 (+1 and 2 doctests), CLI 233 + 81 unit: all pass, 0 failed |
| store `sync` and `questions` tests (18), and CLI `sync` and `race` tests (24), five times in a row | 18 + 24 passed on each of the 5 runs |

## Tests run against the code before the change

Each milestone's tests commit is the old-code run.
- **8cea0ce (milestone 1).** 13 of 17 tests fail. The 4 that pass check declarations in that commit (kind, identifier) or acceptances that the stub already gives (agent roles, 0–9 options).
- **6fcca70 (milestone 2).** The store tests do not build: no `Question` arms and no `Stored for Question`. MIS-0020 did the same.
- **513eb3f (milestone 3).** 11 of 11 fail.
- **75d6fbc (milestone 4).** 6 of 9 fail. The 3 that pass are explained in the table.

At the commits of milestones 1 and 2, only the crates below the change build: the store's and the CLI's arms come with milestone 2's code.

## Commits that changed tests

6fcca70 adds `EntityId::Question(_)` to the `unreachable!()` arm of `tests/store/group.rs`. This is setup only. 75d6fbc makes four helpers of `questions.rs` (`now`, `session`, `ask`, `read`) `pub`, so `inbox.rs` can share them. That file is this mission's own. No existing assertion changed.

## Decisions where the mission left room

| Ruling | Why | Cost if wrong |
| --- | --- | --- |
| Options are compared byte for byte | "no two equal" read literally | `yes` and `yes ` are both accepted |
| A stale session, with no end, may ask | the mission requires only a session with no end | a silent session can still file a question |
| Field rules are checked before the lock and the counter, and the session after the lock | a refusal must leave `state_of` unchanged, the counter included | none |
| The first answer's output gives its time (`QST-… answered  answered at <UTC>`), and the refusal of a second answer names the same time | "naming when it was answered" | none |
| `--where mission=` applies to questions only | the mission asks it of `list questions` | other kinds lack the filter |
| `search` without `--type` still reads five kinds; questions are searched with `--type questions` | sessions were left out the same way, and the mission does not mention search | a question's text is not found by a plain search |
| A question created with an answer is stored open | the creation is the asking, as `Session` | a malformed creation is accepted silently |

## Assumptions that turned out false

None.

## Not done, and why

- The pull request is not opened. The session's rules forbid opening one without an explicit request from the user, so the branch `claude/mis-0022-questions` is pushed and waits for that request.

## Notebook candidates

- `crates/minifactory-cli/src/search.rs:16`: `KINDS` leaves out sessions and questions, so `search <TEXT>` with no `--type` does not find a question's text (b7ea4a5).
- `crates/minifactory-cli/tests/cli/common.rs:41`: `minifactory()` removes `MINIFACTORY_ROLE` but not `MINIFACTORY_SESSION`. A test run inside a `run` session inherits it. `questions.rs` removes it itself (b7ea4a5).
