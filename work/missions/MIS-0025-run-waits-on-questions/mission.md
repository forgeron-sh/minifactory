+++
id = "MIS-0025"
title = "run: a session that asked ends waiting, its role waits for the answer, and the next session gets it"
status = "draft"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0010", "DEC-0016", "DEC-0017"]
context = ["CLAUDE.md", "work/decisions/DEC-0017-questions-go-through-the-inbox.md", "work/missions/MIS-0022-questions-through-the-inbox/report.md", "crates/minifactory-model/src/session.rs", "crates/minifactory-model/src/question.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs"]
touches = ["crates/minifactory-model/src/session.rs", "crates/minifactory-model/src/session/tests.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/src/shown.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/tests/cli/run_questions.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

MIS-0022 lets an agent session ask a question (`minifactory question ask`), shows it in the inbox and lets the human answer it. `run` ignores questions today. A session that asked and stopped is recorded as `exited`. Its role can be launched again before the answer. The next session is not told what was answered.

This mission finishes DEC-0017 on the side of `run`:
- When the agent stops on its own while a question it asked is still open, the session ends `waiting`.
- `run` refuses to launch a role on a mission while a question asked by that role on that mission is open. The refusal names the question and the command that answers it.
- Once the questions are answered, `run` launches the role and gives the agent `MINIFACTORY_ANSWERS`, the identifiers of the answered questions of the role's previous session.

All of this is observed through the binary, with `list sessions`, `show SES-…` and the agent's environment.

## Scope

**Out of scope.**
- Changing `question ask`, `question answer` or the inbox: MIS-0022 built them.
- The skills telling an agent to ask, write its notes and stop: a later change of the instructions set.
- Passing the answer text in the prompt or the environment: the agent reads it with `minifactory show <QST-ID>`, so its text is never parsed out of an environment variable.
- A question asked by a session that `run` did not launch: `ask` already requires a live session (MIS-0022).
- NB-0083 (pushes on the poll loop) and NB-0084 (`run` pushes every ref): a later mission.

**Accepted risks.**
- An agent killed by a timeout or an interrupt after asking ends `timed out` or `interrupted`, not `waiting`. Its open question still blocks the role until it is answered, by the refusal of milestone 2. Accepted: the way the session ended is recorded truthfully, and the block does not depend on it.
- A session that is lost after asking: the same as above.

**Review focus.**
- A role launched while one of its questions on the mission is open, by `run` and by `run --dry-run`: milestone 2.
- `waiting` recorded for an agent that asked nothing, or whose question was answered before it exited: milestone 1.
- `MINIFACTORY_ANSWERS` inherited from `run`'s own environment, or set when the previous session did not end `waiting`: milestone 3.
- A role or a mission other than the one that asked, blocked by its question: milestone 2.

## Milestones

1. **The model's waiting end, and `run` records it, tests first.** In `crates/minifactory-model/src/session.rs` (exists), `Ending` gains `Waiting`, serialized `waiting`. The one exhaustive match on `Ending` at the base commit, in `shown.rs`, gets its arm, with the text `waiting for an answer`.

   In `run.rs` (exists), the decision of how a session ended becomes a pure function of the way the agent stopped and of whether the store holds an open question whose `session` is this session. It gives:
   - agent exited, with an open question of this session: `waiting`, whatever its exit code;
   - agent exited, without one: `exited` with its code, as today;
   - timeout: `timed out`, as today;
   - interrupt: `interrupted`, as today.

   The store is read when the agent stops, before the end is written. `run` returns the agent's exit code in every case, as today; `--json` `status` gives `"waiting"` for a waiting end.

   Unit tests in `run/tests.rs`, written first: each row above, plus exited with a question of another session. Model tests in `session/tests.rs`, written first: `Waiting` is an end, and a heartbeat after it is refused.

   End-to-end tests in a new file `tests/cli/run_questions.rs`, through the binary, written first:
   - an agent that runs `minifactory question ask` and exits 0 leaves its session `ended … waiting for an answer` in `show`;
   - an agent that asks nothing and exits 0 is still `exited 0`.

2. **The role waits for the answer, tests first.** `run` refuses to launch a role on a mission while a question exists that is open, was asked on that mission, and whose `role` is that role. The refusal:
   - names the oldest such question, its first line and the command `minifactory question answer <QST-ID>`;
   - exits 1 and writes nothing: no session, no lost record.

   The check comes after the mission's turn (`fits`, exists) and before the configuration is read. `--dry-run` is refused the same way.

   End-to-end tests in `tests/cli/run_questions.rs`, written first:
   - an open question of `coder` on `MIS-0001` refuses `run MIS-0001 coder` and `run MIS-0001 coder --dry-run`, with one line naming it and no session written;
   - the same question does not refuse `run MIS-0001 reviewer` when the reviewer's turn fits, nor `coder` on another mission;
   - once answered (`question answer` as the human), `run MIS-0001 coder` launches.

3. **The next session gets the answers, tests first.** When `run` launches a role on a mission, it finds the role's most recent previous session on that mission, by start time. If that session ended `waiting`, `run` sets `MINIFACTORY_ANSWERS` in the agent's environment: the identifiers of the questions that session asked, in identifier order, separated by one space. All of them are answered, or milestone 2 refused the launch. In every other case `MINIFACTORY_ANSWERS` is absent from the agent's environment, even when `run`'s own environment holds it, as `run` already does for the role marker. `--dry-run` shows the variable when it would be set.

   End-to-end tests in `tests/cli/run_questions.rs`, written first; the fake agent prints its environment:
   - an agent asks two questions and exits, the human answers both, the next `run` gives `MINIFACTORY_ANSWERS=QST-0001 QST-0002`;
   - the run after that, whose previous session exited normally, has no `MINIFACTORY_ANSWERS`;
   - `run` started with `MINIFACTORY_ANSWERS=QST-0009` in its own environment and no waiting session gives the agent no such variable;
   - `--dry-run` shows the variable in the waiting case.

## Checklist

- [ ] An agent that asks a question and exits leaves its session ended `waiting`, shown as `waiting for an answer` in `show` and `"waiting"` in JSON. An agent that asks nothing is still `exited` with its code. Shown by end-to-end tests that fail before the change.
- [ ] How a session ended is decided for each case: exited with an open question of this session, exited with none, exited with a question of another session, timed out, interrupted. Shown by unit tests in `run/tests.rs`.
- [ ] The model takes `Waiting` as an end and refuses a heartbeat after it, shown by unit tests.
- [ ] `run` and `run --dry-run` of a role on a mission with an open question of that role there are refused with exit 1, one line naming the question and `minifactory question answer <QST-ID>`, and no session or lost record written. Shown by end-to-end tests that fail before the change.
- [ ] The open question blocks neither another role on the same mission nor the same role on another mission, and its answer unblocks the role. Shown by end-to-end tests.
- [ ] After a `waiting` session whose questions are answered, the next agent gets `MINIFACTORY_ANSWERS` with their identifiers in order. In each of these cases it gets none, shown by end-to-end tests:
  - when the previous session did not end `waiting`;
  - when `run`'s own environment held the variable.
- [ ] Preserved behaviour: `run` returns the agent's exit code as before for each ending. The existing tests of `run`, `run_sessions` and `questions` pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `run` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0017 is the rule.
- MIS-0022's report and `question.rs` give the question's fields: `mission`, `session`, `role` and `answer`.
- `run.rs` and `run_sessions.rs` hold the session recording and its tests to extend: `Recorder`, `ending` and `launch`.

**Choices made by the author.**
- `Waiting` carries no question identifier: a question names its session, so the store answers which questions a session asked, and a session may ask several.
- `waiting` only for an agent that exited on its own: a timeout or an interrupt says what happened, and milestone 2 blocks the role either way.
- The block is by role and mission, not by session: DEC-0017 says `run` refuses "the role whose question is unanswered".
- The answers travel as identifiers in an environment variable, and the agent reads them with `show`: no text is put in the environment, and no change is made to `agent.toml` or to the prompt.
- `MINIFACTORY_ANSWERS` is removed from the inherited environment, so a variable left in a shell never reaches an agent by mistake.

The one exhaustive match on `Ending` at the base commit is in `shown.rs`; `end_of` in `tests/cli/run_sessions.rs` matches on `SessionEnd` and needs no change. Uses of `Ending` that only construct a value need no change, for example in `tests/cli/sessions.rs`, `tests/cli/questions.rs` and `tests/store/sessions.rs`. If one of them does not compile, stop and say so in the report.

**Stop condition.** If a change is needed outside `touches`, stop and say so in the report. No new dependency.
