# Contract, MIS-0025

## Milestone 1: the waiting end (session.rs, shown.rs, run.rs)

| Requirement | Variants | Test |
| --- | --- | --- |
| `Ending` gains `Waiting`, serialized `waiting` | serde to and from `"waiting"` | `session/tests.rs::waiting_is_an_end_serialized_waiting` |
| `Waiting` is an end | replay Ended{Waiting}: end set, validate ok, state Ended | same test |
| a heartbeat after it is refused | heartbeat, and a second end, after Waiting: `SessionOver` | `session/tests.rs::a_heartbeat_after_waiting_is_refused` |
| `shown.rs` arm, text `waiting for an answer` | `show SES-…` text | `run_questions.rs::an_agent_that_asks_and_exits_ends_waiting` |
| end = pure function of how the agent stopped and the open questions of this session | exited 0 with open question → waiting; exited 3 with open question → waiting; exited with no question → exited code; exited with this session's answered question → exited; exited with another session's open question → exited; timed out with open question → timed out; interrupted with open question → interrupted | `run/tests.rs::the_end_is_waiting_only_for_an_agent_that_exited_with_an_open_question` |
| store read when the agent stops, before the end is written | the question is asked by the agent itself, so only a read after the stop sees it | `an_agent_that_asks_and_exits_ends_waiting` |
| `run` returns the agent's code in every case; `--json` status `"waiting"` | asked and exit 0 → code 0, status "waiting"; asked and exit 3 → code 3, status "waiting" | `an_agent_that_asks_and_exits_ends_waiting` |
| asks nothing, exit 0 → `exited 0` | text of show and JSON status 0 | `an_agent_that_asks_nothing_still_ends_exited` |

## Milestone 2: the role waits (run.rs)

| Requirement | Variants | Test |
| --- | --- | --- |
| refused while an open question of that role on that mission exists | `run` and `run --dry-run` | `an_open_question_refuses_its_role_on_its_mission` |
| names the oldest question, its first line and `minifactory question answer <QST>` | two open questions, the older named; multi-line text, first line only | same test |
| exit 1, one line, nothing written | `state_of` before and after, for both | same test |
| check after `fits`, before configuration | a broken configuration still gives the question refusal; not the coder's turn gives the turn refusal | same test (broken config); `a_question_does_not_block_another_role_or_mission` |
| another role on the same mission is not blocked | MIS-0001 in review, `run MIS-0001 reviewer` launches | `a_question_does_not_block_another_role_or_mission` |
| the same role on another mission is not blocked | `run MIS-0002 coder` launches | same test |
| answered → launches | `question answer` as the human, then `run MIS-0001 coder` | `an_answered_question_unblocks_its_role` |

## Milestone 3: the answers (run.rs)

| Requirement | Variants | Test |
| --- | --- | --- |
| previous session waiting → `MINIFACTORY_ANSWERS` = its questions in id order, one space | two questions | `the_next_session_gets_the_answers_once` |
| previous session not waiting → absent | the run after the answered one | same test |
| inherited value removed | `run` with `MINIFACTORY_ANSWERS=QST-0009`, no previous session → absent; with a waiting previous session → the right value | `an_inherited_answers_variable_never_reaches_the_agent`, `the_next_session_gets_the_answers_once` |
| `--dry-run` shows it when it would be set | text line and JSON; and absent otherwise (existing dry-run test, unchanged) | `the_next_session_gets_the_answers_once` |
| most recent previous by start time | ruling: ties broken by identifier | code reading |
