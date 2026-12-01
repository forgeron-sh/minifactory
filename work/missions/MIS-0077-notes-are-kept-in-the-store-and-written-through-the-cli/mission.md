+++
id = "MIS-0077"
title = "Notes: the six note types are kept in the store, and the CLI writes them and moves their status"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0006", "DEC-0009", "DEC-0010", "DEC-0017", "DEC-0034", "DEC-0035", "DEC-0040", "DEC-0041", "DEC-0046"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/decisions/DEC-0035-every-writing-command-checks-the-role-marker.md",
  "work/missions/MIS-0076-the-note-trap-and-alert-entities/report.md",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/tests/store/questions.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-model/src/alert.rs",
]
touches = [
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/src/read.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/main.rs",
  "crates/minifactory-store/tests/store/notes.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/race.rs",
  "crates/minifactory-cli/tests/cli/help.rs",
]
drives = []
+++

## Objective

MIS-0074, MIS-0075 and MIS-0076 built in `minifactory-model` the six note types of DEC-0046 that this mission stores: Debt (`DBT`), Defect (`DEF`), Risk (`RSK`), Note (`NTE`), Trap (`TRP`) and Alert (`ALR`), called below **the six note types**. Nothing stores them yet: the store has their folders and counters, and its transport returns no finding for their refs. After this mission the store keeps each of the six note types as it keeps a question (DEC-0009, DEC-0017): one ref per note, a counter, a snapshot equal to the replay of its history, `sync` carrying the refs, and a fetch flagging a ref whose snapshot is not its replay. The CLI gains `minifactory note`, whose ten subcommands write a note of any of the six types and make each status move of DEC-0046, under the store lock (DEC-0034), with the role marker check of DEC-0035 and the human gates of DEC-0010. Reading notes (`notes`, `show`, `log`) is MIS-0078.

This mission builds on MIS-0076 as committed at dc70ebc, which is under review. If a fix round of MIS-0076 lands before this mission starts, build on that result, and say in the report which commit you started from.

## Scope

**Out of scope.**
- `minifactory notes`, `show`, `log`, `list`, `search` and `status` of a note: MIS-0078. Their "not kept in the store yet" failures stay as they are here (see Accepted risks).
- The question joining the note base (DEC-0049): `note write` takes no `question` type.
- The import of the `notebook` drive and of `work/notebook/`; `minifactory notebook`, which this mission leaves unchanged: later missions (MIS-0078 decides what `notebook` says).
- The role instructions in `crates/minifactory-cli/instructions/` and `docs/getting-started.md` naming the `note` commands: the mission that makes the role skills write notes through the CLI.
- The initiative entity (DEC-0048) and drive scopes (DEC-0047): `--scope initiative` reaches the model, which refuses it.
- Rules (DEC-0050) and the coherence agent.
- Changing a note's title, body, links or properties after writing, reopening a closed note, closing a raised alert without acknowledging it: no decision says who may, and the model refuses none of them because it has no event for them.
- Acting on a note from `minifactory view`: no act key is added.
- Checking that a `Code` link's path or commit exists in the repository (see Accepted risks).
- Factoring the six `Stored` impls or the model's repeated `apply` and `validate`: a later hardening mission.

**Accepted risks.**
- Between this mission and MIS-0078, `show`, `log` and `list` of a stored note say it is "not kept in the store yet", which is no longer true: the next mission replaces those failures, and the `note` subcommands print the note's status and scope after each write.
- `validate` and the replay cannot check that an agent wrote at its own session's mission: the `Created` record holds the scope as written, so a note created by hand at another mission's scope replays to itself. MIS-0074's accepted risk said "the snapshot-equals-replay check covers it once debts are stored"; that is not so, and this mission does not claim it. The CLI's check at writing is the only one, and DEC-0006 accepts that a hand-written ref is detected after the fact or not at all.
- A move needs no session: any reviewer, or the human, may move any note, whatever mission it was written at. DEC-0046 binds the scope at writing only.
- A `Code` link is checked for its form only (by the model): its path and commit may not exist, since a commit may be rebased away and a later reader still wants the pointer.

