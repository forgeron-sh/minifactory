Complete: 9 of 9 checklist lines covered; format, lint and tests pass on 354987f.

## What was built

**Milestone 1.** `minifactory_model::Ending::Waiting`, serialized `waiting`; `shown.rs` prints it `waiting for an answer`. `run::session_ending(ended, session, questions)` is the pure decision: an agent that exited with an open question of its own session ends `Waiting`, whatever its code; otherwise the old `ending`. `run` reads the questions after the agent stops and before writing the end, returns the agent's code as before, and gives `"status": "waiting"` in JSON.

**Milestone 2.** `run::waiting_on(questions, mission, role)` returns the oldest open question of that role on that mission, by `(asked_at, id)`. `run` checks it after `fits` and before the configuration, for a launch and a dry run, and refuses with one line: `cannot run MIS-0001 as coder: the coder waits for the answer to QST-0001: <first line>; fix: minifactory question answer QST-0001 <TEXT>`.

**Milestone 3.** `run::ANSWERS_VAR` (`MINIFACTORY_ANSWERS`) and `run::answers(sessions, questions, mission, role)`: the questions of the role's latest session on the mission, by `(started_at, id)`, in identifier order, when that session ended `Waiting`. `run` sets the variable then, and removes it from the agent's environment otherwise. `--dry-run` adds the line `environment: MINIFACTORY_ANSWERS=…` and the JSON key only when it would be set.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Asks and exits → `waiting`, `waiting for an answer` in `show`, `"waiting"` in JSON; asks nothing → `exited` | `tests/cli/run_questions.rs`: `an_agent_that_asks_and_exits_ends_waiting`, `an_agent_that_asks_nothing_still_ends_exited` | exit 0 and 3 after asking; stored end, `show` text, JSON status, `list sessions`; no question → `exited 0` | the first failed on 91fb09a (status not `waiting`); the second passed there, as it guards preserved behaviour; both pass on 354987f |
| End decided per case | `src/run/tests.rs`: `the_end_is_waiting_only_for_an_agent_that_exited_with_an_open_question` | exited 0, 3, and by TERM with an open question; exited with none; with this session's answered question; with another session's open question; timed out and interrupted with an open question | failed on 91fb09a (stub); passes on 354987f |
| Model: `Waiting` is an end, heartbeat after it refused | `minifactory-model/src/session/tests.rs`: `waiting_is_an_end_serialized_waiting`, `a_heartbeat_after_waiting_is_refused` | serde both ways; replay, `validate`, state `ended`; a heartbeat and a second end after it | pass on 91fb09a, where the variant had to be declared for the tests to build and `apply` takes any end; pass on 354987f |
| `run` and `--dry-run` refused: exit 1, one line naming the question and `minifactory question answer <QST-ID>`, nothing written | `an_open_question_refuses_its_role_on_its_mission`; unit `a_role_waits_on_its_oldest_open_question_on_its_mission` | launch and dry run; with a valid and a broken configuration (the check precedes it); two open questions, QST-0001 named, not QST-0002; multi-line text, first line only; `state_of` equal; agent not launched. Unit: older by `asked_at` with a higher id; same second; answered, other role and other mission ignored | failed on 94bd084; passes on 6eb3a8d |
| Not another role on the mission, not the role on another mission; answer unblocks | `a_question_does_not_block_another_role_or_mission`, `an_answered_question_unblocks_its_role` | `run MIS-0002 coder`; MIS-0001 taken to review, `run MIS-0001 reviewer`; `question answer` as the human, then `run MIS-0001 coder` launches and ends `exited 0` | the first passed on 94bd084 (it guards the narrowness of the block); the second failed there; both pass on 6eb3a8d |
| `MINIFACTORY_ANSWERS` after a waiting session, none otherwise and never inherited | `the_next_session_gets_the_answers_once`, `an_inherited_answers_variable_never_reaches_the_agent`; unit `the_answers_are_those_of_the_previous_session_when_it_waited` | two questions answered in reverse order → `QST-0001 QST-0002`, even with `QST-0009` inherited; dry run text and JSON; the next run (previous exited) and its dry run have none; inherited with no previous session → none. Unit: latest session waited, other role, other mission, waiting followed by exited, same-second start, timed out, interrupted, no session | both end-to-end tests failed on 4c623c8; pass on 354987f |
| Preserved: exit code per ending; existing `run`, `run_sessions`, `questions` tests unchanged | whole suite | — | `git diff a65ce6e HEAD` touches no existing test assertion; all pass |
| fmt, clippy, tests; `run` end-to-end five times | commands below | — | all pass |
| Report maps each line | this table | — | — |

## Commands on the final commit (354987f)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo test --workspace` | CLI 96 unit + 251 end-to-end, model 236, store 150 + 1 + 2 doctests: 0 failed |
| `cargo test -p minifactory-cli --test cli run` (70 tests: `run`, `run_sessions`, `run_questions`), five times | 70 passed, 0 failed, on each of the 5 runs |

## Tests run against the code before the change

Each tests commit is the old-code run.
- 91fb09a: 1 of 2 end-to-end and the unit test fail; the passing ones are listed above.
- 94bd084: 2 of 3 fail.
- 4c623c8: 2 of 2 fail.

## Commits that changed tests

No existing test was changed. `tests/cli/main.rs` gains the `run_questions` module. The unit tests of `waiting_on` and `answers` were added with the code of milestones 2 and 3, not before it: the end-to-end tests of their tests commits are the ones that failed first.

## Decisions where the mission left room

| Ruling | Why | Cost if wrong |
| --- | --- | --- |
| `session_ending` wraps the existing `ending` | `each_way_run_ends_gives_its_ending` stays as it is | none |
| Questions that cannot be listed when the agent stops: one warning, the end recorded as without a question | once a session exists no failure stops `run` | a session that asked is recorded `exited`; milestone 2 still blocks the role |
| A store that cannot list questions or sessions refuses the launch | launching blind could start a role that waits | a store fault blocks `run` |
| The refusal's fix reads `minifactory question answer QST-… <TEXT>` | the command needs the answer | none: it holds the command the mission names |
| The previous session is the latest by `(started_at, id)` | start times are in seconds and ids are allocated in order | none in practice |
| The dry run adds a second `environment:` line only when the variable is set | the existing dry-run output stays unchanged | consumers of the dry run see a new line |
| `Waiting` printed with no exit code in `show` | the mission names the text `waiting for an answer`, and `run` returns the code | the code of a waiting session is not recorded |

## Assumptions that turned out false

None.

## Not done, and why

The pull request is not opened: this session's rules forbid opening one without an explicit request from the user. The branch `claude/mis-0025-run-questions` is pushed.

## Notebook candidates

- `crates/minifactory-cli/src/run.rs`: `run` reads every session and every question of the store at each launch; fine at today's sizes, worth an index later (354987f).
