# MIS-0193 report

A question is now closed with where its answer goes, the author's instructions tell it how to answer a routed question from the record, and the Inbox order is shown by a test. The Questions page and the `c` key of the view are not done, and I say why below.

Decisions of the slice:

- `QuestionEvent::Answered` and `AnsweredFromRecord` carry a required `destination`, and applying either one sets `Question.destination`. `Assumed` sets `local`: an assumption holds for the mission that relied on it. `Contradicted` keeps the destination of the assumption it replaces.
- `minifactory answer <QST-ID> <TEXT> --to <DESTINATION>` and `minifactory question answer ... --from-record <REF> --to <DESTINATION>` take `local`, `decision` or a ticket identifier. A missing `--to` is refused with the three forms named and nothing is written; an unreadable destination or a ticket that does not exist is refused the same way. `--to decision` allocates a decision, writes it as `proposed` with the question as its title and the question, answer and reference in its body, then writes the answer naming it. The decision is written after the model accepts the answer and before the answer names it.
- A decision is written only after the model accepts the answer, and a retry reuses it, so a refused closing or a conflict leaves no orphan (the review caught this, fixed with a test).
- The view's `a` still closes as `local`, and the command line it shows says `--to local`. A destination typed in the view is part of the Questions page follow-up.
- The author's instructions gain "A question routed to you": answer from the record with the reference and a destination, or decline and say why, and never guess.
- The "next" line of `status` still reads `minifactory answer QST-0001 <text>`: the refusal of a missing `--to` names the three forms, and the line is bound by the width of a screen test.

## Not done

- The Questions page under Tickets and the `c` key (contradict an assumed question). The page is a new `Page` variant with its own rows, drawing, cursor and about fifteen exhaustive matches in the view, and the `c` key has nothing to act on without it, since the view lists no assumed question anywhere. It is a slice of its own: the Questions page (list, open first, `a`, `c`), with `Act::Contradict` calling `question::contradict`. The sidebar slot `Questions` stays unbuilt.
- The author's instructions version is not bumped: the text of `author.md` is embedded, and no test pins a version for it.

## Checklist

- Closing without a destination is refused, with a decision destination it writes a proposed decision holding the answer: `tests/cli/close.rs` `closing_without_a_destination_is_refused_and_writes_nothing`, `an_unknown_destination_is_refused_and_writes_nothing`, `a_decision_destination_writes_a_proposed_decision_holding_the_answer`, `a_ticket_destination_names_a_ticket_that_exists`, `the_authors_answer_from_the_record_names_a_destination_too`; model `closing_a_question_records_the_destination_the_human_named`, `the_authors_answer_from_the_record_records_its_destination_too`, `an_open_question_has_no_destination_and_an_assumed_one_is_local`. Pass.
- The Inbox lists blocked-on questions first, then the ones the author passed on, before every other kind: `tests/cli/status.rs` `a_non_blocking_question_waits_after_the_blocking_ones_oldest_first` (QST blocking, QST free, then DEC and MIS) and, in the view, `waiting_is_the_inbox_in_its_order_and_its_words`. They existed and pass unchanged. A question still routed to the author is not in the Inbox (MIS-0191).
- Instructions: `tests/cli/instructions.rs` `the_author_is_told_to_answer_a_routed_question_from_the_record_or_say_why_not`. Pass.
- Run locally: `minifactory-model` (942 pass), the CLI integration tests `close`, `questions`, `status`, `forms_commands`, `instructions`, `contradict`, `marker` (105 pass), the binary's `view::act_tests` (28 pass), the server's `questions` and `sync` tests (16 pass), and `cargo check --workspace --all-targets`. Clippy and the full suite are left to CI.
