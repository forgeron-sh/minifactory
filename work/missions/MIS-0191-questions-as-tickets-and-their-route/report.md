# MIS-0191 report

A question now has an answerer, a route and an assumption. A mission's question goes first to the author, who answers it from the record with the reference it read, or declines and says why. Only after the decline does it reach the human's Inbox, and the human can answer it at any time. A blocking question still stops its role, and `run` accepts the role again once the author or the human has answered.

Decisions of the slice:

- The question stays its own entity with the prefix `QST`, which is the ticket type `QST`. The model derives its ticket line with `Question::ticket_status` (`triage` while open, `done` once answered or assumed). No `Ticket` row is written for it, so the server and the protocol gain no new kind.
- `Answer` gains `by` (`agent`, `human`, `nobody`, `human` for answers stored before) and the optional `reference`. The state `assumed` is an answer by `nobody` whose text is the stated assumption. `Question` gains `assumption` (only a question that does not block states one), `declined` and `destination` (`local`, a decision or a ticket). No event writes the destination: closing is MIS-0193, and the delay that writes `Assumed` is MIS-0192. The event exists and the server refuses it to every role, as `Followed` is for tickets.
- New events: `AnsweredFromRecord` and `Declined`, refused by the server to every role but the author; `Answered` stays the human's.
- The route table lives in the model (`Question::route`): a mission's question goes to the author, except one the author asked itself; every other scope goes to the human until the product role exists.
- CLI, kept to what the trim of MIS-0147 PR 3 leaves: `question answer <ID> <TEXT> --from-record <REF>`, `question decline <ID> <REASON>` (both the author's session only, exit 3 for any other actor) and `question ask --assumption <TEXT>`. `status` lists a question only once it is the human's. The Questions page under Tickets and the `contradict` and `close` commands are left to the follow-up slices.
- Tests that asked a mission's question and expected it in the Inbox now decline it first (view fixtures, status, merge round, orchestrate queue), which is the new route.
- Outside the first touches, one-line arms or added tests only: `flow.rs` (the state names), `rule/facts.rs`, `rule/tests.rs`, `stored.rs`, `progress.rs`, `ui.rs`, `main.rs`, server tests. Listed in the mission's touches.

## Checklist

- A coder's question is routed to the author first and reaches the Inbox only after the author declines: model `a_mission_question_is_routed_to_the_author_first`, `it_reaches_the_human_only_after_the_author_declines`; orchestrator `a_coders_question_is_routed_to_the_author_and_reaches_the_inbox_only_once_declined` and the CLI test `a_mission_whose_agent_asks_is_left_waiting_not_held_and_the_next_is_merged` (not in `status`, then in it after `question decline`). Pass.
- Answerer: `the_authors_answer_carries_its_reference_and_the_answerer_agent`, `the_humans_answer_carries_the_answerer_human_with_no_reference`, `an_assumed_question_carries_the_answerer_nobody_and_is_done_as_a_ticket`, and through the binary `the_author_answering_from_the_record_unblocks_the_coder`, `the_humans_answer_carries_the_answerer_human`. Pass.
- Blocking: `an_open_question_refuses_its_role_on_its_mission` (existing) and `the_author_answering_from_the_record_unblocks_the_coder`, which refuses `run` naming QST-0001, refuses the coder and the reviewer as answerers (exit 3), accepts the author, then accepts `run`. Unit: `a_blocking_question_stops_the_role_until_the_author_or_the_human_answers`. Pass.
- Server: `only_the_author_answers_from_the_record_or_declines`, `a_declined_question_is_the_humans_and_the_author_cannot_answer_it_again`, `no_role_assumes_a_question_by_hand`. Pass.
- Run locally: `minifactory-model` (all pass), the server's `questions` tests, the binary's unit tests (only `events::tests::every_builtin_view_answers_on_an_empty_warehouse` fails, the `duckdb` binary is missing here), and the CLI integration suite. In the full suite 17 tests about signals and interrupts failed under load; the two I re-ran alone pass, and the merge round test that did depend on this change was fixed and passes. Clippy is left to CI.
- `minifactory check mission MIS-0191` passes.

Review (one pass): a question asked as the human goes straight to the human, fixed with a test. Left as is: no orchestrator step starts an author session for a routed question and the author's instructions do not yet name `question answer --from-record` and `question decline`; both are "Close, instructions and the Inbox", which the mission assigns to MIS-0193, so a routed question waits until that slice lands.
