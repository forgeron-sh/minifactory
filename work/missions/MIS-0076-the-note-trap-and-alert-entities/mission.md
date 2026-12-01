+++
id = "MIS-0076"
title = "Notes: the Note, Trap and Alert entities in the model"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0006", "DEC-0009", "DEC-0010", "DEC-0046", "DEC-0047", "DEC-0048"]
context = ["CLAUDE.md", "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md", "work/missions/MIS-0075-the-defect-and-risk-entities/mission.md", "work/missions/MIS-0075-the-defect-and-risk-entities/report.md", "crates/minifactory-model/src/risk.rs", "crates/minifactory-model/src/note.rs", "crates/minifactory-model/src/progress.rs"]
touches = [
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/tests.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/tests.rs",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/tests.rs",
  "crates/minifactory-model/src/defect/tests.rs",
  "crates/minifactory-model/src/plain_note.rs",
  "crates/minifactory-model/src/plain_note/**",
  "crates/minifactory-model/src/trap.rs",
  "crates/minifactory-model/src/trap/**",
  "crates/minifactory-model/src/alert.rs",
  "crates/minifactory-model/src/alert/**",
  "crates/minifactory-store/src/layout.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/objects.rs",
  "crates/minifactory-store/tests/store/group.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
]
drives = []
+++

## Objective

MIS-0074 built the shared note base and Debt; MIS-0075 added Defect, Risk and the values `severity`, `evidence` and `actor`. After this mission `minifactory-model` holds the last three note types of DEC-0046 on the same base and pattern: Note (`NTE-NNNN`, no property, `open` → `archived`), Trap (`TRP-NNNN`, no property, `active` → `obsolete`) and Alert (`ALR-NNNN`, `level`, `raised` → `acknowledged` → `closed`, both moves human gates, linking at least one entity), with the closed values of `level`. Unit tests in the model show every rule; the store and the CLI gain only the arms the three new `EntityKind` variants force, and refuse to show these notes. This is the third mission of the typed notes initiative and starts once MIS-0075 is valid.

## Scope

**Out of scope.**
- Keeping notes in the store and every CLI command on notes (`minifactory note ...`, `minifactory notes`): later missions.
- The question joining the note base (DEC-0049), the notebook import, the skills writing notes, the initiative entity (DEC-0048), drive scopes (DEC-0047): later missions.
- Rules raising alerts (DEC-0050): the rules mission; here an alert is raised by a role, and no `Role` for a rule is added.
- Fix claims on a note, a trap or an alert: DEC-0046 gives the claim to a defect or a debt only.
- Reopening an archived note, an obsolete trap or a closed alert; closing a raised alert without acknowledging it; changing `level`, title, body or links after writing: no decision says who may.
- `ui::kind_word` (whose `NB` prefix already says "note"), `list`'s type names, `search --type` values and `minifactory log` without an identifier: nothing can store these notes yet.
- Changing a message or a rule of Debt, Defect or Risk.

**Accepted risks.**
- Refs under `refs/minifactory/notes/`, `traps/` or `alerts/`, made by hand, are carried by `sync` unchecked: the same bounded risk MIS-0074 accepted for debts.
- `validate` cannot check the scope rules that need the author's session or the history of moves: as for Debt, covered once the store replays these notes.

**Review focus.**
- The role × event tables of milestones 2, 3 and 4, with `Acknowledged` and `Closed` refused to the four agent roles.
- The alert's order: `Closed` on a raised alert, `Acknowledged` twice, a close dated before the acknowledgment (milestone 4).
- An alert with links but no entity link, at writing and by `validate` (milestone 4).
- A stored note, trap or alert that breaks a rule its writing refuses (milestones 2 to 4).
- An existing kind's behaviour changing because `EntityKind` gained three variants (milestone 1).

## Milestones

1. **`NTE-NNNN`, `TRP-NNNN` and `ALR-NNNN` are entity kinds in the three crates, tests first.** `EntityKind` gains `Note` (`NTE`, `note`), `Trap` (`TRP`, `trap`) and `Alert` (`ALR`, `alert`), in `ALL` after `Risk` (now thirteen); `NoteId`, `TrapId` and `AlertId` come from `numbered_id!` (exists, reuse), each with its counter; `EntityId` gains the three; `WorkItemId` refuses them; `state_names` is `["open", "archived"]`, `["active", "obsolete"]` and `["raised", "acknowledged", "closed"]`. Each exhaustive match on `EntityKind`, `EntityId` or `Named` gets an arm of its own per new variant, never a catch-all, in the files MIS-0075's milestone 1 changed, with store folders `notes`, `traps` and `alerts`, and in `debt.rs`'s `is_claim_link`, which refuses all three. `show` and `log` of `NTE-0001`, `TRP-0001` and `ALR-0001` exit 1 with one line naming the identifier and saying "notes", "traps" or "alerts are not kept in the store yet"; `logs` of each joins the "only a session or a mission has a log" refusal; the messages for debts, defects and risks are unchanged. Tests first, each failing before the code, as in MIS-0075's milestone 1. The count assertions that follow from `ALL` (in `id/tests.rs`, `debt/tests.rs`, `defect/tests.rs`) are updated, no other assertion changes. If an exhaustive match on these enums exists in a file outside `touches`, stop and say so in the report.

