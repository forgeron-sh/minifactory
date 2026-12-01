+++
id = "MIS-0075"
title = "Notes: the Defect and Risk entities in the model"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0006", "DEC-0009", "DEC-0010", "DEC-0046", "DEC-0047", "DEC-0048"]
context = ["CLAUDE.md", "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md", "work/missions/MIS-0074-the-note-base-and-the-debt-entity/mission.md", "work/missions/MIS-0074-the-note-base-and-the-debt-entity/report.md", "crates/minifactory-model/src/debt.rs", "crates/minifactory-model/src/note.rs", "crates/minifactory-model/src/progress.rs"]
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
  "crates/minifactory-model/src/defect.rs",
  "crates/minifactory-model/src/defect/**",
  "crates/minifactory-model/src/risk.rs",
  "crates/minifactory-model/src/risk/**",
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

MIS-0074 built in `minifactory-model` the shared note base of DEC-0046 (`note.rs`) and its first type, Debt (`debt.rs`, `DBT`), with the store and CLI arms its `EntityKind` forced. After this mission the model also holds the two note types with properties of their own, on the same base and the same pattern: Defect (`DEF-NNNN`, `severity`, `effort`, `evidence`, `actor`, `open` → `fixed` or `obsolete`, the life cycle of Debt) and Risk (`RSK-NNNN`, `severity`, `actor`, `open` → `mitigated`, `accepted` or `obsolete`, where `accepted` is a human gate), with the closed values of `severity`, `evidence` and `actor`. Unit tests in the model show every rule; the store and the CLI gain only the arms the two new `EntityKind` variants force, and refuse to show a defect or a risk. This is the second mission of the typed notes initiative; MIS-0076 adds Note, Trap and Alert.

This mission builds on MIS-0074 as committed at b8033a8. MIS-0074 is under review: if a fix round of it lands before this mission starts, build on that result instead, and say in the report which commit you started from.

## Scope

**Out of scope.**
- Note `NTE`, Trap `TRP`, Alert `ALR` and the property `level`: MIS-0076.
- Keeping defects and risks in the store (a `Stored` impl, allocate, append, list, sync of their content), and every CLI command on notes (`minifactory note ...`, `minifactory notes`): later missions of the initiative, as for Debt.
- The question joining the note base (DEC-0049), the notebook import, the skills writing notes, the initiative entity (DEC-0048), drive scopes (DEC-0047), rules (DEC-0050): later missions.
- Fix claims on a risk: DEC-0046 gives the claim to a defect or a debt only.
- Setting or changing a property after writing, changing title, body or links after writing, reopening a closed defect or risk, moving a risk from one closed status to another: no decision says who may.
- Factoring Debt and Defect onto one generic life cycle type: Debt's public types and tests stay as MIS-0074 left them (see Notes).
- `ui::kind_word`, `list`'s type names, `search --type` values and `minifactory log` without an identifier learning about defects and risks: nothing can store one yet.
- Changing a message or a rule of Debt.

