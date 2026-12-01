# MIS-0080 contract

Rows are checklist lines (CL n) and milestone sentences. Variants are the roles (author, coder, reviewer, fixer, human), the scopes (own mission, other mission, project, initiative), `blocking` (true, false, default), and the places (clone, authority, second clone).

## Milestone 1
- CL1 old-shape ref: read, verify, answer, push, fetch, not tampered. `tests/store/questions.rs`: `a_question_ref_in_the_old_shape_*`, `an_answer_appended_to_an_old_*`, `an_old_question_pushed_*`. Guards read-back: must fail on a struct without serde defaults (seen on the stub).
- CL2 `Question::write`: 4 roles x blocking true/false at own mission; reviewer at project false; human at project and mission false; refusals: other mission, project for author/coder/fixer, initiative (all five actors), CannotBlock (human mission, human project, reviewer project), agent without session, human with session, bad/repeated link, each text and option rule; `ask` unchanged. `question/tests.rs` `write_*`, `only_an_agent_at_a_mission_can_block`, `ask_is_a_blocking_*`.
- CL3 serialization and `validate`: `a_written_question_serializes_*`, `a_question_in_the_shape_before_the_base_*`, `validate_reports_a_stored_question_that_cannot_block`, `a_stored_question_that_no_ask_makes_is_invalid`.
- Readers print `project` and `-` for none: covered in milestones 2 and 5 (`show`, `list questions`).
- Ruling: a stored human question with a session reports `HumanWithSession` (author check first), not `NotAnAgent`.

## Milestone 2 (`tests/cli/questions.rs`)
- CL6 agent: default prints and records as before; `--blocking false`; reviewer `--scope project` exit 0, no mission; author/coder/fixer project exit 3; four roles at another mission exit 3; `project --blocking true` exit 1; initiative exit 1 naming DEC-0048.
- CL7 human: project and MIS-0001 exit 0 (role human, no session, blocking false); `--blocking true` exit 1; no scope, bad scope, bad link, `--blocking maybe` exit 2; MIS-0099 and a link naming nothing exit 1; a link of each form recorded; `state_of` equal after each refusal.
- CL8 JSON keys; `answer` on a non-blocking question; each agent role refused exit 3.

## Milestone 3
- CL4 `run/tests.rs` (pairs blocking/non-blocking on one mission and role: `waiting_on`, `session_ending`, `answers`), `tests/cli/run_questions.rs` (run refused for blocking, launches with non-blocking; agent asks only non-blocking: `exited 0`; non-blocking then blocking: waiting and `MINIFACTORY_ANSWERS` names the blocking one).
- CL5 `orchestrate/queue/tests.rs`: non-blocking neither keeps the mission out of the queue nor makes `Disposition::Waiting`; blocking does both.

## Milestone 4
- CL9 `tests/cli/status.rs`; CL10 `view/tests.rs` (running mission with non-blocking stays RUNNING, row in NEEDS YOU with the answer act; blocking: NEEDS YOU; `waiting` counts it once).

## Milestone 5
- CL11 `show`/`list questions` of a human project question with three link forms, and of an old question: `tests/cli/questions.rs`.
- CL12 `notes`: `tests/cli/notes.rs`.

## Other
- CL13 preserved behaviour, CL14 fmt/clippy/test, CL15 report.
