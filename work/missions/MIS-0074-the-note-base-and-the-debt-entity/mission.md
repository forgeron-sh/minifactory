+++
id = "MIS-0074"
title = "Notes: the shared note base and the Debt entity in the model"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0006", "DEC-0009", "DEC-0046", "DEC-0047", "DEC-0048"]
context = ["CLAUDE.md", "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md", "work/decisions/DEC-0047-drives-have-four-scopes.md", "crates/minifactory-model/src/question.rs", "crates/minifactory-model/src/id.rs", "crates/minifactory-model/src/progress.rs"]
touches = [
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/tests.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/**",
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

DEC-0046 replaces the notebook's free files with typed note entities on a shared base. Today `minifactory-model` has no note at all: findings live as files in `work/notebook/`. After this mission, the model holds the shared note base (title, body with its cap, scope, author, links, time written), the closed property values `priority` and `effort`, and the first note entity, Debt (`DBT-NNNN`, its own `EntityKind` and counter), with its life cycle `open` → `fixed` or `obsolete` and the rules of who may write it at which scope and who may move its status. Unit tests in the model show every rule; the store and the CLI only gain the arms the new `EntityKind` variant forces, and refuse to show a debt. This is the first mission of the typed notes initiative; MIS-0075 adds the other types on the same base.

## Scope

**Out of scope.**
- Note `NTE`, Defect `DEF`, Risk `RSK`, Trap `TRP`, Alert `ALR`, and the properties `severity`, `evidence`, `actor`, `level`: MIS-0075 adds them on this base.
- Keeping debts in the store (a `Stored` impl, allocate, append, list, sync of their content), and every CLI command on notes (`minifactory note ...`, `minifactory notes` replacing `minifactory notebook`): later missions of the initiative. This mission gives the store only the folder name `debts` and the arms the compiler requires.
- The question taking the note base (DEC-0049), the import of the `notebook` drive and of `work/notebook/`, the skills writing notes through the CLI, rules (DEC-0050): later missions.
- The initiative entity (DEC-0048) and an `InitiativeId`: the initiative scope exists as a value and is refused at writing (see Notes).
- Drive scopes (DEC-0047): `drive::Scope` (`mission`, `shared`) stays as it is; the note scope is a separate type.
- Setting or changing `priority` and `effort` after writing, changing title, body or links after writing, moving a note to a mission or initiative scope, reopening a fixed or obsolete debt: no decision says who may, and nothing needs them before the store mission.
- `ui::kind_word`, `list`'s type names, `search --type` values and `minifactory log` without an identifier learning about debts: nothing can store one yet.
- Open notebook notes on touched files (NB-0152, NB-0153, NB-0207 on `transport.rs`; NB-0165, NB-0197 on `read.rs`; NB-0189 on `logs.rs`; NB-0186 on `flow.rs`): unrelated to this change, not settled here.

**Accepted risks.**
- A debt ref under `refs/minifactory/debts/`, made by hand or by a later version, is carried by `sync` and its snapshot is not checked against its history (the transport's tampering arm for a debt returns no finding): nothing in this version writes one, and the store mission replaces the arm with the real check.
- `validate` on a stored debt cannot tell whether an agent author's mission scope was its own session's mission, nor whether a project-scope debt written by a `coder` was moved there by a reviewer: the entity alone does not hold that. The store's check that a snapshot equals its replay covers it once debts are stored.
- A debt read from storage may have no `priority` or no `effort`: DEC-0046 leaves them empty on imported notes, so `validate` accepts their absence; writing a new debt requires both.

**Review focus.**
- The role × event table of milestone 4: each of the five roles on each of the four events, allowed and refused.
- The role × scope table of milestone 2, with an agent writing at another mission's scope and every role at the initiative scope.
- Boundary values of milestone 2: title 120/121 characters, body 2048/2049 bytes, commit 6/7/40/64/65 hex digits.
- A stored debt that breaks a rule its writing refuses (milestone 3), the lesson of NB-0007.
- An existing kind's behaviour changing because `EntityKind` gained a variant (milestone 1): parsing, refs, `list`, `show`, `log`, `search`.

## Milestones

1. **`DBT-NNNN` is an entity kind in the three crates, tests first.** `EntityKind` gains `Debt`, prefix `DBT`, name `debt`, in `ALL` (now eight); `DebtId` comes from the `numbered_id!` macro (exists, reuse) with its own counter; `EntityId` gains `Debt`; `WorkItemId` refuses `DBT-0001`; `state_names(EntityKind::Debt)` is `["open", "fixed", "obsolete"]`. Every exhaustive match on `EntityKind`, `EntityId` or `Named` gets its own `Debt` arm, never a catch-all, in: `id.rs`, `flow.rs`; the store's `layout.rs` (folder `debts`), `transport.rs` (tampering: no finding for a debt entity, `counter_moved_back::<DebtId>` for its counter; `mission_of`: none), `tests/store/group.rs` (the `unreachable!()` arm, no assertion changed); the CLI's `read.rs`, `search.rs`, `logs.rs`. In the CLI, `show DBT-0001` and `log DBT-0001` exit 1 with one line naming `DBT-0001` and saying debts are not kept in the store yet; `logs DBT-0001` joins the existing "only a session or a mission has a log" refusal; the `list` and `search` arms, unreachable from the parser, return the same failure as `show`. Tests written first, each failing before the code: unit tests for parsing, printing, prefix, `ALL`, `WorkItemId` and `state_names`; a row for `debts` in the ref and counter tables of `tests/store/objects.rs`, plus `named` on both refs; one case per command above in `tests/cli/read.rs`. If an exhaustive match on these enums exists in a file outside `touches`, stop and say so in the report.

2. **The note base and its property values, tests first.** A new module `note.rs` (tests in `note/tests.rs`) holds what every note type shares and names no Debt type:
   - `NoteBase`: `title`, `body`, `scope`, `author`, `links`, `written_at` (a `Timestamp`, exists). Each type holds its own `id` and `status` beside it.
   - `title`: not blank, no control character, at most 120 characters (counted as `char`s). `body`: may be empty, at most `MAX_BODY_BYTES = 2048` bytes, no control character other than `\n` and `\t`.
   - `NoteScope`: `Project`, `Mission(MissionId)`, `Initiative` (no identifier).
   - `NoteAuthor { role, session: Option<SessionId> }`: an agent role (`author`, `coder`, `reviewer`, `fixer`) has a session, the human has none.
   - `NoteLink`: `Code { path, commit }`, `Drive { drive: DriveId, path }`, `Entity(EntityId)`. Paths pass `check_path` (exists in `drive/content.rs`, reuse). `commit` is 7 to 64 lowercase hex digits. Two equal links are refused.
   - `Priority` (`urgent`, `high`, `medium`, `low`) and `Effort` (`XS`, `S`, `M`, `L`, `XL`): parsed from exactly that text, printed back the same, serialized as that text.
   - One check, used by every type at writing: given the author and, for an agent, the mission of its session, a `Mission` scope is allowed to the human for any mission and to an agent for its own mission only; `Project` to `reviewer` and the human only; `Initiative` to nobody, with an error naming DEC-0048.
   Errors in one `NoteError` (thiserror), one variant per refused case above. Unit tests for each accepted and refused case, written first. Leaves Debt to milestone 3.

3. **The Debt entity as written and as read back, tests first.** A new module `debt.rs` (tests in `debt/tests.rs`) holds `Debt`: `id: DebtId`, the `NoteBase`, `status: DebtStatus` (`open`, `fixed`, `obsolete`, with `ALL` and `as_str` as in `QuestionState`), `priority: Option<Priority>`, `effort: Option<Effort>`, the fix claims (empty at writing), and, once fixed or obsolete, who set it, when, and for obsolete the reason. `Debt::write` takes the id, title, body, scope, author, the author's session mission, links, a `Priority`, an `Effort` and the time, runs the checks of milestone 2, refuses a link to the debt itself, and returns an open debt. `Snapshot::validate` (the trait exists in `progress.rs`) refuses a stored debt that breaks a rule of milestone 2 on title, body, author or links, has the `Initiative` scope (the other scope rules need the author's session and the moves, which the entity does not hold), links to itself, holds a claim by a role other than `coder` or `fixer` or with a link milestone 4 refuses, has a time before `written_at`, or whose status and its record disagree (open with a record, fixed or obsolete without one, set by a role other than `reviewer` or the human, obsolete without a reason). New `SnapshotIssue` variants name the note by `EntityId`, not `DebtId`, so MIS-0075 reuses them. A debt survives a JSON round trip unchanged; JSON with `"priority": "huge"` or an id `DEC-0001` does not deserialize. Unit tests per case, written first.

4. **Who moves a debt's status, tests first.** `DebtEvent` has four events, each with `by: Role` and `at: Timestamp`, applied by `Snapshot::apply`:
   - `FixClaimed { link }`: by `coder` or `fixer`; the link is a `Code` link or an `Entity` link to a `FIX-` or `MIL-` identifier; the claim is recorded and the status stays `open`.
   - `Fixed`: by `reviewer` or the human.
   - `Obsoleted { reason }`: by `reviewer` or the human; the reason follows the title's rules.
   - `MovedToProject`: by `reviewer` or the human; refused when the scope is already `Project`; allowed in every status.
   `FixClaimed`, `Fixed` and `Obsoleted` are refused unless the debt is `open`. Every event with `at` earlier than `written_at` is refused. New `Refusal` variants name the note by `EntityId` and, for a role refusal, the role and the event. Unit tests written first: each of the five roles on each of the four events; each link kind of `NoteLink` and each identifier kind of `EntityKind` as a claim link; each event on a fixed and on an obsolete debt; an event before `written_at`; `replay` of claim then fix giving a fixed debt that passes `validate`.

## Checklist

- [ ] `DBT-0042` parses as `EntityId::Debt` and prints back the same; `EntityKind::Debt` has prefix `DBT`, name `debt`, is in `ALL`; `DBT-0001` is refused as a work item; `state_names(EntityKind::Debt)` is `open`, `fixed`, `obsolete`. Shown by unit tests that fail before the change.
- [ ] The store names `refs/minifactory/debts/DBT-0001` and `refs/minifactory/counters/debts`, and `named` reads both back as a debt entity and the debt counter, shown by `tests/store/objects.rs`.
- [ ] `minifactory show DBT-0001`, `log DBT-0001` and `logs DBT-0001` each exit 1 with one line naming `DBT-0001`, and the first two say debts are not kept in the store yet, shown by end-to-end tests in `tests/cli/read.rs`.
- [ ] Preserved behaviour: every existing test of the model, the store and the CLI passes with its assertions unchanged, apart from the added `Debt` arm in `tests/store/group.rs` and the added rows in `tests/store/objects.rs`. `git diff --stat` against the base commit lists only files in `touches`.
- [ ] Every exhaustive match on `EntityKind`, `EntityId` and `Named` in the three crates has a `Debt` arm of its own and no `_` arm was added, shown by `cargo build --workspace --all-targets` (those matches have no catch-all, so a missing arm fails it) and by `git diff` of the files listed in milestone 1 containing no added `_ =>`.
- [ ] `note.rs` names no Debt type: `grep -in "debt" crates/minifactory-model/src/note.rs` prints nothing.
- [ ] Title: blank, whitespace only, a line break, an escape character and 121 characters are refused; 120 characters, multibyte included, are accepted. Body: empty and 2048 bytes are accepted; 2049 bytes, `\r` and an escape character are refused; `\n` and `\t` are accepted. Shown by unit tests.
- [ ] Links: a `Code` or `Drive` path that is empty, absolute, or has a `..`, `.` or empty segment is refused; a commit of 6 or 65 hex digits, with an uppercase letter or a non-hex character is refused, and of 7, 40 and 64 accepted; two equal links are refused; a link to the debt itself is refused at writing and by `validate`. Shown by unit tests.
- [ ] Every value of `priority` and `effort` listed in DEC-0046 parses and prints back; `xs`, `Xs`, `huge`, `critical` (as a priority), the empty text and ` high` are refused, also when deserializing. Shown by unit tests.
- [ ] Author: each agent role with a session and the human without one are accepted; an agent role without a session and the human with one are refused, at writing and by `validate`. Shown by unit tests.
- [ ] Scope at writing, for the five roles `author`, `coder`, `reviewer`, `fixer` and the human: its own mission's scope is accepted for each agent role; another mission's scope is refused for each agent role and accepted for the human; `Project` is accepted for `reviewer` and the human and refused for `author`, `coder`, `fixer`; `Initiative` is refused for all five with an error naming DEC-0048. Shown by unit tests.
- [ ] `FixClaimed` is accepted from `coder` and `fixer` and refused from `author`, `reviewer` and the human; with a `Code` link or a link to a `FIX-` or `MIL-` identifier it is accepted, with a `Drive` link or a link to an identifier of each other kind of `EntityKind` it is refused; after it the debt is still `open` and holds the claim. Shown by unit tests.
- [ ] `Fixed`, `Obsoleted` and `MovedToProject` are accepted from `reviewer` and the human and refused from `author`, `coder` and `fixer`; `Obsoleted` with a blank reason or a reason with a line break is refused; `MovedToProject` on a project-scope debt is refused. Shown by unit tests.
- [ ] On a fixed and on an obsolete debt, `FixClaimed`, `Fixed` and `Obsoleted` are refused and `MovedToProject` is accepted; any of the four events dated before `written_at` is refused; a refused event leaves the debt equal to what it was. Shown by unit tests.
- [ ] `validate` refuses a stored debt for each case listed in milestone 3, accepts one with no `priority` and no `effort`, and accepts the result of `replay` of a claim then a fix. A debt survives a JSON round trip unchanged. Shown by unit tests.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046 is the rule this mission builds: the base, the Debt row of its table, the property values, "Who moves a status".
- DEC-0047 gives the three note scopes; its drive scopes are not built here.
- `question.rs` is the latest entity and the pattern to follow: struct, `check` before allocation, constructor, state enum with `ALL` and `as_str`, event enum, `Snapshot` with `apply` and `validate`, errors in `progress.rs`, tests in a `tests.rs` beside the module.
- `id.rs` holds `EntityKind`, the `numbered_id!` macro and the matches milestone 1 extends; its `NumberedId` doc says "seven identifier types", which becomes eight.
- `progress.rs` holds `Snapshot`, `Refusal`, `SnapshotIssue`, `Timestamp` and the existing `ControlCharacter` issue.

**Choices made by the author.**
- The initiative scope is a value with no identifier, and writing at it is refused. DEC-0048 is not built, so no `InitiativeId` exists; an identifier-less initiative written now would be ambiguous once two initiatives exist and could not be migrated. Since no debt can carry it, the initiative mission can give it an identifier without converting stored data.
- The base is a `NoteBase` held by each type, with the id and status kept per type: DEC-0046 gives each type its own prefix and its own life cycle, so neither can be shared.
- Events carry `by: Role` so the rule of who moves a status lives in the model's `apply`, not in a CLI check; the store still records the actor of each commit as it does today.
- New `Refusal` and `SnapshotIssue` variants name the note by `EntityId` so Defect, which shares Debt's life cycle, reuses them in MIS-0075.
- `MAX_BODY_BYTES = 2048`: the longest body in `work/notebook/` on 2026-12-01 was 1391 bytes (median 439, measured over the 231 notes), so every existing note fits while a note stays short. The title cap of 120 characters and the reason following the title's rules are the author's choice for a one-line field.
- A fix claim needs a `Code` link or a link to a fix item or milestone: DEC-0046 says the claim is "a link from its fix", which is a commit or the work item that made it.
- Any entity identifier may be linked, not only notes, missions and decisions: the list in DEC-0046 is of examples, and a closed list would need changing with each new type.
- `NoteScope` is not `drive::Scope`: the drive type keeps DEC-0004's values until the DEC-0047 mission.
- The CLI refuses `show` and `log` of a debt rather than saying it does not exist: a debt ref could exist and the store cannot read it yet.

**Existing code to reuse.** `numbered_id!` and `parse_numbered` in `id.rs`, exist; `check_path` in `drive/content.rs`, exists; `Timestamp`, `Snapshot`, `Refusal`, `SnapshotIssue` in `progress.rs`, exist; `Role` and `Role::is_human` in `role.rs`, exist; `counter_moved_back` in `transport.rs`, exists; the "only a session or a mission has a log" arm in `logs.rs`, exists.

**Notebook notes.** NB-0007 (fixed) is why milestone 3's `validate` re-checks every rule the writing enforces. NB-0079 (obsolete, now in the skill) is why every match is listed in milestone 1. The open notes on touched files are listed under Out of scope and stay open.

**Stop conditions.** If a change is needed outside `touches`, or a dependency must be added, stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it.
