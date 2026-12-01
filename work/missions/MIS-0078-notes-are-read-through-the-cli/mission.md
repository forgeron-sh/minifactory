+++
id = "MIS-0078"
title = "Notes: minifactory notes, show, log and search read the six note types, and a raised alert waits in status"
status = "draft"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0010", "DEC-0017", "DEC-0028", "DEC-0040", "DEC-0041", "DEC-0043", "DEC-0046"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/decisions/DEC-0043-plain-list-rows-carry-their-detail.md",
  "work/missions/MIS-0077-notes-are-kept-in-the-store-and-written-through-the-cli/mission.md",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/status.rs",
]
touches = [
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/notes/**",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/ui.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/search.rs",
  "crates/minifactory-cli/tests/cli/status.rs",
  "crates/minifactory-cli/tests/cli/help.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

After MIS-0077 the store keeps the six note types of DEC-0046 (Debt `DBT`, Defect `DEF`, Risk `RSK`, Note `NTE`, Trap `TRP`, Alert `ALR`, called below **the six note types**) and `minifactory note` writes and moves them, but nothing reads them: `show` and `log` of a note still fail with "not kept in the store yet". After this mission `minifactory notes` lists the notes of the six note types with the filters of DEC-0046 (type, status, scope, property, and `--for <MIS-ID>` by the mission's touches); `show` and `log` of a note identifier read it; `log` without an identifier and `search` include notes; and a raised alert waits in `minifactory status`, since the inbox is the one place where what waits on the human appears (DEC-0017). `minifactory notebook` keeps reading the old drive, now named an archive. This is the second half of the split of MIS-0077's intent and starts once MIS-0077 is valid.

## Scope

**Out of scope.**
- The question in `notes` (DEC-0049): `notes` lists the six note types only.
- The import of the `notebook` drive and of `work/notebook/`, and removing or refusing `minifactory notebook`: the import mission. `notebook` reads the old drive as before.
- The role instructions in `crates/minifactory-cli/instructions/` naming `notes` instead of `notebook`: the mission that makes the role skills write and read notes through the CLI.
- `list` and `search --type` taking a note type: notes are listed by `notes` (DEC-0046). Their unreachable note arms change their message only (milestone 3).
- Acting on an alert from `minifactory view`: the view shows it in its waiting section with no act key; acknowledging stays `minifactory note acknowledge`.
- A non-blocking question, an open risk or any note other than a raised alert in `status`: DEC-0046 makes no other note wait on the human, and DEC-0049 handles questions.
- A filter on age, author, or file glob other than `--for`: DEC-0050's rules mission.
- The initiative entity and drive scopes (DEC-0047, DEC-0048); rules (DEC-0050).

**Accepted risks.**
- `--for` matches a note's `Code` links only: a note linked to a drive path or an entity alone never matches a mission's touches. DEC-0046 filters "by a mission's touches", which are paths of the code.
- A note ref the store skips (a name the layout would not give, another entity's snapshot) is reported as a stray by `notes` and `search` and skipped by `log` without an identifier, as `list` and `log` treat strays today.

**Review focus.**
- The default status set and `--all`, `--status` across the six note types, including a status only some types have (milestone 1).
- Property filters on a type without that property, and on a stored note whose property is empty (milestone 2).
- `--for` with a mission without touches, with a glob that matches one link of several, and combined with the other filters (milestone 2).
- `show`, `log` and `search` of each of the six note types, and the not-kept tests they replace (milestone 3).
- A raised alert in `status`: its line, its command, its count, and the view offering no act on it (milestone 4).

## Milestones

1. **`minifactory notes` lists the six note types, tests first.** A new read command `notes` in a new module `notes.rs`, in the Read circle of `help.rs` ("The notes of every type, with filters"). By default it lists the **live** notes: `open` (debt, defect, risk, note), `active` (trap), `raised` and `acknowledged` (alert). `--all` lists every status. `--status <S>` keeps that status only and conflicts with `--all`. `--type <TYPE>`, one of the six words of `note write` (exists in `note.rs`, reuse), keeps that type. Order: `written_at`, oldest first, then the order of `EntityKind::ALL`, then the identifier. Plain row (DEC-0043): `<type> <id> <status> <scope> <author> <written> <property>... <title>`, the properties of the type in DEC-0046's order, `-` when empty, spaces as `_` (`shown::field`, exists); `none notes` when nothing is listed; strays as `list` prints them. JSON: one object per line with `id`, `type`, `title`, `status`, `scope`, `author`, `session`, `written_at`, each property of the type (null when empty), and `links` as text. `ui::kind_word` gains `DBT`, `DEF`, `RSK`, `NTE`, `TRP`, `ALR`. Exit 2: `--status` naming no status of the six types or of the `--type` given. `Command::writes` classes `notes` as a read. The guide's agent table gains the `notes` row. End-to-end tests first.

2. **The filters by scope, property and mission, tests first.** `--scope <project|MIS-ID>` keeps the notes at that scope; `--scope initiative` exits 2 naming DEC-0048. `--priority`, `--effort`, `--severity`, `--evidence`, `--actor`, `--level`, each once and parsed as in `note write`, keep the notes whose type has the property with that value; a note whose property is empty is not kept; with `--type` naming a type without that property, exit 2 naming the type's properties. `--for <MIS-ID>` keeps the notes with a `Code` link whose path matches one of the mission's touches (`glob::matches`, exists); a mission that does not exist exits 1 (`shown::read`, exists); a mission without touches prints `<MIS-ID> has no touches: every note is listed` first (the words of `notebook`, exist) and keeps every note the other filters keep. All filters combine: a note is listed when it passes each. End-to-end tests first: each filter alone, each refusal, `--for` with a glob matching one link of two, and `--for` with `--type` and `--status`.

3. **`show`, `log` and `search` read notes, tests first.** `shown.rs` gains a `Shown` impl per type: the title, the status, the body. `show <ID>` of each of the six types prints the form of "`show` another entity" (`entity_forms`, exists): `<type> <id> <status>`, `title`, a line per field of the stored note's JSON (scope, author, properties, claims, status records), `body`, and a `link` line per entity link, as `show` links a mission's milestones (`link` in `read.rs`, exists). `log <ID>` prints its events (`events_of`, exists); `log` without an identifier includes the notes' events; `search <TEXT>` without `--type` searches the notes' titles and bodies and reports their strays. The six `not_kept` failures of `show`, `log`, `list` and `search` go; the arms of `list` and `search`, unreachable from the parser, fail naming `minifactory notes --type <type>`. The tests asserting "not kept in the store yet" in `tests/cli/read.rs` become tests of the new output, and `a_debt_ref_does_not_change_what_list_log_and_search_print_for_the_other_kinds` asserts that the hand-made ref is a stray `search` reports and `log` skips. `logs` of a note keeps its refusal. End-to-end tests first.

4. **A raised alert waits in `status`, tests first.** `status::gather` adds each alert whose status is `raised`: it waits for `acknowledge`, since its `written_at`, with the mission of its scope when it has one; `Waiting::command` gets an `alert` arm giving `minifactory note acknowledge <ALR-ID>`. An acknowledged or closed alert, and every other note, is not listed. The view, which reads the same list, shows it in its waiting section; its state `raised` maps to no act in `view/app.rs` (exists, unchanged). Tests first: end-to-end in `tests/cli/status.rs`, a raised alert between an older proposed decision and a newer draft mission, with its `waits` and `next` lines and the `waiting` count; the alert gone once acknowledged; and a view unit test that the alert row is listed and offers no act key.

## Checklist

- [ ] `notes` with no option lists the live notes of the six note types (open debt, defect, risk and note; active trap; raised and acknowledged alert) and none of the others (fixed, obsolete, mitigated, accepted, archived, closed), oldest written first; `--all` lists both sets. Shown by an end-to-end test over a repository holding one note in each status of each type, written with `minifactory note`.
- [ ] `--status open` lists the open notes of the four types that have it; `--type risk --status accepted` lists the accepted risk only; `--status fixed --all`, `--status pending` and `--type trap --status open` exit 2 and print nothing on stdout. Shown by end-to-end tests.
- [ ] The plain row of each of the six note types is `<type> <id> <status> <scope> <author> <written> <property>... <title>` with its properties in DEC-0046's order, `read_only` and `normal_use` for the values with a space, and `-` for an empty property; `--json` prints one object per line with the fields of milestone 1; an empty listing prints `none notes`. Shown by end-to-end tests, the empty property by a note whose ref is written through the store without it.
- [ ] `--scope project` and `--scope MIS-0001` keep the notes at that scope; `--scope initiative` exits 2 naming DEC-0048. Each property option keeps the notes of the types that have it with that value and drops the others; `--type trap --priority high` and `--severity huge` exit 2. Shown by end-to-end tests.
- [ ] `--for MIS-0001` keeps the notes with a code link matching one of its touches, including a note whose second link matches and its first does not, and drops a note linked only to a drive path or an entity; a mission without touches prints the "has no touches" line and lists what the other filters keep; `--for MIS-0099` exits 1; `--for` combined with `--type` and `--status` keeps the notes that pass all three. Shown by end-to-end tests.
- [ ] `show` of each of the six note types prints `<type> <id> <status>`, `title`, its fields, `body` and a `link` line per entity link, and with `--json` an object holding every field of the stored note; `show` of a note that does not exist exits 1 naming it. Shown by end-to-end tests.
- [ ] `log` of each of the six note types prints its creation and each move as `event` lines with their actor (`human` or `agent:<role>`); `log` without an identifier includes them in time order with the other entities' events; `search` of a word in a note's title and of a word in its body finds that note, for each of the six note types. Shown by end-to-end tests.
- [ ] No message of `show`, `log`, `list` or `search` says "not kept in the store yet": `grep -rn "not kept in the store yet" crates/minifactory-cli/src` prints nothing.
- [ ] `status` lists a raised alert with `waits <ALR-ID> raised acknowledge <title>` in its time order among the other items and `next minifactory note acknowledge <ALR-ID>`, and counts it in `waiting`; once acknowledged it is not listed; an open debt, an open risk and an active trap are never listed. Shown by end-to-end tests in `tests/cli/status.rs`.
- [ ] In the view, a raised alert is listed in the waiting section and the act keys offer nothing for it. Shown by a unit test in `view/tests.rs` or `view/act_tests.rs`.
- [ ] `notes` writes nothing (`state_of` unchanged) and ignores a well-formed role marker (its output with `MINIFACTORY_ROLE=coder` equals the output without). `notebook` prints what it printed before (`tests/cli/notebook.rs` unchanged and passing) and its help names it an archive and points to `notes`. `minifactory --help` lists `notes` in the Read circle. Shown by end-to-end tests and `tests/cli/help.rs`.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from the Read list in `tests/cli/help.rs` and the tests of `tests/cli/read.rs` named in milestone 3. `git diff --stat` against the starting commit lists only files in `touches`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046's "Reading" is the command; DEC-0043 sets the plain row; DEC-0017 makes the inbox the one place for what waits on the human, hence the raised alert in `status`.
- MIS-0077's mission: the `note` command, its type words and property parsing to reuse. Read its `report.md` too, which exists once MIS-0077 is done: it says what was built and where.
- `notebook.rs` holds the `--for` wording and behaviour to keep; `shown.rs` the `Shown` trait, `Row`, `field`; `status.rs` `gather` and `Waiting::command`.

**Choices made by the author.**
- Lane `light`, difficulty `medium`: this mission reads only; it writes no ref, takes no lock and passes no gate. MIS-0077 carries the store, the concurrency and the gates.
- `notebook` is neither an alias nor refused: the shipped role instructions call it, and the old notes live only in that drive until the import mission. DEC-0040 keeps no alias, and an alias of `notes` would hide the old notes. Its help says it reads the archive.
- Default listing is the live statuses, as `notebook` lists open notes by default: a note that can still move is what a reader acts on.
- One `--type` and one `--status`, not lists: DEC-0040 keeps filters few, and a reader combines with `jq` or `grep`.
- `--for` matches code links only (Accepted risks).
- Only a raised alert enters `status`. It waits for the human's acknowledgment (DEC-0010); an acknowledged alert has been seen. No note in status `open` enters it, because the view maps the state `open` to a question's answer act (`view/app.rs`), which would be wrong for a note.
- An alert's waiting item carries the mission of its scope, so `waiting` counts it with that mission as a question is counted (`waiting_missions` in `view/model.rs`, exists, unchanged).

**Existing code to reuse.** `read::listed`, `Row`, `shown::field`, `entity_forms`, `link`, `events_of`, `every_entity` in `read.rs` and `shown.rs`; `searched` in `search.rs`; `gather` and `Waiting` in `status.rs`; `glob::matches` in the model; the type words and property parsing of `note.rs` (MIS-0077).

**Stop conditions.** If MIS-0077 is not valid when this mission starts, stop. If a change is needed outside `touches`, for example in `view/app.rs` to keep an alert from getting an act, stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it.