2. **The Note entity, tests first.** A new module `plain_note.rs` (tests in `plain_note/tests.rs`) holds `Note`: `id: NoteId`, the `NoteBase`, `status: NoteStatus` (`open`, `archived`, with `ALL` and `as_str`), `record: Option<StatusRecord>` (exists in `debt.rs`, reuse). `Note::write` runs the base checks and refuses a link to itself, as `Debt::write` does, with no property. `NoteEvent`, each with `by` and `at`: `Archived` by `reviewer` or the human, refused unless `open` (`NoteNotOpen`); `MovedToProject` by `reviewer` or the human, refused on a project-scope note, allowed in every status. Checks in the order time, role, status, then the event's own rules. `validate` applies the base checks and refuses a record that disagrees with the status or holds a reason (`NoteStatusRecord`), a record by `author`, `coder` or `fixer` (`NoteRecordRole`) and a record before `written_at`. Unit tests first: each of the five roles on each event, each event on an archived note, an event before `written_at`, each `validate` case, a JSON round trip.

3. **The Trap entity, tests first.** A new module `trap.rs` (tests in `trap/tests.rs`) holds `Trap`: `id: TrapId`, the `NoteBase`, `status: TrapStatus` (`active`, `obsolete`), `record: Option<StatusRecord>`, no property. `TrapEvent`: `Obsoleted { reason }` by `reviewer` or the human, reason on the title's rules, refused unless `active`; `MovedToProject` as for Note. Because `NoteNotOpen`'s message says "only an open note can", a refusal for a status other than `open` uses a new `Refusal::NoteNotIn { note: EntityId, status: &'static str, event: &'static str, required: &'static str }` whose message names the status the event requires; milestone 4 reuses it. `validate` refuses what Debt's refuses for an obsolete record (no reason: `NoteNoReason`; wrong role: `NoteRecordRole`), an active trap with a record, an obsolete one without, and a record before `written_at`. Unit tests first, the same set as milestone 2 with `Obsoleted` and the reason's cases.

4. **The Alert entity, its entity link and its two human gates, tests first.** `note.rs` gains `Level` (`warning`, `critical`) on the pattern of `Severity`, refused otherwise with `NoteError::UnknownLevel`, and `NoteError::NoEntityLink` for a note that must link an entity and links none. A new module `alert.rs` (tests in `alert/tests.rs`) holds `Alert`: `id: AlertId`, the `NoteBase`, `status: AlertStatus` (`raised`, `acknowledged`, `closed`), `level: Level` (not an `Option`: no old note is imported as an alert), `acknowledged: Option<StatusRecord>`, `closed: Option<StatusRecord>`. `Alert::write` takes a `Level`, runs the base checks and refuses links holding no `NoteLink::Entity` with `NoEntityLink`. `AlertEvent`: `Acknowledged` by the human only, refused unless `raised`; `Closed` by the human only, refused unless `acknowledged`, and refused with a new `Refusal::NoteClosedBeforeAcknowledged` when dated before the acknowledgment; `MovedToProject` as for Note. Agent roles are refused both gates with `NoteRole`; a status refusal uses `NoteNotIn`. `validate` refuses: no entity link; records that disagree with the status (raised with either, acknowledged without the first or with the second, closed without both) or holding a reason (`NoteStatusRecord`); a record by any agent role, `reviewer` included (`NoteGateRole`, exists from MIS-0075); a record before `written_at`; a close before the acknowledgment (new `SnapshotIssue::NoteClosedBeforeAcknowledged`). Unit tests first: every `level` value and the near misses `Warning`, `critical `, `high`, empty; each role on each event; each event on each status; each `validate` case; `replay` of acknowledge then close passing `validate`; a JSON round trip.

## Checklist

