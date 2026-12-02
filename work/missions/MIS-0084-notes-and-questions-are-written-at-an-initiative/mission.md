+++
id = "MIS-0084"
title = "Notes: notes and questions are written and read at an initiative's scope"
status = "draft"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0006", "DEC-0010", "DEC-0034", "DEC-0035", "DEC-0041", "DEC-0046", "DEC-0048", "DEC-0049"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/decisions/DEC-0048-an-initiative-groups-missions.md",
  "work/decisions/DEC-0049-a-question-may-be-blocking-or-not.md",
  "work/missions/MIS-0080-a-question-is-a-note-blocking-or-not/report.md",
  "work/missions/MIS-0083-an-initiative-groups-missions-and-a-human-validates-it/mission.md",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-cli/src/note.rs",
]
touches = [
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/tests.rs",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/tests.rs",
  "crates/minifactory-model/src/defect.rs",
  "crates/minifactory-model/src/defect/tests.rs",
  "crates/minifactory-model/src/risk.rs",
  "crates/minifactory-model/src/risk/tests.rs",
  "crates/minifactory-model/src/trap.rs",
  "crates/minifactory-model/src/trap/tests.rs",
  "crates/minifactory-model/src/alert.rs",
  "crates/minifactory-model/src/alert/tests.rs",
  "crates/minifactory-model/src/plain_note.rs",
  "crates/minifactory-model/src/plain_note/tests.rs",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/tests.rs",
  "crates/minifactory-store/tests/store/notes.rs",
  "crates/minifactory-store/tests/store/questions.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/import.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

MIS-0074 gave notes a scope `initiative` with no identifier and refused writing at it, naming DEC-0048; MIS-0080 did the same for questions. MIS-0083 builds the initiative entity (`INI-NNNN`) and lets a mission name one. After this mission a note of any of the six note types (debt, defect, risk, note, trap, alert) and a question can be written at the scope of an active initiative, named by its identifier: by the human, and by any agent role whose session's mission names that initiative (DEC-0046). `minifactory notes --scope <INI-ID>` reads them, `show <INI-ID>` lists the live ones after its missions (DEC-0048: "`show` lists the missions and the open notes of its scope"), and every place that prints a note's or a question's scope prints the initiative's identifier. This mission starts from MIS-0083 once it is valid.

## Scope

**Out of scope.**
- The drive of scope `initiative` and drives at all (DEC-0047): a later mission. A drive link in a note at an initiative is checked as any drive link.
- Moving a note to an initiative's scope, or from a mission's scope to its initiative's: no event exists for it and no decision says who may. `move-to-project` from an initiative's scope works as from a mission's (the model refuses only a note already at the project).
- A blocking question at an initiative: DEC-0017 blocks a role on its mission, so a question at an initiative is non-blocking and `--blocking true` there is refused, as at the project scope (MIS-0080).
- Notes of an initiative in `status` beyond what exists: an alert at an initiative waits for acknowledgment as an alert at the project does, with no mission on its line.
- `notes --for <INI-ID>`, a filter by an initiative's missions, or listing a mission's notes under its initiative: `--scope <INI-ID>` is the one filter.
- The role instructions and skills telling agents about `--scope <INI-ID>`: a later mission.
- Importing notebook notes at an initiative: `note import` keeps writing at the project scope.

**Accepted risks.**
- That the initiative exists and is `active` is checked at writing only. A note written at an active initiative stays at its scope when the initiative is later `done` or `abandoned`, and is still listed by `notes` and `show`.
- As for missions (MIS-0077), a stored note or question cannot prove that an agent wrote at its own mission's initiative: the check runs at writing, from the session's mission as read then.
- A note or question ref written by hand with the scope `"initiative"` of the shape before this mission does not read: no stored note has it, since writing at it was always refused and `note import` writes at the project.

**Review focus.**
- The table of who writes at which scope (milestone 1): the five authors at the project, at their own mission, at another mission, at their mission's initiative, at another initiative, and with a mission that names no initiative.
- The order and exit codes of the refusals at writing, and that none moves a counter (milestone 2).
- An initiative that is missing, `draft`, `done` or `abandoned` at writing, for a note and for a question (milestone 2).
- A question at an initiative: stored, read back, never blocking, and printed with its `INI-ID` where its mission was printed (milestones 1 and 3).
- The six note types' and the questions' outputs unchanged for the project and mission scopes (milestones 2 and 3).

## Milestones

1. **The initiative scope has its identifier, and the model lets an agent write at its mission's initiative, tests first.** `NoteScope::Initiative` becomes `Initiative(InitiativeId)`, serialized as `{"initiative": "INI-0001"}` as `Mission` is. A new `SessionPlace { mission: MissionId, initiative: Option<InitiativeId> }` in the model's `note.rs`: the mission of the author's session and the initiative that mission names. It replaces the parameter `session_mission: Option<MissionId>` of `check_scope`, `NoteBase::new`, the `write` of each of the six note types and `Question::write`, keeping their arity; `None` stays the human. `check_scope` at `Initiative(i)`: the human is accepted; an agent role is accepted when its place's `initiative` is `Some(i)`, else refused with a new `NoteError::NotItsInitiative { role, initiative }`. `NoteError::InitiativeScope` is removed, and `validate` of the six types no longer refuses the initiative scope. `Question` gains `initiative: Option<InitiativeId>`, with the serde default and skipped when none; `scope()` gives `Initiative` when it is set; `Question::write` stores it; `validate` reports a question holding both a mission and an initiative. Every caller of the changed functions follows in this milestone: the CLI (`note.rs` and `question.rs` build the place from the live session's mission and that mission's `initiative`, read under the lock; `note/import.rs` passes none), the store tests, the view tests, and the model tests, whose assertions keep their meaning. `parse_scope` in the CLI's `note.rs` takes `project`, a `MIS-ID` or an `INI-ID`; `scope_text` prints the `INI-ID`. Unit tests first for each case of checklist lines 1 to 3. Leaves the CLI's existence and status checks to milestone 2.

2. **`note write` and `question ask` write at an active initiative, tests first.** `--scope <INI-ID>` on `note write` and `question ask`; the bare word `initiative` exits 2, the message naming the three forms. After the model's checks (milestone 1), in the order MIS-0077's report gives for a mission scope: an initiative that does not exist exits 1 naming `minifactory list initiatives`; one that is `draft`, `done` or `abandoned` exits 1 naming its status, since DEC-0048 gives notes to an active initiative. `NotItsInitiative` exits 3, as `NotItsMission` does. `question ask --scope <INI-ID>` defaults `--blocking` to false and refuses `--blocking true` with `CannotBlock` (exit 1). A refusal moves no counter. Outputs: the line of `note write` and `question ask` carries the `INI-ID` where it carries the scope; JSON `scope` is the `INI-ID`, and `question ask`'s `mission` is null. End-to-end tests first in `tests/cli/notes.rs`, `tests/cli/questions.rs` and `tests/cli/initiatives.rs`, with a mission created from a plan naming the initiative (MIS-0083) and an agent session on it. The existing tests that expect `--scope initiative` to exit 1 naming DEC-0048 now expect exit 2.

3. **Notes and questions at an initiative are read, and `show <INI-ID>` lists the live ones, tests first.** `notes --scope <INI-ID>` keeps the notes and questions at that initiative; the bare word `initiative` exits 2; a note's row carries the `INI-ID` in its scope field, plain and JSON. Where MIS-0080 prints `project` for a question with no mission (`list questions`' row, `show <QST-ID>`'s detail line and its `mission` and `scope` JSON fields), a question at an initiative prints its `INI-ID`. `show <INI-ID>` (and `initiative show`, the same function) lists, after its `link mission` lines, one `link <type> <ID> <status> <title>` per live note of its scope, `<type>` the word of `notes` (`debt`, …, `question`), in the order of `notes`; live is the default of `notes` (`open`, `active`, `raised`, `acknowledged`, an open question). JSON `links` holds them with `id`, `title`, `state`. `status` lists a raised alert and an open question at an initiative as at the project, with no mission. End-to-end tests first in `tests/cli/notes.rs`, `tests/cli/questions.rs` and `tests/cli/initiatives.rs`.

## Checklist

- [ ] `check_scope` at `Initiative(INI-0001)` accepts the human with no session and each of the four agent roles whose place names `INI-0001`; it refuses with `NotItsInitiative` each of the four whose place names `INI-0002` and each whose place names no initiative. At the project and at a mission, each of the five authors gets the answer it got before this mission. Shown by unit tests in `note/tests.rs`.
- [ ] The `write` of each of the six note types and `Question::write` accept an agent at its mission's initiative and refuse it at another initiative with `NotItsInitiative`; `validate` of each of the six types accepts a stored note at an initiative. `NoteScope::Initiative(INI-0001)` serializes as `{"initiative":"INI-0001"}` and reads back equal. Shown by unit tests in each type's tests and in `note/tests.rs`.
- [ ] A question written at an initiative serializes with `initiative` and without `mission`, reads back equal, has `scope()` `Initiative`, and is not blocking; `Question::write` with `blocking` true at an initiative is refused with `CannotBlock`; `validate` reports a question holding both a mission and an initiative; a question of the shape before this mission (no `initiative` key) reads back with none, and its ref, written by hand in `tests/store/questions.rs`, reads, verifies and is answered as before. Shown by unit and store tests.
- [ ] `note write <TYPE> --scope INI-0001` exits 0 for each of the six note types by the human on an active initiative, and for each of the four agent roles from a live session of a mission naming `INI-0001`; the line and JSON carry `INI-0001` as the scope. An agent whose mission names another initiative or none exits 3. Shown by end-to-end tests.
- [ ] `note write` and `question ask` with `--scope INI-0099` exit 1 naming `minifactory list initiatives`; at a `draft`, a `done` and an `abandoned` initiative they exit 1 naming its status; `--scope initiative` and `--scope INI-1` exit 2. `state_of` is equal before and after each refusal. Shown by end-to-end tests.
- [ ] `question ask --scope INI-0001` by the human and by a reviewer whose mission names it exits 0 and records a non-blocking question with no mission and `initiative` `INI-0001`; its JSON has `mission` null and `scope` `INI-0001`; with `--blocking true` it exits 1. `answer` sets it answered. Shown by end-to-end tests.
- [ ] `notes --scope INI-0001` lists the notes and the question at `INI-0001` and none at the project, at a mission or at `INI-0002`; each row's scope field is `INI-0001` in plain and JSON; `notes --scope initiative` exits 2. Shown by end-to-end tests in `tests/cli/notes.rs`.
- [ ] `list questions` and `show <QST-ID>` of a question at `INI-0001` print `INI-0001` where a project question prints `project`; a project question and a mission question print what they printed before. Shown by end-to-end tests in `tests/cli/questions.rs`.
- [ ] `show INI-0001` lists its `link mission` lines, then one `link <type> <ID> <status> <title>` line per live note and open question at `INI-0001`, in the order of `notes`; a fixed debt, an archived note, an answered question, and notes at the project or at another initiative are not listed; its JSON `links` holds the same. Shown by end-to-end tests in `tests/cli/initiatives.rs`.
- [ ] `note move-to-project` by a reviewer on a debt at `INI-0001` exits 0 and its scope becomes `project`. `status` lists a raised alert at `INI-0001` with `next minifactory note acknowledge <ID>` and no mission. Shown by end-to-end tests.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from the tests that expected `--scope initiative` to exit 1 naming DEC-0048 (now exit 2) or the model to refuse the initiative scope with `InitiativeScope` (now an accepted write or `NotItsInitiative`), and the calls whose `session_mission` argument becomes a `SessionPlace`; each change is named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046 says who writes where: any agent role at its mission and at its mission's initiative, only a reviewer or the human at the project. DEC-0048 says an active initiative carries notes and that `show` lists its open notes. DEC-0049 is why a question at an initiative cannot block.
- MIS-0080's report gives the question's read-back by serde defaults, the refusal order of `question ask` and how its readers print `project`. MIS-0083's mission gives the initiative entity, its statuses and the mission's `initiative` field this mission reads.
- `note.rs` (model) holds `NoteScope`, `check_scope` and `NoteBase::new`; `note.rs` (CLI) holds `parse_scope`, `scope_text`, `create` and the existence checks.

**Choices made by the author.**
- `SessionPlace` replaces `session_mission` instead of adding a parameter: the six `write` functions and `Question::write` already carry ten or more parameters, and the mission and its initiative are one fact about the session. The CLI reads the initiative from the session's mission, so a mission's initiative cannot be claimed by the agent.
- Writing at a non-active initiative is refused for every author, the human included: DEC-0048 gives notes to an active initiative, and a draft one may still be abandoned.
- The bare word `initiative` becomes a usage error (exit 2), as any other scope that names nothing.
- A question at an initiative stores `initiative` beside the optional `mission`, as MIS-0080's accepted risk announced, so old questions read back by serde default alone.
- `show <INI-ID>` lists live notes, the default set of `notes`, which is what "open notes" means across the seven types.
- Lane `full`: the store's read of existing question refs, the scope rule of every note type, and the human's answer to a question at an initiative. Difficulty `high` for the signature change across the model, the store tests and the CLI.

**Existing code to reuse.** `check_scope`, `check_links`, `NoteAuthor::check` in the model; `parse_scope`, `parse_link`, `point_at`, `present`, `scope_text`, `live_session`, `FromSession` in the CLI; `Entry`, `Noted`, the filters and the order of `notes.rs`; `link` and the `show` of an initiative from MIS-0083 in `read.rs`; `shown::mission_word`; `state_of`, `run_as`, `Repo` and the session helpers of the CLI tests; `write_commit` in `tests/store/common.rs`.

**Stop conditions.** If MIS-0083 is not valid when this mission starts, stop. If a change is needed outside `touches` (another caller of a changed signature, `run.rs` or the queue reading a question's scope), stop and say so in the report. If an old question ref does not read back with serde defaults alone, stop and say why. If a decision listed above looks wrong, stop and say so; do not edit it.
