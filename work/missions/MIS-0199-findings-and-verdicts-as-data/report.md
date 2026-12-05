# MIS-0199 report

Findings and verdicts of the review are data in the model, in `crates/minifactory-model/src/review.rs`. No I/O, no protocol or server change: the stages that produce and store these records are MIS-0200 and MIS-0201, so this slice stays inside the model. Nothing depends on the CLI triage of DEC-0110.

## What exists

- `RawFinding` (lens, category, file, lines, title, body, severity, actor, effort) and `Verification` (answer `confirmed`, `refuted` or `unsure`, reason, the four tests as booleans, `reproduced`, `needs_human`).
- `merge`: the same file with overlapping lines is one failure, whatever the wording. A failure already known keeps its `FindingNumber`, new ones take the next numbers.
- `Outcome::of`: a confirmed finding passing the four tests blocks, a confirmed missing artefact is a chore, any other confirmed finding and every `unsure` one is a `TicketDraft` with source `Review { mission }` and a type from its category (bug, risk, debt, with `reproduced` or `read only` evidence), a `refuted` one is only logged.
- `verdict`: `valid`, `not valid`, `not valid, needs a human`, `incomplete` (any failed stage, never `valid`).

## Checklist, with proof

- Two defect runs merge into one: `two_defect_runs_reporting_the_same_failure_in_other_words_merge_into_one`.
- Block, ticket, unsure ticket, refuted logged: `a_confirmed_finding_passing_the_four_tests_blocks`, `a_confirmed_finding_failing_a_test_becomes_a_ticket_of_its_type_from_the_review`, `an_unsure_finding_is_a_ticket_even_when_it_would_pass`, `a_refuted_finding_stays_in_the_log_only`.
- Local: `cargo test -p minifactory-model review` gives 40 passed, 0 failed; `cargo clippy -p minifactory-model --all-targets -- -D warnings` finishes clean; `cargo fmt` applied. The rest is left to CI.
- Review fixes: `Lines` is checked when read from data, `needs_human` looks at blocking findings only, merge collapses ranges widened by an earlier merge, an unsure missing artefact is a `task` ticket.

## Notes

- No dependency added.
- `Verdict` of `flow` (valid, not valid) is unchanged: wiring `ReviewVerdict` into the mission state machine is for MIS-0200.