**Review focus.**
- The move × type table of milestone 3 and 4: each of the nine moves on each of the six note types, accepted where the type has it and refused otherwise, with nothing written (milestones 3 and 4).
- Who may: each of the four agent roles and the human on each move, the exit code 3 for a role refusal, and the three human gates refused to every agent role before the store is read (milestones 3 and 4).
- Writing by an agent: the session checks, its own mission's scope, another mission's scope, the project scope by a reviewer and by a coder, and no counter moved by a refused write (milestone 2).
- A fetched note ref whose `state.json` is not its replay, for each of the six note types, and a creation whose definition is already moved (milestone 1).
- A conflict or a held lock: a stale head writes nothing, and every `note` subcommand waits for the store lock and writes nothing while it is held (milestones 1 to 4).

## Milestones

1. **The store keeps the six note types, tests first.** `Stored` gains one impl per type in `stored.rs`, on the pattern of `Question` (exists): `Id` is the type's identifier, `Definition` the type itself, `written_alone` is true for both records, and `create` returns the note in its first status (`open`; `active` for a trap; `raised` for an alert) with no claim and no status record, whatever the definition holds. The sealed list and the trait's doc ("seven types") follow. `identity` in `read.rs` reads the six. In `transport.rs`, each "no finding" `tampering` arm of the six becomes `self.mismatch::<T>(id)` and its comment goes; `mission_of` stays `None` for them. A new `tests/store/notes.rs`, written first, covers for each of the six note types: allocate, create and every event its life cycle has, by a role the model allows; `verify` finds nothing and `history` holds the records in order; a creation whose definition is already moved reads back in its first status; an event the model refuses returns the refusal and leaves the head unchanged; an append after a stale head is a `Conflict` and leaves the head unchanged; `list` returns the notes and a stray; a note ref reaches a second clone through `push` and `fetch`; a fetch flags a ref whose `state.json` was changed by hand, as `verify.rs`'s `fetch_reports_a_tampered_ref_and_still_stores_it` (exists) does for a decision.

2. **`minifactory note write`, tests first.** `note write <TYPE> --title <TEXT> [--body <TEXT>] --scope <project|initiative|MIS-ID> [--link <LINK>]... [property options]`, in a new CLI module `note.rs`. `TYPE` is `debt`, `defect`, `risk`, `note`, `trap` or `alert`. Property options: `--priority`, `--effort`, `--severity`, `--evidence`, `--actor`, `--level`; each type requires exactly its own (DEC-0046), parsed by the model's types. `LINK` is an identifier (`MIS-0001`), `<DRV-ID>:<PATH>`, or `<PATH>@<COMMIT>`, tried in that order. An agent writes from a live session of its role named by `MINIFACTORY_SESSION`, whose mission is the session mission; the checks and messages of `question ask` (exist in `question.rs`) are shared, the question's own messages unchanged. The human has no session. Exit 2, nothing written: an unknown type, a missing or foreign property option, an unknown property value, a link of none of the three forms. Exit 3: the scope refusals `NotItsMission` and `ProjectScope`. Exit 1: every other refusal of the model, a session refusal, an entity link, drive link or `MIS-ID` scope naming nothing in this clone. A refused write moves no counter. Under one `Writer` with `retried` (exist), it allocates and appends; it prints `<type> <ID> <status> <scope> <title>`, and with `--json` `id`, `type`, `status`, `scope`, `author`, `session`. `Command::writes` classes it; `help.rs` lists `note` in the Work circle ("Write a note, or move its status"). End-to-end tests first in `tests/cli/notes.rs`.

3. **The moves that are not gates, tests first.** Six subcommands, each taking a note identifier: `claim <ID> --link <LINK>` (debt, defect: `FixClaimed`), `fix <ID>` (debt, defect: `Fixed`), `mitigate <ID>` (risk), `obsolete <ID> <REASON>` (debt, defect, risk, trap), `archive <ID>` (note), `move-to-project <ID>` (the six types: `MovedToProject`). The event's `by` is the actor's role (`role_of`, exists), `at` is `now()`. Under one `Writer` with `retried`, the command reads the note, applies the event, and appends after the head it read. Exit 1, nothing written: an identifier of a kind outside the six, a note that does not exist (`shown::missing`, exists), a move its type does not have (one line naming the identifier and the subcommands its type takes), every refusal of the model but a role refusal, a claim link refused as in milestone 2. Exit 3, nothing written: `Refusal::NoteRole`. Each prints the line and JSON of milestone 2 for the note after the move. No session is needed. End-to-end tests first: each subcommand on each of the six types; each of the five roles on each subcommand of a type that has it; each move on a note already past it.

