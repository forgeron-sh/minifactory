# Milestone 3 contract: asking and answering

| Requirement | Variants | Test (crates/minifactory-cli/tests/cli/questions.rs) |
| --- | --- | --- |
| `question ask` by an agent with a live session of its role creates a question on the session's mission, prints the id; `--json` id, mission, session | each agent role; with and without options; text and JSON | `ask_creates_a_question_on_the_session_mission_for_each_role`, `ask_with_options_records_them` |
| refuse the human, one line saying a human decides and does not ask | human | `ask_refuses_the_human` |
| refuse MINIFACTORY_SESSION unset, malformed, unknown | three | `ask_refuses_without_a_known_session` |
| refuse ended, lost, other role session | ended, lost, each other role | `ask_refuses_a_session_that_is_not_live_or_not_its_role` |
| refuse each field rule | blank text, ten options, blank option, line break, two equal | `ask_refuses_each_field_rule` |
| each refusal: exit 1, one line, state_of unchanged | all of the above | checked in each test |
| `question answer` by the human records answer, prints id and state | text and JSON | `answer_records_the_answer` |
| refuse author, coder, reviewer, fixer | four | `answer_refuses_each_agent_role` |
| refuse answered question naming when | answered | `answer_refuses_an_answered_question_naming_when` |
| refuse unknown question; blank answer | unknown, malformed id, blank, spaces | `answer_refuses_an_unknown_question_and_a_blank_answer` |
| under the store lock, push nothing | no remote change | `ask_and_answer_push_nothing` |
