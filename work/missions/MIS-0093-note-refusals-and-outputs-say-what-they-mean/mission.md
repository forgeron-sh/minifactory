+++
id = "MIS-0093"
title = "Notes and questions: refusals and outputs say what they mean, the six note types are written once, and nineteen notebook notes are closed"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0046", "DEC-0049", "DEC-0050", "DEC-0053"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
]
touches = [
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/tests.rs",
  "crates/minifactory-model/src/alert/tests.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/failure.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/note/import/tests.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/rules.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/search.rs",
  "crates/minifactory-cli/tests/cli/help.rs",
  "work/notebook/NB-0229-a-note-line-accepts-unicode-line-separators.md",
  "work/notebook/NB-0230-a-tests-commit-may-fail-to-compile-alone.md",
  "work/notebook/NB-0231-a-test-rewritten-in-the-code-commit.md",
  "work/notebook/NB-0232-note-session-refusals-tested-with-the-coder-only.md",
  "work/notebook/NB-0233-note-gate-sync-lines-tested-for-accept-only.md",
  "work/notebook/NB-0234-an-entity-link-refusal-names-itself-and-missions.md",
  "work/notebook/NB-0236-six-note-kind-impls-repeat-one-shape.md",
  "work/notebook/NB-0237-show-prints-claims-with-no-separator.md",
  "work/notebook/NB-0238-an-alert-with-no-entity-link-shows-a-placeholder-id.md",
  "work/notebook/NB-0239-list-and-search-do-not-take-note-types.md",
  "work/notebook/NB-0240-a-stored-human-question-error-variant-changed.md",
  "work/notebook/NB-0241-show-prints-paths-where-the-mission-says-path.md",
  "work/notebook/NB-0242-show-json-of-a-question-gives-project-as-text.md",
  "work/notebook/NB-0243-help-still-says-an-agent-asked.md",
  "work/notebook/NB-0244-the-orchestrator-waits-fallback-is-unreachable.md",
  "work/notebook/NB-0245-a-dry-run-may-say-would-import-for-a-refused-question.md",
  "work/notebook/NB-0246-import-records-an-id-before-the-model-may-refuse-the-file.md",
  "work/notebook/NB-0250-show-json-of-an-initiative-question-puts-the-ini-id-in-mission.md",
  "work/notebook/NB-0257-a-human-valid-verdict-fixes-notes-as-human.md",
]
drives = []
+++

## Objective

The typed notes of DEC-0046, the questions of DEC-0049 and `note import` work, and their reviews left nineteen notebook notes open. Today a note title accepts a Unicode line separator; `note write alert` with no entity link prints the placeholder `ALR-4294967295`; a link to a missing entity reads `NTE-0002 names NTE-0002` with the hint `minifactory list missions` whatever its kind; `list debts` and `search --type debt` give clap's bare refusal; `show` of a note prints two claims as indistinguishable leaves; `show <QST-ID> --json` puts `project` or an `INI-ID` in `mission` and `-` in `session`; `minifactory --help` says only an agent asks; the six note types repeat one `Kind` impl and one `Stored` impl each; two note tests cover one role or one gate. After this mission each of these is fixed as DEC-0053 and the milestones below say, the missing test rows exist, and every one of the nineteen notes has its front matter `status` and `disposition` set: `fixed` for those this mission changes code or tests for, `obsolete` for those DEC-0053 answers "stands" and for those the repository already settles.

## Scope

**Out of scope.**
- The test `Kind` impls of `crates/minifactory-store/tests/store/notes.rs` (named in NB-0236): each holds its type's own events and fixtures, which are the data under test; factoring them would hide what each test asserts.
- The other one-line checks of the repository (`decision.rs` titles, `progress.rs`): NB-0229 names the note line only.
- A length cap on a question's text: the model has none today (see NB-0245 below); adding one is a decision, not hardening.
- Letting `list` or `search --type` read note types: DEC-0053 says they do not.
- Changing the human form of `show` or of `list questions`, or the plain row of `list questions`: the notes name the JSON and the plain lines of `show`.
- Changing the `fixed` attribution of a `valid` verdict: DEC-0053 keeps it as built (NB-0257).
- Any command, output or file not named in a milestone.

**Accepted risks.**
- `check_line` also runs on stored notes (`NoteBase::check_content`). A note stored before this mission with U+2028 or U+2029 in its title or a reason is refused on read after it. The 244 imported notebook files hold neither character; such a note would have needed a pasted separator.
- The `met` map of `note import` still records an identifier before the write (NB-0246). No file that `plan` accepts can be refused by the write today: `plan` runs the same title, body and link checks the model runs, a question's text has no other check than not blank, and the drive path of the link passes the same `check_path` the drive does. The case the note describes is unreachable, so it is closed obsolete rather than changed without a failing test.

