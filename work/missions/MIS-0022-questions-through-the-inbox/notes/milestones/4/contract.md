# Milestone 4 contract: inbox and read commands

| Requirement | Variants | Test |
| --- | --- | --- |
| inbox lists an open question with `waits for an answer`, its mission and first line, ordered by asked_at among decisions and missions | between older decision and newer draft; text and JSON | `inbox.rs::an_open_question_waits_between_older_and_newer_items` |
| answered question not listed | after answer; text and JSON | `inbox.rs::an_answered_question_leaves_the_inbox` |
| two questions in asking order | two | `inbox.rs::two_questions_in_their_asking_order` |
| `list questions --where state=open|answered`, `--where mission=` | each filter value; unknown filter refused | `questions.rs::list_filters_by_state_and_mission` |
| `show QST` text, options numbered from 1, session, mission, answer and time | open and answered; text and JSON | `questions.rs::show_an_open_and_an_answered_question` |
| `log QST` question and answer as events | open and answered | `questions.rs::log_gives_the_question_and_its_answer` |
| `board` questions section with state | open and answered; none; text and JSON | `questions.rs::board_lists_the_mission_questions` |
| reads write nothing | every read | `questions.rs::reading_questions_writes_nothing`, `inbox.rs::inbox_with_questions_writes_nothing` |
| existing inbox tests keep their assertions | — | unchanged |