4. **The three human gates, tests first.** `accept <ID>` (risk: `Accepted`), `acknowledge <ID>` (alert: `Acknowledged`) and `close <ID>` (alert: `Closed`) run `require_human` (exists) first: an agent role gets exit 3, the message of DEC-0010 naming `note accept`, `note acknowledge` or `note close`, and the store is not opened, so the identifier may name nothing. The human then gets the behaviour of milestone 3, and the output ends with the `unsent` lines of `sync::unsent` (exists) when an authority is set, as `answer` does. `tests/cli/marker.rs` gains a row per `note` subcommand of this mission (ten) and `tests/cli/race.rs`'s `every_write_command_waits_for_the_store_lock` a row per subcommand; only their counts and lists change. End-to-end tests first: each gate for each of the four agent roles on an existing and on a missing identifier; each gate by the human on each of the six types; `close` on a raised alert and a close dated before the acknowledgment are refused with exit 1.

## Checklist

- [ ] For each of the six note types, the store allocates an identifier, creates the note, appends every event of its life cycle by a role the model allows, `read` equals `replay`, `verify` returns nothing, and `history` lists the records in order. Shown by `tests/store/notes.rs`.
- [ ] For each of the six note types, a `Created` record whose definition is in a later status, with a claim or a status record, reads back in its first status with none; an event the model refuses returns its refusal and leaves the head unchanged; an append after a stale head returns `StoreError::Conflict` and leaves the head unchanged. Shown by `tests/store/notes.rs`.
- [ ] For each of the six note types, a note ref pushed from one clone is fetched by a second, which reads the same snapshot; a ref whose `state.json` was rewritten by hand to differ from its replay is listed in `Fetched::tampered` with a one-line reason and still stored. Shown by `tests/store/notes.rs`; the test fails on dc70ebc, where the arm returns no finding.
- [ ] `note write` of each of the six note types by the human at the project scope and at an existing mission's scope, with its required properties and a link of each of the three forms, exits 0, prints `<type> <ID> <status> <scope> <title>` with the first status of the type, and with `--json` the six fields of milestone 2; the next write of the same type gets the next identifier. Shown by end-to-end tests.
- [ ] `note write` by an agent: for each of the four agent roles, from a live session of its role, at its session's mission, exits 0 and records the role and the session; at another mission's scope it exits 3; at the project scope it exits 0 for `reviewer` and 3 for `author`, `coder` and `fixer`; with `MINIFACTORY_SESSION` unset, malformed, naming no session, an ended session, or a session of another role, it exits 1 or 3 as `question ask` does. Each refusal writes nothing. Shown by end-to-end tests.
- [ ] `note write` refuses with exit 2 and writes nothing: a type outside the six (`question`, `Debt`, `notes`), each required property missing for each type that has one, a property option the type does not have (`--priority` on a risk, `--level` on a debt), an unknown value (`--priority huge`, `--evidence read-only`), and a link of none of the three forms. Shown by end-to-end tests.
- [ ] `note write` refuses with exit 1 and moves no counter: a blank title, an alert with no entity link, a link to an identifier, a drive or a `MIS-ID` scope that does not exist in this clone, and `--scope initiative` with a message naming DEC-0048. `state_of` (exists in `tests/cli/common.rs`) is equal before and after each. Shown by end-to-end tests.
- [ ] Each of the nine moves is accepted on each type that has it, as listed in milestones 3 and 4, and refused with exit 1 on each of the six types that does not, naming the subcommands that type takes; an identifier of a mission, a question, a malformed text and a note that does not exist are refused with exit 1. Nothing is written by a refusal. Shown by end-to-end tests.
- [ ] `claim`, `fix`, `mitigate`, `obsolete`, `archive` and `move-to-project` follow the model's roles: allowed roles exit 0, each other role of the five exits 3 with nothing written; `claim` with a link the model refuses (a drive link, a `DEC-` identifier) exits 1. Shown by end-to-end tests over the five roles.
- [ ] A move on a note already past it (`fix` on a fixed debt, `obsolete` on an obsolete trap, `archive` on an archived note, `move-to-project` on a project note) exits 1 and writes nothing. Shown by end-to-end tests.
- [ ] `note accept`, `note acknowledge` and `note close` run by each of the four agent roles exit 3 with one line naming the subcommand and DEC-0010, on an existing note and on an identifier that names nothing, and write nothing; run by the human, `accept` sets a risk `accepted`, `acknowledge` then `close` set an alert `acknowledged` then `closed`, and with an authority set the output ends with `unsent <authority>` and `next minifactory sync`. `close` on a raised alert exits 1. Shown by end-to-end tests.
- [ ] Every `note` subcommand of the ten refuses a malformed role marker as DEC-0035 says (`tests/cli/marker.rs`), and waits for a held store lock, then fails naming it with nothing written (`tests/cli/race.rs`).
- [ ] `minifactory --help` lists `note` in the Work circle and in no other; `every_command_is_in_one_circle_or_in_the_repair_list_and_no_other_is` (exists) passes. Shown by `tests/cli/help.rs` and the unit test.
- [ ] Preserved behaviour: `question ask` prints and refuses exactly as before (`tests/cli/questions.rs` unchanged and passing); every existing test passes with its assertions unchanged, apart from the Work list in `tests/cli/help.rs` and the counts and rows added in `marker.rs` and `race.rs`. `git diff --stat` against the starting commit lists only files in `touches`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046 is the rule: the types, their properties and life cycles, who moves a status, the human gates.
- DEC-0035 lists the writing commands; `note` joins them without a new decision ("A later command that writes follows this rule").
- MIS-0076's report is the state of the model you start from (`plain_note.rs` holds the type `Note`; check order; refusals).
- `stored.rs` and `tests/store/questions.rs` are the pattern for storing a kind (MIS-0022 stored questions this way). `question.rs` is the pattern for a CLI command that writes an entity from an agent session under the lock, and holds the session checks to share. `alert.rs` shows the events and statuses of the type with two gates.