**Review focus.**
- The factoring changes no behaviour: every existing test passes with its assertions unchanged, and the new guard rows pass before and after it (milestone 1).
- U+2028 and U+2029 are refused in each field `check_line` guards: a note title of each of the six types, an `obsolete` reason, and a title planned by `note import` (milestone 2).
- The hint of a missing link follows the target's kind for each of the fourteen kinds, in `note write`, `question ask` and `note claim` (milestone 3).
- `list` and `search --type` with a value that is not a note word still give the refusal they give today (milestone 3).
- The plain lines of `show <QST-ID>` follow the new JSON, and the human form does not change (milestone 4).

## Milestones

1. **The note tests cover the four agent roles and the three gates, and the six note types are written once, tests first.** In `tests/cli/notes.rs`, `an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is` runs its cases for each role of `AGENTS` (exists): `MINIFACTORY_SESSION` unset, the four malformed values, `SES-0099`, an ended session of that role (exit 1 each), and a live session of another role (exit 3, naming that role) (NB-0232). `a_gate_with_an_authority_ends_with_what_sends_it` gains `note acknowledge` and `note close` on an alert, each printing exactly the lines `unsent origin` and `next minifactory sync` after its first, as `note accept` does (NB-0233). `tests/cli/rules.rs` gains one test: `review valid` recorded by the human on a rule's mission linking an `open` debt sets it `fixed`, and `log <DBT-ID>` ends with a `fixed` record by `human` (NB-0257, DEC-0053). These tests guard behaviour that holds today: they pass before the code, and the notes say so. Then the code: in `crates/minifactory-cli/src/note.rs` one body builds a note's `View`, not six (the `entry` of `Noted` in `notes.rs` exists and carries the id, word, status, scope, title and author; reuse it); `WORD`, `TAKES` and `event` stay per type. In `crates/minifactory-store/src/stored.rs` the six note types' `Stored` impls are written once, with one `macro_rules!` taking the type, its id type and the fields `create` resets; the eight other impls are not touched. Close NB-0230, NB-0231 (obsolete), NB-0232, NB-0233, NB-0236 (fixed) and NB-0257 (obsolete, DEC-0053).

2. **A note line refuses Unicode line and paragraph separators, and an alert with no entity link is refused without an identifier, tests first.** `check_line` in `crates/minifactory-model/src/note.rs` refuses U+2028 and U+2029 anywhere in the text with the existing `NoteError::LineControl` (NB-0229). `NoteError::NoEntityLink` prints `an alert must link at least one entity`, with no identifier (NB-0238); whether the variant keeps its field is the coder's choice. Model unit tests in `note/tests.rs` first: `check_line("title", "t\u{2028}x")` and `"t\u{2029}x"` are `LineControl`, `"t x"` is accepted. End-to-end tests in `tests/cli/notes.rs`: `note write <type>` with a title holding U+2028, for each of the six types, exits 1 and writes nothing (`state_of` equal); `note obsolete <DBT-ID>` with a reason holding U+2029 exits 1 and the debt stays `open`; `note write alert --scope project --title t --level critical --link <path>@<sha>` exits 1, its line holds `must link at least one entity` and no `ALR-`, and nothing is written. A unit test in `note/import/tests.rs`: `plan` of a file whose title holds U+2028 is skipped with a reason starting `its title is refused`. Close NB-0229, NB-0238 (fixed), NB-0245 and NB-0246 (obsolete: see Accepted risks and Notes).

3. **A refused link names what is missing and where to list it, `list` and `search` send note types to `notes`, and `--help` says anyone answers, tests first.** `point_at` (exists in `note.rs`) refuses a missing entity link with `<ID> does not exist in this repository`, and a missing drive link with today's `<DRV-ID>:<PATH> names <DRV-ID>, which does not exist in this repository`. Its fix comes from the target's kind, not from its caller: `minifactory list <plural>` for missions, milestones, fixes, decisions, drives, sessions, questions and initiatives; `minifactory notes --type <word>` for debt, defect, risk, note, trap and alert. The three callers (`note write`, `question ask`, `note claim`) stop passing a fix. `list <WORD>` and `search <TEXT> --type <WORD>`, for `WORD` in `debt`, `debts`, `defect`, `defects`, `risk`, `risks`, `note`, `notes`, `trap`, `traps`, `alert`, `alerts`, exit 2, read nothing, and print one line whose fix is `minifactory notes --type <singular>` (NB-0239, DEC-0053); any other value they refuse today keeps today's line. `help.rs` lists `answer  Answer an open question, blocking or not` (NB-0243). End-to-end tests first in `tests/cli/notes.rs` (one link per kind, through each caller), `tests/cli/read.rs`, `tests/cli/search.rs` and `tests/cli/help.rs`. Close NB-0234, NB-0239 (fixed, DEC-0053) and NB-0243 (fixed).

