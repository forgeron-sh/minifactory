+++
id = "MIS-0080"
title = "Questions: a question takes the note base and is blocking or not"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0009", "DEC-0010", "DEC-0016", "DEC-0017", "DEC-0034", "DEC-0035", "DEC-0040", "DEC-0041", "DEC-0043", "DEC-0046", "DEC-0049"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0049-a-question-may-be-blocking-or-not.md",
  "work/decisions/DEC-0017-questions-go-through-the-inbox.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/missions/MIS-0077-notes-are-kept-in-the-store-and-written-through-the-cli/report.md",
  "work/missions/MIS-0078-notes-are-read-through-the-cli/report.md",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-cli/src/note.rs",
]
touches = [
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/tests.rs",
  "crates/minifactory-store/tests/store/questions.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/orchestrate/queue.rs",
  "crates/minifactory-cli/src/orchestrate/queue/tests.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/src/view/place_tests.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/run_questions.rs",
  "crates/minifactory-cli/tests/cli/status.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Today a question (DEC-0017, `QST`) is always asked by an agent session on its mission, and always blocks: the session ends waiting and `run` refuses the role until the human answers. After this mission a question takes the base of DEC-0046 as DEC-0049 says: it keeps its prefix, counter, text, options and answer, and gains a scope (its mission, or the project), links, and a `blocking` property. A blocking question behaves exactly as today. A non-blocking question stops no session, refuses no `run` and holds no mission out of the queue; it waits in `minifactory status` (the inbox of DEC-0017, renamed by DEC-0040) after everything else. The human, and a reviewer at the project scope, may ask non-blocking questions outside a mission. `minifactory notes` lists questions as a seventh type. Questions stored before this mission read back as blocking, at their mission, with no links. This mission starts from MIS-0078 once it is valid.

## Scope

**Out of scope.**
- Importing the notebook's `question` notes as non-blocking questions: the next mission of the initiative.
- The role instructions in `crates/minifactory-cli/instructions/` and the skills telling agents about `--blocking false` and `--scope`: the mission that makes the skills use notes.
- The initiative entity (DEC-0048): `--scope initiative` reaches the model, which refuses it naming DEC-0048, as `note write` does. Drive scopes (DEC-0047) and rules (DEC-0050).
- A link on an answer to the decision that records it (DEC-0049, "an answer that must last"): the `Answered` event is unchanged; until a later mission, the human names the decision in the answer's text.
- A size cap on a question's text, and splitting it into a title and a body: a question keeps its one `text` and its first line serves as its title, as today. A cap would refuse questions the shipped instructions tell agents to ask.
- Changing a question's scope, links or `blocking` after asking it, and the `note` subcommands on a question: no event exists for them; `note` keeps refusing a `QST` identifier as today.
- `note write question`: questions are asked with `question ask`; `note write` keeps refusing the word with exit 2.
- A `blocking` column in `list questions`: its row keeps its shape (`tests/cli/questions.rs` pins it); `blocking` is shown by `show` and `notes`.

**Accepted risks.**
- A clone running a binary from before this mission cannot read a question with no `mission` or no `session` (asked at the project scope, or by the human): its read fails for that ref. Every clone of a project runs the same binary in practice, and mission-scoped questions stay readable by the old binary, which ignores the two new keys.
- The scope is stored as an optional `mission`: no value means the project. The initiative scope cannot be stored; the mission that builds DEC-0048 adds its field, with a serde default.
- As for notes (MIS-0077), a stored question cannot prove that an agent asked at its own session's mission: the check runs at asking only.

**Review focus.**
- A question ref written in the pre-mission shape: read, verify, answer, push and fetch (milestone 1).
- The table of who may ask at which scope with which `blocking` value, and the default value (milestones 1 and 2).
- Every place that stops on a question (`run`'s refusal, the session's ending, `MINIFACTORY_ANSWERS`, the queue and the orchestrator's stop) ignoring a non-blocking question and unchanged for a blocking one (milestone 3).
- The order of `status`, and the view not moving a mission to NEEDS YOU for a non-blocking question (milestone 4).
- `notes` with a seventh type: its default, its status words, `--blocking`, and the six types' outputs unchanged (milestone 5).

## Milestones

1. **The question on the note base, read back from its old shape, tests first.** In `question.rs` (model), `Question` gains `links: Vec<NoteLink>` (serde default empty, skipped when empty) and `blocking: bool` (serde default `true`); `mission` becomes `Option<MissionId>` (none at the project scope) and `session` `Option<SessionId>` (none for the human), both skipped when none; `role` may be the human. `scope()` and `author()` return a `NoteScope` and a `NoteAuthor`. `Question::ask` (exists) keeps its signature and result: an agent's blocking question at its session's mission, refusing the human with `NotAnAgent`. A new `Question::write(id, author, session_mission, scope, blocking, links, text, options, asked_at)` builds any question: the text and option rules of `check` (exist), `NoteAuthor::check`, `note::check_scope` and `note::check_links` (exist, reuse, wrapped as `QuestionError::Note`), and `blocking` true only for an agent at a mission, else `QuestionError::CannotBlock`. `validate` checks the same minus the scope rule. Every reader of `mission`, `session` and `role` in `touches` is adapted so a question with both prints exactly as before; a question without prints `project` for its mission and `-` for its session. Unit tests per case of checklist lines 2 and 3, and a store test in `tests/store/questions.rs` of a ref written by hand in the old shape, all first. The store compares a snapshot with its replay as values (`verify` in `read.rs`), so an old `state.json` and its old `Created` record read back equal.

2. **`question ask` takes a scope, links and `blocking`, and the human asks, tests first.** `question ask <TEXT> [--option <TEXT>]... [--scope <project|initiative|MIS-ID>] [--link <LINK>]... [--blocking <true|false>]`. Scope and link forms, their parsing and existence checks are those of `note write` (exist in `note.rs`, reuse). An agent asks from a live session as today; `--scope` defaults to its session's mission. The human asks with `--scope` required and no session. `--blocking` defaults to `true` for an agent at its own mission and `false` everywhere else. Exit 2: a malformed scope, link or `--blocking` value, the human without `--scope`. Exit 3: `NotItsMission`, `ProjectScope`. Exit 1: `initiative` (naming DEC-0048), `CannotBlock`, a scope or link naming nothing in this clone. A refusal moves no counter. Output: `question <ID> asked <scope> <session or -> <first line>`, which is today's line for an agent at its mission; JSON adds `scope`, `blocking` and `links` (text, as `notes`) to today's four keys, `mission` and `session` null when absent. `answer` is unchanged and works on both kinds. The `question` and `answer` help in `cli.rs` and the guide's row follow. End-to-end tests first in `tests/cli/questions.rs`. Leaves what a non-blocking question stops to milestone 3: until then it is recorded and stops what a blocking one does.

3. **Only a blocking question stops anything, tests first.** In `run.rs`: `waiting_on` keeps blocking questions only, so `run` refuses a role for a blocking question and launches it with only non-blocking ones open; `session_ending` is `Waiting` only when an open blocking question of the session exists; `answers` lists the blocking questions of the waiting session only. The queue (`orchestrate/queue.rs`) and the orchestrator's stop, which call `waiting_on` (exists), follow. Unit tests first in `run/tests.rs` and `orchestrate/queue/tests.rs`, each pairing a blocking and a non-blocking question on the same mission and role; end-to-end tests first in `tests/cli/run_questions.rs`, whose asking agent gains a variable that passes `--blocking false` (milestone 2) to `question ask`.

4. **A non-blocking question waits last in `status` and moves no mission in the view, tests first.** `status::gather` lists an open non-blocking question after every other waiting item, non-blocking ones oldest first among themselves, with `waits <ID> open a-non-blocking-answer <first line>` and `next minifactory answer <ID> <text>`; a blocking question keeps its place and line. In the view (`view/model.rs`), a non-blocking question does not place its mission in NEEDS YOU: the mission stays in the section it has without the question, and the question's row is in NEEDS YOU with the answer act (`view/app.rs` maps `open` to it, exists, unchanged). `waiting` counts a non-blocking question once on its own, as a proposed decision. End-to-end tests first in `tests/cli/status.rs`; unit tests first in `view/tests.rs` for a running mission with a non-blocking question and for the same mission with a blocking one.

5. **`notes`, `show` and `list` read the new fields, tests first.** `notes` reads questions as a seventh type, word `question`, statuses `open` (live) and `answered`, property `blocking` printed `true` or `false`, title the first line, written time `asked_at`, author its role. JSON gives `blocking` as a boolean. `--type question` and `--status answered` are valid; a status of no type given exits 2 as for the six. `--blocking <true|false>` keeps the questions with that value and drops every other type; with `--type` naming another type, exit 2 naming its properties; another value, exit 2. `--scope`, `--for` (code links) and the order of MIS-0078 apply. `show <QST-ID>` adds `blocking <true|false>` to its detail line, prints `project` and `-` as milestone 1 says, and a `link about` line per entity link and a `path` line per other link, as `show` of a note does (exists in `notes.rs`, reuse); its JSON adds `blocking`, `links` and `scope`. The guide's `notes` row names the question. End-to-end tests first in `tests/cli/notes.rs` and `tests/cli/questions.rs`.

## Checklist

- [ ] A question ref written by hand in the pre-mission shape (its `Created` record and `state.json` holding exactly `id`, `mission`, `session`, `role`, `text`, `options`, `asked_at`, `answer`) reads back with its mission and session, `blocking` true and no links; `verify` finds nothing; an answer appended through the store reads back answered and `verify` still finds nothing; pushed to an authority and fetched by a second clone, it reads the same and is not in `Fetched::tampered`. Shown by `tests/store/questions.rs`.
- [ ] `Question::write` accepts: each of the four agent roles at its session's mission with `blocking` true and with false; a reviewer at the project scope with false; the human at the project scope and at a mission with false. It refuses: an agent at another mission (`NotItsMission`); `author`, `coder` and `fixer` at the project scope (`ProjectScope`); the initiative scope; `blocking` true by the human or at the project scope (`CannotBlock`); an agent without a session and the human with one; a malformed or repeated link; each text and option rule of `check`. `Question::ask` returns what it returned before, with `blocking` true and no links. Shown by unit tests.
- [ ] A question written by `Question::write` serializes with `blocking`, without `mission` at the project scope, without `session` for the human, without `links` when empty, and reads back equal; `validate` reports a stored question that is blocking at the project scope, blocking by the human, or by an agent without a session. Shown by unit tests.
- [ ] `run` of a role with an open blocking question on its mission is refused as before (`tests/cli/run_questions.rs`'s existing tests unchanged); with only an open non-blocking question of that role and mission it launches. An agent that asks only non-blocking questions and exits 0 ends `exited 0`, not waiting; one that asks a non-blocking then a blocking question ends waiting, and the next session's `MINIFACTORY_ANSWERS` names the blocking one only. Shown by end-to-end tests in `tests/cli/run_questions.rs` and unit tests in `run/tests.rs`.
- [ ] An open non-blocking question of the role whose turn it is neither keeps its mission out of the queue nor makes the orchestrator's stop a wait (`Disposition::Waiting`); a blocking one does both as before. Shown by unit tests in `orchestrate/queue/tests.rs`.
- [ ] `question ask` by an agent with no new option prints and records what it did before (`blocking` true, its session's mission); with `--blocking false` it records false; a reviewer with `--scope project` exits 0 and records a non-blocking question with no mission; `author`, `coder` and `fixer` with `--scope project`, and any of the four with another mission's scope, exit 3; `--scope project --blocking true` exits 1; `--scope initiative` exits 1 naming DEC-0048. Shown by end-to-end tests.
- [ ] `question ask` by the human with `--scope project` and with `--scope MIS-0001` exits 0 and records role `human`, no session, `blocking` false; with `--blocking true` it exits 1; without `--scope`, with a malformed scope, link or `--blocking maybe` it exits 2; with `--scope MIS-0099` or a link naming nothing it exits 1. A link of each of the three forms is recorded. `state_of` is equal before and after each refusal. Shown by end-to-end tests.
- [ ] The JSON of `question ask` holds `id`, `mission`, `session`, `state`, `scope`, `blocking` and `links`, `mission` null at the project scope and `session` null for the human. `answer` sets a non-blocking question answered, and each of the four agent roles is refused with exit 3 as before. Shown by end-to-end tests.
- [ ] `status` with a proposed decision, a blocking question and two non-blocking questions, the non-blocking ones asked first, lists the decision and the blocking question oldest first, then the two non-blocking questions oldest first, each with `waits <ID> open a-non-blocking-answer <first line>` and `next minifactory answer <ID> <text>`; an answered one is not listed. Shown by end-to-end tests in `tests/cli/status.rs`.
- [ ] In the view, a `running` mission with a live session and an open non-blocking question stays in RUNNING and the question's row is in NEEDS YOU with the answer act; the same mission with an open blocking question is in NEEDS YOU as before; `waiting` counts the non-blocking question once on its own. Shown by unit tests in `view/tests.rs`.
- [ ] `show` of a question asked by the human at the project scope with a link of each form prints `project`, `-` for its session, `blocking false`, a `link about` line for the entity link and a `path` line for each other; its JSON holds `blocking`, `links` and `scope`; `show` of a question asked before this mission's options prints what it printed before. `list questions` prints `project` and `-` in its row for that question, with the row's fields in their order. Shown by end-to-end tests.
- [ ] `notes` with no option lists open questions among the live notes and not answered ones; `--all` lists both; `--type question --status answered` lists the answered ones; `--type debt --status answered` exits 2; a question's row is `question <ID> <status> <scope> <author> <written> <blocking> <first line>` and its JSON has `blocking` as a boolean; `--blocking false` lists the non-blocking questions only, `--type risk --blocking true` and `--blocking maybe` exit 2; `--for` keeps a question whose code link a touch matches; `note write question` still exits 2. Shown by end-to-end tests in `tests/cli/notes.rs`.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from `ask_refuses_the_human` in `tests/cli/questions.rs` (now the human asks), the field comparisons of `tests/cli/questions.rs` and `run/tests.rs` that wrap `mission` and `session` in `Some`, and the issue variant of the human-role snapshot test in `tests/store/questions.rs`; each change is named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0049 is the rule; DEC-0017 is what a blocking question keeps doing, word for word; DEC-0046 gives the base, the scope rules and the exit codes MIS-0077 drew from it.
- MIS-0077's report says how `note write` parses scopes and links, checks that they exist, and orders its refusals; reuse that order. MIS-0078's report says how `notes` builds a row and a `show` (`Noted`, `Entry`, `detail`).
- `question.rs` (model) is the type that changes; `note.rs` (CLI) holds the parsing and existence checks to share.

**Choices made by the author.**
- Read-back by serde defaults, as DEC-0045 did for sessions: `mission` and `session` stay where the old shape has them and become optional, `blocking` defaults to `true`, `links` to empty. No custom deserializer and no migration: an old ref reads back as it is, and its JSON for `show` is unchanged. A stored `scope` field would have needed one, because a default cannot be taken from another field.
- The scope is derived: a `mission` means that mission, none means the project. A blocking question needs a mission and an agent, because DEC-0017 blocks "the role on its mission"; a question of the human, or at the project scope, has no role to stop.
- `--blocking` defaults to what can block, so an agent's call from today's instructions keeps its meaning, and the human never types `--blocking false`. Asking for `true` where nothing can block is refused, not silently changed.
- The human may ask at a mission as well as at the project: `check_scope` already allows it and DEC-0049 forbids neither. Such a question is non-blocking.
- `MINIFACTORY_ANSWERS` names only the blocking questions: they are what the session stopped on. A non-blocking answer is read with `show` or `notes`.
- "After the blocking ones" (DEC-0049) is read as after every other waiting item: everything else in `status` waits on the human for work to go on.
- A non-blocking question counts once on its own in `waiting` and leaves its mission's section alone, since it stops nothing on that mission.
- `blocking` is printed `true`/`false` as DEC-0049 writes it, not `yes`/`no`.
- Lane `full`: the store's read of existing refs, a human gate (`answer`) and the orchestrator's stop are in play. Difficulty `high` for the coupling across `run`, the queue, `status` and the view; model as MIS-0077.

**Existing code to reuse.** `check_scope`, `check_links`, `NoteAuthor::check` in the model's `note.rs`; `parse_scope`, `parse_link`, `point_at`, `scope_text` in the CLI's `note.rs` (make them `pub(crate)`); `session_of_env`, `live_session`, `FromSession` in `question.rs`; `Noted`, `Entry`, `detail` in `notes.rs`; `gather`, `Waiting` in `status.rs`; `place`, `waiting_missions` in `view/model.rs`; `write_commit` and `Pair` in `tests/store/common.rs`; `state_of`, `run_as`, `Repo` in the CLI test helpers; the asking agent of `tests/cli/run_questions.rs`.

**Stop conditions.** If MIS-0078 is not valid when this mission starts, stop. If a change is needed outside `touches` (for example in `orchestrate.rs`, `sync.rs`, `view/app.rs` or the store's sources), stop and say so in the report. If an old question ref does not read back with serde defaults alone, stop and say why. If a decision listed above looks wrong, stop and say so; do not edit it.