**Choices made by the author.**
- Two missions: this one stores and writes, MIS-0078 reads. The whole intent comes to eight milestones.
- One command `note` with a subcommand per move, not one `note set <STATUS>`: each human gate is then its own subcommand, refused by `require_human` before anything is read, as `decision accept` and `answer` are, and `--help` shows what each type allows.
- `create` resets to the first status, as `Question`'s `create` drops an answer: a `Created` record that claims a later status would otherwise let a hand-made ref skip the moves and their roles, and the replay would agree with it. The notebook import may need to create notes in a later status; that mission decides how.
- `--scope` is required, for the human and for agents: no default to get wrong, and one rule to test.
- An entity link, a drive link and a `MIS-ID` scope must exist in this clone: an alert pointing at nothing defeats DEC-0046's "links to at least one entity". A code link is checked for form only (Accepted risks).
- Exit codes follow DEC-0041: 2 for a command line that parses but makes no sense (type, properties, link form), 3 for a refusal of who you are (the gates, a role refusal, a scope the role may not write at), 1 for the rest.
- Moves need no `MINIFACTORY_SESSION`: the model's events record the role only, and DEC-0046 binds the scope at writing.
- `note` is in the Work circle: the human uses it for the gates and agents see the Work circle too; a command is in one circle only.
- The `unsent` lines follow the gates only, as `answer` and `decision accept` print them; agents' writes are pushed by `run`.

**Existing code to reuse.** `Writer`, `retried`, `now` in `write.rs`; `require_human` and `Actor` in `actor.rs`; `role_of` in `drive.rs`; `shown::parse`, `shown::parse_any`, `shown::missing`; `sync::unsent`; the session checks in `question.rs`; the model's `Debt::write` and the five other `write` functions, their events, and the property types in `note.rs` (`Priority`, `Effort`, `Severity`, `Evidence`, `note::Actor`, `Level`); `mismatch` and `verify` in the store; `write_history_at` in `tests/store/common.rs`; the fetch test and its private `by_hand` in `tests/store/verify.rs`, which is not in `touches` (write what you need in `notes.rs` or `common.rs`); `state_of`, `run_as`, `step`, `Repo`, `Pair` in the CLI test helpers. The six types are not re-exported at the crate root: use `minifactory_model::debt::Debt`, `plain_note::Note` and so on.

**Stop conditions.** If a change is needed outside `touches` (for example an exhaustive match on a command enum in another file), or a dependency must be added, stop and say so in the report. If the model refuses something this mission requires, or accepts something it requires refused, stop and say so: do not change the model. If a decision listed above looks wrong, stop and say so; do not edit it.