4. **`show` prints one line per claim, and a question's JSON gives `null` where it has no mission or no session, tests first.** The plain form of `show <DBT-ID>` and `show <DEF-ID>` prints each claim on one line, `claims by <role> at <unix seconds> link <link>`, in claim order, and `claims none` when there is none; the JSON `claims` array is unchanged (NB-0237). In the JSON of `show <QST-ID>` and of `list questions`, `mission` is the `MIS-ID` at a mission scope and `null` at the project and at an initiative, `session` is the `SES-ID` or `null`, and `scope` is unchanged (NB-0242, NB-0250). The plain lines of `show <QST-ID>` follow the JSON, as every other field does: `mission none` and `session none`. The human forms and the plain row of `list questions` are unchanged. End-to-end tests first in `tests/cli/notes.rs` (two claims by a coder session, then the two lines in order) and `tests/cli/questions.rs` (one question per scope: project by the human, initiative, mission by an agent). `show_of_a_question_at_an_initiative_prints_it_where_a_project_question_prints_project` changes its `mission` assertions for the project and initiative questions to the new values; name it in the report. Close NB-0237, NB-0242, NB-0250 (fixed), NB-0240, NB-0241 (obsolete, DEC-0053) and NB-0244 (obsolete: see Notes).

## Checklist

- [ ] For each of the four agent roles (author, coder, reviewer, fixer), `note write` with `MINIFACTORY_SESSION` unset, each of `SES-1`, `MIS-0001`, the empty string and `ses-0001`, `SES-0099`, and an ended session of that role exits 1; with a live session of another role it exits 3 naming that role. Shown by the extended test in `tests/cli/notes.rs`.
- [ ] `note accept`, `note acknowledge` and `note close` with an authority each print `unsent origin` then `next minifactory sync` as their last two lines. Shown by `a_gate_with_an_authority_ends_with_what_sends_it`.
- [ ] `review valid` recorded by the human on a rule's mission sets its open debt `fixed`, and the debt's last record is by `human`. Shown by the new test in `tests/cli/rules.rs`.
- [ ] `crates/minifactory-cli/src/note.rs` holds one body that builds a note's `View`, and `crates/minifactory-store/src/stored.rs` writes the six note types' `Stored` impls once; the impls of missions, milestones, fixes, decisions, initiatives, drives, sessions and questions are unchanged. Shown by the diff and `cargo test --workspace`, every existing test passing with its assertions unchanged.
- [ ] `check_line` refuses a text holding U+2028 or U+2029 with `LineControl` and accepts the same text with a space. Shown by unit tests in `note/tests.rs` that fail before the change.
- [ ] `note write` of each of the six types with a title holding U+2028, and `note obsolete` of a debt with a reason holding U+2029, exit 1 and write nothing; `note import`'s `plan` skips a file whose title holds U+2028 with `its title is refused`. Shown by end-to-end tests in `tests/cli/notes.rs` and a unit test in `note/import/tests.rs`.
- [ ] `note write alert` with only a code link exits 1 with a line holding `must link at least one entity` and no `ALR-`, writing nothing; with an entity link it is still written. Shown by an end-to-end test.
- [ ] A missing link to an entity of each of the fourteen kinds is refused with `<ID> does not exist in this repository` and the fix of its kind (`minifactory list <plural>` for the eight kinds `list` takes, `minifactory notes --type <word>` for the six note types), through `note write`, `question ask` and `note claim`; a missing drive link keeps its `names` line with the fix `minifactory list drives`. Shown by end-to-end tests.
- [ ] `list <WORD>` and `search x --type <WORD>`, for each of the twelve note words, exit 2 with a fix `minifactory notes --type <singular>`; `list nothing` and `search x --type nothing` print the line they print today. Shown by end-to-end tests in `tests/cli/read.rs` and `tests/cli/search.rs`.
- [ ] `minifactory --help` lists `answer` as `Answer an open question, blocking or not`. Shown by `tests/cli/help.rs`.
- [ ] `show` of a debt with two claims prints two `claims by <role> at <seconds> link <link>` lines in claim order, and its JSON `claims` holds two objects as before. Shown by an end-to-end test that fails before the change.
- [ ] `show <QST-ID> --json` and `list questions --json` give `mission` null and `scope` `project` for a project question, `mission` null and `scope` `INI-0001` for an initiative question, `mission` and `scope` `MIS-0001` for a mission question, and `session` null for the human's question; `show <QST-ID>` prints `mission none` and `session none` for the project question, and its human form still prints `mission project`. Shown by end-to-end tests in `tests/cli/questions.rs`.
- [ ] Each of the nineteen notes has `status` and `disposition` as below: `fixed` and `MIS-0093` for NB-0229, NB-0232, NB-0233, NB-0234, NB-0236, NB-0237, NB-0238, NB-0242, NB-0243 and NB-0250; `fixed` and `MIS-0093, DEC-0053` for NB-0239; `obsolete` and `MIS-0093, DEC-0053` for NB-0240, NB-0241 and NB-0257; `obsolete` and `MIS-0093` for NB-0230, NB-0231, NB-0244, NB-0245 and NB-0246. Shown by `grep -H '^status\|^disposition'` on the nineteen files.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from `show_of_a_question_at_an_initiative_prints_it_where_a_project_question_prints_project`, the two tests milestone 1 extends, and any assertion on a `point_at` line or on clap's line for `list`/`search` with a note word, each named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0053 answers NB-0239, NB-0240, NB-0241 and NB-0257, and says how notes answered "stands" are closed. DEC-0046 is the base every note type shares, which the factoring of milestone 1 keeps. `note.rs` holds the six `Kind` impls, `point_at` and the write path with its placeholder identifier; `notes.rs` holds `Noted` and `Entry`, which already carry what a `View` needs; `stored.rs` holds the six `Stored` impls; `tests/cli/notes.rs` holds `AGENTS`, `TYPES`, `seeded`, `session`, `with`, `fails` and `state_of`, which the new tests reuse.