**Accepted risks.**
- A ref under `refs/minifactory/defects/` or `refs/minifactory/risks/`, made by hand, is carried by `sync` unchecked (the transport's tampering arm returns no finding): the same bounded risk MIS-0074 accepted for debts, closed by the store mission.
- `validate` on a stored defect or risk cannot check the scope rules that need the author's session or the history of moves: as for Debt, the store's snapshot-equals-replay check covers it once they are stored.
- Defect's `apply` and `validate` repeat the structure of Debt's over Defect's own status and event types: the rules are the same and are tested on both, and a later hardening mission may factor them.

**Review focus.**
- The role × event table of milestones 3 and 4, with the human gate `Accepted` refused to the four agent roles (milestone 4).
- A stored risk `accepted` by a reviewer, and a stored defect or risk that breaks a rule its writing refuses (milestones 3 and 4), the lesson of NB-0007.
- Property texts with a space (`read only`, `normal use`, `plausible misuse`) and their near misses (milestone 2).
- An existing kind's behaviour changing because `EntityKind` gained two variants, including Debt's claim-link rule (milestone 1).

## Milestones

1. **`DEF-NNNN` and `RSK-NNNN` are entity kinds in the three crates, tests first.** `EntityKind` gains `Defect` (prefix `DEF`, name `defect`) and `Risk` (prefix `RSK`, name `risk`), in `ALL` after `Debt` (now ten); `DefectId` and `RiskId` come from `numbered_id!` (exists, reuse), each with its own counter; `EntityId` gains both; `WorkItemId` refuses `DEF-0001` and `RSK-0001`; `state_names` is `["open", "fixed", "obsolete"]` for `Defect` and `["open", "mitigated", "accepted", "obsolete"]` for `Risk`. Each exhaustive match on `EntityKind`, `EntityId` or `Named` gets an arm of its own per new variant, never a catch-all, in the files MIS-0074's milestone 1 changed (`id.rs`, `flow.rs`, `layout.rs` with folders `defects` and `risks`, `transport.rs` with no tampering finding, `counter_moved_back` for each counter and no mission, `tests/store/group.rs`'s `unreachable!()` arm, `read.rs`, `search.rs`, `logs.rs`) and in `debt.rs`'s `is_claim_link`, where both are refused as claim links. In the CLI, `show` and `log` of `DEF-0001` and `RSK-0001` exit 1 with one line naming the identifier and saying "defects are not kept in the store yet" or "risks are not kept in the store yet"; Debt's message is unchanged; `logs` of either joins the "only a session or a mission has a log" refusal. Tests first, each failing before the code: unit tests for parsing, printing, prefix, `ALL`, `WorkItemId`, `state_names`; rows for `defects` and `risks` in `tests/store/objects.rs`; one case per command and kind in `tests/cli/read.rs`. The existing count assertions that follow from `ALL` (`ALL.len()` in `id/tests.rs`, the refused claim links in `debt/tests.rs`) are updated to the new counts, and no other assertion changes. If an exhaustive match on these enums exists in a file outside `touches`, stop and say so in the report.

2. **The values of `severity`, `evidence` and `actor`, tests first.** `note.rs` gains three closed types on the pattern of `Priority` (exists, reuse its shape: `ALL`, `as_str`, `Display`, `FromStr`, serde as text): `Severity` (`critical`, `high`, `medium`, `low`), `Evidence` (`reproduced`, `read only`) and `Actor` (`normal use`, `plausible misuse`, `crafted`). Each parses from exactly its text, space included, prints it back and serializes as it. Each refusal is a new `NoteError` variant (`UnknownSeverity`, `UnknownEvidence`, `UnknownActor`) whose message lists the accepted values. `note.rs` still names no Debt, Defect or Risk, in code or comments. `Actor` is not re-exported from `lib.rs`: the CLI has its own `actor::Actor` for who runs a command. Unit tests first in `note/tests.rs`: every value round-trips; `Critical`, `urgent` as a severity, `read-only`, `read_only`, `readonly`, `Read only`, `read  only` (two spaces), `normal`, ` crafted`, `crafted ` and the empty text are refused, by `parse` and by deserializing. Leaves the entities to milestones 3 and 4.