- [ ] `NTE-0042`, `TRP-0042` and `ALR-0042` parse as `EntityId::Note`, `EntityId::Trap` and `EntityId::Alert` and print back the same; the kinds have the prefixes and names of milestone 1, are in `ALL` (thirteen kinds) and are refused as work items; `state_names` gives the statuses of milestone 1. Shown by unit tests that fail before the change.
- [ ] The store names `refs/minifactory/notes/NTE-0001`, `refs/minifactory/traps/TRP-0001`, `refs/minifactory/alerts/ALR-0001` and the counters `refs/minifactory/counters/notes`, `traps` and `alerts`, and `named` reads each back, shown by `tests/store/objects.rs`.
- [ ] `minifactory show`, `log` and `logs` of `NTE-0001`, `TRP-0001` and `ALR-0001` each exit 1 with one line naming the identifier; `show` and `log` say "notes", "traps" or "alerts are not kept in the store yet"; `show DBT-0001`, `DEF-0001` and `RSK-0001` print the same as before. Shown by end-to-end tests in `tests/cli/read.rs`.
- [ ] Preserved behaviour: every existing test of the three crates passes with its assertions unchanged, apart from the count assertions named in milestone 1, the added arm in `tests/store/group.rs` and the added rows in `tests/store/objects.rs`. `git diff --stat` against the starting commit lists only files in `touches`.
- [ ] Every exhaustive match on `EntityKind`, `EntityId` and `Named` in the three crates has a `Note`, a `Trap` and an `Alert` arm of its own and no `_` arm was added, shown by `cargo build --workspace --all-targets` and by `git diff` containing no added `_ =>`.
- [ ] A claim link to an `NTE-`, `TRP-` or `ALR-` identifier is refused on a debt and on a defect. Shown by unit tests.
- [ ] `Note::write`, `Trap::write` and `Alert::write` refuse each case `Debt::write` refuses (title, body, author, links, a link to itself, the five roles × own mission, other mission, `Project`, `Initiative`). Shown by unit tests.
- [ ] On a note, `Archived` and `MovedToProject` are accepted from `reviewer` and the human and refused from `author`, `coder` and `fixer`; on an archived note `Archived` is refused and `MovedToProject` accepted; `MovedToProject` on a project-scope note is refused. Shown by unit tests.
- [ ] On a trap, `Obsoleted` and `MovedToProject` are accepted from `reviewer` and the human and refused from `author`, `coder` and `fixer`; `Obsoleted` with a blank reason or a line break is refused; on an obsolete trap `Obsoleted` is refused with `NoteNotIn` naming `active`, and `MovedToProject` accepted. Shown by unit tests.
- [ ] Every value of `level` parses, prints back and survives serde; `Warning`, `critical `, `high` and the empty text are refused by `parse` and by deserializing. An alert written with no link, or with only `Code` and `Drive` links, is refused with `NoEntityLink`; with one `Entity` link it is accepted, for each of the five roles at its allowed scope. Shown by unit tests.
- [ ] On an alert, `Acknowledged` and `Closed` are accepted from the human and refused from `author`, `coder`, `reviewer` and `fixer`; `Closed` on a raised alert, `Acknowledged` on an acknowledged or a closed alert, and `Closed` on a closed alert are refused with `NoteNotIn`; `Closed` dated before the acknowledgment is refused with `NoteClosedBeforeAcknowledged`; `MovedToProject` follows the rule of the note. Shown by unit tests.
- [ ] For the note, the trap and the alert: each event before `written_at` is refused, and a refused event leaves the entity equal to what it was. Shown by unit tests.
- [ ] `validate` refuses a stored note, trap or alert for each case listed in milestones 2, 3 and 4, and the base cases (title, body, author, links, a link to itself, the initiative scope); it accepts the result of `replay` of `Archived`, of `Obsoleted`, and of `Acknowledged` then `Closed` by the human. Each type survives a JSON round trip unchanged. Shown by unit tests.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046 is the rule: the Note, Trap and Alert rows, the values of `level`, "Who moves a status" with the human gates and the alert's link.
- MIS-0075's mission and report: the pattern this mission repeats for the kinds and the entities, and `NoteGateRole`. `risk.rs` is the closest entity, with a gate and no claim.
- `note.rs` holds the base and the property pattern; `progress.rs` holds the `Note*` variants.

**Choices made by the author.**
- This mission is the second half of the split of the five types (see MIS-0075's Notes).
- `archived` is set by a reviewer or the human, like `obsolete`: DEC-0046 lets no agent other than the reviewer close a note's life, and `archived` is not listed as a gate. It needs no reason, as `fixed` needs none.
- "Anyone may raise an alert" (DEC-0046) is read as every role of the five may write one; the scope rules of the base still hold, so an agent raises one at its own mission's scope and only a reviewer or the human at the project scope. The alternative, any role at the project scope, would contradict the general scope rule of the same decision.
- An alert goes `raised` → `acknowledged` → `closed` in that order only, as DEC-0046 draws it; closing a raised alert directly is out of scope.
- An alert's link must be an `Entity` link: DEC-0046 says it links to at least one entity. Code and drive links are allowed beside it.
- `level` is required on a stored alert: DEC-0046's import maps no old kind to Alert, so no alert has an empty level.
- The Note entity lives in `plain_note.rs` because `note.rs` is the shared base; the type keeps DEC-0046's name `Note`.
- `NoteNotIn` is new because `NoteNotOpen`'s message names `open`; Note keeps `NoteNotOpen`, whose required status is `open`.

**Existing code to reuse.** `numbered_id!` in `id.rs`; `NoteBase`, `check_line` and the property pattern in `note.rs`; `StatusRecord`, `is_reviewer_or_human` and `is_claim_link` in `debt.rs`; `Refusal::Note*`, `SnapshotIssue::Note*` and `NoteGateRole` in `progress.rs`; the not-kept failure in `read.rs`. All exist once MIS-0075 is merged.

**Stop conditions.** If MIS-0075 is not valid when this mission starts, stop. If a change is needed outside `touches`, or a dependency must be added, stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it.
