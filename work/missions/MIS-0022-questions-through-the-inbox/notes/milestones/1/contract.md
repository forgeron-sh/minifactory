# Milestone 1 contract: the question in the model

| Requirement | Variants | Test (crates/minifactory-model/src/question/tests.rs) |
| --- | --- | --- |
| `EntityKind` gains `Question`, prefix `QST`, name `question`; `QuestionId` like the others | prefix, name, ALL, EntityId parse, QuestionId parse/print/next, bad forms | `the_question_kind_has_its_prefix_and_name`, `question_ids_parse_like_the_others` |
| Snapshot holds id, mission, session, role (agent), text, options, asked_at, answer | each agent role accepted; human terminal and via mcp refused | `a_question_is_asked_by_each_agent_role`, `a_human_does_not_ask` |
| text: one or more lines, not blank | one line, several lines accepted; empty, spaces, newlines only refused | `text_of_one_or_more_lines_is_accepted`, `blank_text_is_refused` |
| options: 0 to 9, non-blank single line, no two equal | 0 and 9 accepted; 10 refused; blank, spaces-only refused; `\n` and `\r` refused; two equal refused (adjacent and apart) | `zero_to_nine_options_are_accepted`, `ten_options_are_refused`, `a_blank_option_is_refused`, `an_option_with_a_line_break_is_refused`, `two_equal_options_are_refused` |
| One event `Answered { at, text }`; second answer refused; answer before asked_at refused; answer not blank | at = asked_at and later accepted; second answer refused; earlier refused; blank answer refused | `an_answer_is_accepted`, `a_second_answer_is_refused`, `an_answer_before_the_question_is_refused`, `a_blank_answer_is_refused` |
| State `open` without answer, `answered` with one | both states, state names | `each_state` |
| A stored snapshot breaking a rule is invalid | human role, blank text, ten options, answer before asked, blank answer | `a_stored_question_that_no_ask_makes_is_invalid` |

Ruling: options compared exactly (byte-equal), not after trimming; why: "no two equal" read literally; if wrong: `yes` and `yes ` both accepted.
Ruling: a blank answer is refused by the model too (the snapshot says "the answer's text (not blank)"); the CLI refuses it before writing.