**Choices made by the author.**
- Milestone 1 comes first: its guard rows pass before and after the factoring, so a factoring that changed a move shows at once, and the later milestones edit the factored code.
- NB-0230 and NB-0231 (traps) do not stay active: `implement-mission` now asks for tests commits that compile alone with items declared empty (`.claude/skills/implement-mission/SKILL.md`, step 1 and line 4 of its end check), and its report lists every commit that changed tests, setup or assertion (`references/report-format.md`, item 6); `review-mission/references/full-lane.md` checks both. Close them obsolete.
- NB-0244 is closed obsolete: no event changes a question's `blocking` (the only `QuestionEvent` is `Answered`), so the note's precondition for revisiting the branch does not exist, and the branch is a safe fallback (it also covers a question answered before the stop is read).
- NB-0245 is closed obsolete: the model has no length limit on a question's text (`Question::check_content` checks only blank text and options), so no question that `plan` accepts is refused at write, and a dry run and a run agree. NB-0246 likewise: see Accepted risks.
- The claim line keeps `claims` as its key, like `paths`, and starts with `by`, so it reads in the order of the JSON object.
- The plain lines of `show <QST-ID>` follow the JSON because every plain field line of `show` is derived from the JSON fields (`fact_lines` in `read.rs`); a project question's `scope project` line stays.
- `list notes` sends to `minifactory notes --type note`: `note` is the plain note type, and DEC-0053 asks for the type named.
- The fix of a missing link follows the target's kind even for `note claim`, whose fix today is `minifactory show <ID>`: one rule for the three callers.
- The disposition is the mission id, followed by `, DEC-0053` where that decision answered the note.

**Existing code to reuse.** `Noted::entry` in `notes.rs`; `check_scope_exists` beside `point_at` for the hints of the kinds `list` takes; `usage` and `Failure::usage` in `main.rs` and `failure.rs` for the exit-2 line; `fact_lines` in `read.rs`; `question_detail` in `shown.rs`; the rule-mission helpers of `tests/cli/rules.rs` used by `a_valid_rules_mission_sets_its_open_debts_and_defects_fixed_and_leaves_the_rest`.

**Stop conditions.** If the factoring of milestone 1 needs a change to a public signature of `minifactory-store` or `minifactory-model`, stop and say so. If a `list`/`search` refusal cannot name the fix without parsing clap's rendered text, say in the report how it was done and why. If a change is needed outside `touches`, stop and say so in the report. Do not edit a decision.