3. **The Defect entity, written, read back and moved, tests first.** A new module `defect.rs` (tests in `defect/tests.rs`) holds `Defect`: `id: DefectId`, the `NoteBase`, `status: DefectStatus` (`open`, `fixed`, `obsolete`, with `ALL` and `as_str`), `severity`, `effort`, `evidence`, `actor` (each an `Option`, as Debt's properties), `claims: Vec<FixClaim>` and `record: Option<StatusRecord>` (both exist in `debt.rs`, reuse them as they are). `Defect::write` takes the id, title, body, scope, author, the author's session mission, links, then `Severity`, `Effort`, `Evidence`, `Actor` and the time, and requires all four. `DefectEvent` has the four events of `DebtEvent`, same names and fields. Every rule of Debt holds for Defect, with the same `Refusal` and `SnapshotIssue` variants naming the note as `EntityId::Defect`: the writing checks, the claim by `coder` or `fixer` with a `Code`, `FIX-` or `MIL-` link, `Fixed`, `Obsoleted` (reason on the title's rules) and `MovedToProject` by `reviewer` or the human, the open-only events, the time check, the checks in the order time, role, status, then the event's own rules, and every case of Debt's `validate`. `is_claim_link` and `is_reviewer_or_human` in `debt.rs` are reused, not copied. Unit tests first, one per rule of MIS-0074's milestones 3 and 4 applied to a defect, plus a stored defect with none of its four properties accepted and a JSON round trip.

4. **The Risk entity and its human gate, tests first.** A new module `risk.rs` (tests in `risk/tests.rs`) holds `Risk`: `id: RiskId`, the `NoteBase`, `status: RiskStatus` (`open`, `mitigated`, `accepted`, `obsolete`, with `ALL` and `as_str`), `severity` and `actor` (each an `Option`), `record: Option<StatusRecord>`; no claims. `Risk::write` requires a `Severity` and an `Actor`. `RiskEvent`, each with `by` and `at`: `Mitigated` by `reviewer` or the human; `Accepted` by the human only (DEC-0010), refused to the four agent roles with `Refusal::NoteRole`; `Obsoleted { reason }` by `reviewer` or the human, reason on the title's rules; `MovedToProject` by `reviewer` or the human, refused on a project-scope risk, allowed in every status. `Mitigated`, `Accepted` and `Obsoleted` are refused unless the risk is `open` (`NoteNotOpen`). `validate` applies the base checks as Debt does and refuses: a record that disagrees with the status (`NoteStatusRecord`), a reason on a mitigated or accepted risk (`NoteStatusRecord`), an obsolete risk with no reason (`NoteNoReason`), a mitigated or obsolete risk set by an agent other than `reviewer` (`NoteRecordRole`), an accepted risk set by any agent role, `reviewer` included, with a new `SnapshotIssue::NoteGateRole { note: EntityId, role: Role, status: &'static str }` whose message says only the human sets that status and names DEC-0010, and a record dated before `written_at`. Unit tests first: each of the five roles on each of the four events; each event on a mitigated, an accepted and an obsolete risk; an event before `written_at`; each `validate` case; `replay` of `Accepted` by the human giving a risk that passes `validate`; a JSON round trip.

## Checklist

- [ ] `DEF-0042` and `RSK-0042` parse as `EntityId::Defect` and `EntityId::Risk` and print back the same; the kinds have prefixes `DEF` and `RSK`, names `defect` and `risk`, are in `ALL` (ten kinds); both are refused as work items; `state_names` gives `open`, `fixed`, `obsolete` for `Defect` and `open`, `mitigated`, `accepted`, `obsolete` for `Risk`. Shown by unit tests that fail before the change.
- [ ] The store names `refs/minifactory/defects/DEF-0001`, `refs/minifactory/risks/RSK-0001`, `refs/minifactory/counters/defects` and `refs/minifactory/counters/risks`, and `named` reads each back as its entity or counter, shown by `tests/store/objects.rs`.
- [ ] `minifactory show`, `log` and `logs` of `DEF-0001` and of `RSK-0001` each exit 1 with one line naming the identifier; `show` and `log` say "defects are not kept in the store yet" or "risks are not kept in the store yet"; `show DBT-0001` still says "debts are not kept in the store yet". Shown by end-to-end tests in `tests/cli/read.rs`.
- [ ] Preserved behaviour: every existing test of the model, the store and the CLI passes with its assertions unchanged, apart from the count assertions named in milestone 1, the added arm in `tests/store/group.rs` and the added rows in `tests/store/objects.rs`. `git diff --stat` against the starting commit lists only files in `touches`.
- [ ] Every exhaustive match on `EntityKind`, `EntityId` and `Named` in the three crates has a `Defect` and a `Risk` arm of its own and no `_` arm was added, shown by `cargo build --workspace --all-targets` and by `git diff` of the files listed in milestone 1 containing no added `_ =>`.
- [ ] A claim link to a `DEF-` or `RSK-` identifier is refused on a debt and on a defect, at `apply` and by `validate`. Shown by unit tests.
- [ ] Every value of `severity`, `evidence` and `actor` listed in DEC-0046 parses, prints back and survives serde unchanged; each near miss listed in milestone 2 is refused by `parse` and by deserializing. `grep -inE "debt|defect|risk" crates/minifactory-model/src/note.rs` prints nothing. Shown by unit tests and the command.
- [ ] `Defect::write` returns an open defect with its four properties and no claim, and refuses each case `Debt::write` refuses (title, body, author, links, a link to itself, the five roles × own mission, other mission, `Project`, `Initiative`). Shown by unit tests.
- [ ] On a defect, `FixClaimed` is accepted from `coder` and `fixer` and refused from `author`, `reviewer` and the human, accepted with a `Code`, `FIX-` or `MIL-` link and refused with a `Drive` link or a link to each other kind of `EntityKind`; `Fixed`, `Obsoleted` and `MovedToProject` are accepted from `reviewer` and the human and refused from `author`, `coder` and `fixer`; on a fixed and an obsolete defect the first three are refused and `MovedToProject` is accepted; each event before `written_at` is refused; a refused event leaves the defect equal to what it was. Each refusal names `EntityId::Defect`. Shown by unit tests.
- [ ] `validate` refuses a stored defect for each case Debt's `validate` refuses, accepts one with no `severity`, `effort`, `evidence` or `actor`, and accepts the result of `replay` of a claim then a fix. Shown by unit tests.
- [ ] On a risk, `Mitigated`, `Obsoleted` and `MovedToProject` are accepted from `reviewer` and the human and refused from `author`, `coder` and `fixer`; `Accepted` is accepted from the human and refused from `author`, `coder`, `reviewer` and `fixer`; `Obsoleted` with a blank reason or a reason with a line break is refused; `MovedToProject` on a project-scope risk is refused. Shown by unit tests.
- [ ] On a mitigated, an accepted and an obsolete risk, `Mitigated`, `Accepted` and `Obsoleted` are refused and `MovedToProject` is accepted; each of the four events before `written_at` is refused; a refused event leaves the risk equal to what it was. Shown by unit tests.
- [ ] `validate` refuses a stored risk: open with a record; mitigated, accepted or obsolete without one; mitigated or accepted with a reason; obsolete without a reason; mitigated or obsolete set by `author`, `coder` or `fixer`; accepted set by each of the four agent roles, with `NoteGateRole` naming DEC-0010 in its message; a record before `written_at`; and each base case (title, body, author, links, a link to itself, the initiative scope). It accepts a risk with no `severity` and no `actor`, and the result of `replay` of `Accepted` by the human. A risk survives a JSON round trip unchanged; `"severity": "urgent"` does not deserialize. Shown by unit tests.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046 is the rule: the Defect and Risk rows, the property values, "Who moves a status". DEC-0010 makes `accepted` a gate passed by the human only.
- MIS-0074's mission and report: the pattern this mission repeats, the choices it made (check order, `Note*` variants, ten-parameter `write`), and what it left out.
- `debt.rs` is the entity to follow and holds `FixClaim`, `StatusRecord`, `is_claim_link` and `is_reviewer_or_human` to reuse. `note.rs` holds the base and `Priority`, the pattern of milestone 2. `progress.rs` holds `Refusal` and `SnapshotIssue` with the `Note*` variants.

**Choices made by the author.**
- Two missions instead of one: the five types with their arms come to seven or eight milestones. This one takes the two types with properties and a fix or gate life cycle; MIS-0076 takes Note, Trap and Alert, which add `level`, statuses other than `open`, and the alert's entity link.
- `mitigated` is set by a reviewer or the human, like `fixed`: DEC-0046 makes only `accepted` a human gate, and a mitigation is a claim about the work, which the reviewer judges as it judges a fix. No reason is required for `mitigated` or `accepted`, as none is for `fixed`: DEC-0046 asks a reason for `obsolete` only.
- Defect has its own `DefectStatus` and `DefectEvent`, equal in shape to Debt's: DEC-0046 gives each type its own life cycle, and sharing Debt's types would tie a later change of one to the other. The rule helpers and record types are shared, so a rule is not written twice in different words.
- `NoteGateRole` is new because `NoteRecordRole`'s message says "only a reviewer or the human", which is false for a gate. MIS-0076 reuses it for the alert.
- All properties are required at writing and optional when stored, as for Debt: DEC-0046 leaves them empty on imported notes.
- The CLI message names the kind in the plural ("defects", "risks"), the same words as the store folders, so each refusal says which kind is not kept.
- The type `Actor` keeps DEC-0046's property name; it is not re-exported at the crate root to avoid confusion with the CLI's `actor::Actor`.

**Existing code to reuse.** `numbered_id!` in `id.rs`, exists; `NoteBase::new`, `check_line`, `check_link`, `check_scope` in `note.rs`, exist; `FixClaim`, `StatusRecord`, `is_claim_link`, `is_reviewer_or_human` in `debt.rs`, exist (make the two functions visible to the crate, unchanged); `Refusal::Note*` and `SnapshotIssue::Note*` in `progress.rs`, exist; `debts_not_kept` in `read.rs`, exists, extend it to name the kind; `counter_moved_back` in `transport.rs`, exists.

**Notebook notes.** NB-0007 (fixed) is why `validate` re-checks every rule the writing enforces. NB-0079 (obsolete, now in the skill) is why every match is listed in milestone 1.

**Stop conditions.** If a change is needed outside `touches`, or a dependency must be added, stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it. If the starting commit's Debt code differs from b8033a8 in a way that changes a rule this mission repeats, follow the code you start from and say so in the report.
