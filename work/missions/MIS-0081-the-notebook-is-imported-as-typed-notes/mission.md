+++
id = "MIS-0081"
title = "Notes: the human imports the notebook drive once, each old note becoming a typed note"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0001", "DEC-0006", "DEC-0010", "DEC-0034", "DEC-0035", "DEC-0041", "DEC-0046", "DEC-0049"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/decisions/DEC-0049-a-question-may-be-blocking-or-not.md",
  "work/missions/MIS-0077-notes-are-kept-in-the-store-and-written-through-the-cli/report.md",
  "work/missions/MIS-0080-a-question-is-a-note-blocking-or-not/report.md",
  ".claude/skills/review-mission/references/note-template.md",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/note.rs",
]
touches = [
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/tests/fixtures/notebook/**",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/note_import.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/race.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The old notes still live only in the drive named `notebook` (DEC-0005): free files, one per note, TOML front matter between `+++` lines, read by `minifactory notebook`. MIS-0074 to MIS-0078 and MIS-0080 built the seven typed notes of DEC-0046 and DEC-0049 (Debt, Defect, Risk, Note, Trap, Alert, Question) and the commands that write and read them. After this mission the human runs `minifactory note import`, once, and each note file of the last save of the `notebook` drive becomes one typed note at the project scope, by the mapping of DEC-0046's Consequences, keeping a drive link to its old file. A second run creates nothing. The command prints, per file, what it became or why it was skipped. The drive itself is left as it is: `minifactory notebook` already calls it an archive (MIS-0078). This mission starts from MIS-0080 once it is valid.

## Scope

**Out of scope.**
- The role skills and instructions writing and reading notes through the CLI instead of the `notebook` drive: the next mission of the initiative.
- Marking the `notebook` drive read-only, or refusing `drive save` on it: no drive event exists for it, and drive scopes and writers are DEC-0047's mission. `notebook` keeps reading the drive unchanged.
- Importing this repository's `work/notebook/`: DEC-0001, this repository does not run on Minifactory. Its files serve as test fixtures only.
- Filling `severity`, `priority` or `effort`, or any property from text that is not exactly one of its closed values: DEC-0046 leaves missing properties empty.
- Updating a note already imported when its old file changed after the import, or reading a save other than the last.
- Any change to `minifactory-model` or `minifactory-store`: the model's fields are public, and `Trap::write`, `Note::write` and `Question::write` exist (see Notes).
- Initiatives, drive scopes, rules (DEC-0047, DEC-0048, DEC-0050), and alerts (no old kind maps to Alert).

**Accepted risks.**
- Every imported note has the import's time as `written_at`, and its moves the same time: the old files carry no date. Ages counted by a later rule start at the import.
- Idempotence rests on the drive link: a file renamed in the drive after an import is imported again under its new path.
- Titles come from the file name, which the old reviewers cut near 50 characters (`A mission that adds an entitykind variant in its m`): the full text is in the body.
- Until the next mission, a reviewer may still save a note to the drive. A later run of `note import` imports it and reports the others as `already`.

**Review focus.**
- The mapping table of milestone 1 for each of the 13 kind values and each of the three old statuses, including the four types without `fixed` (milestone 1).
- The drift of real files: `file = "review method"`, a commit that is not a sha, free-text `actor` and `evidence`, `fixed_by`, long dispositions, the longest body (milestone 1).
- Each skip reason of milestone 1 and that a skipped file writes nothing and moves no counter (milestones 1 and 2).
- A second run, a run after a crash left a note in its first status, and `--dry-run`: what each writes (milestone 3).
- The gate: each agent role refused before the store is opened, the marker check and the store lock (milestone 2).

## Milestones

1. **Each old note file maps to one planned typed note or one skip reason, tests first.** A pure function in a new module `note/import.rs` takes a file's path in the drive, its bytes and the drive's identifier, and returns either the planned note (type, target status, title, body, links, properties, and the reason or answer of its move) or a skip reason. `split` and `field` exist in `notebook.rs`: make them `pub(crate)` and reuse them. Type by `kind`: `defect` Defect; `risk` Risk; `trap` Trap; `question` Question; `design`, `refactor`, `smell`, `improvement`, `wording`, `gap`, `test` Debt; `process` and no `kind` Note. Target status by old status `open`/`fixed`/`obsolete`: Debt and Defect `open`/`fixed`/`obsolete`; Risk `open`/`mitigated`/`obsolete`; Trap `active`/`obsolete`/`obsolete`; Note `open`/`archived`/`archived`; Question `open`/`answered`/`answered`. An `obsolete` move's reason is `<old status> in the notebook as <NB-ID>`; a question's answer is its `disposition` when present and not `none`, else that same line. Title: the file name without `NB-NNNN-` and `.md`, hyphens as spaces, first letter upper case; with no such slug, the first non-blank line of the text, cut to 119 characters and `…` when over 120. Body: the text after the front matter with its outer blank lines trimmed, a blank line, then in this order and each only when it applies: `notebook: <NB-ID>` (always), `source: `, `kind: `, `file: ` and `commit: ` (when no code link was made), `actor: ` and `evidence: ` (when not stored as a property), `fixed by: ` (from `fixed_by`), and last `disposition: ` (when present and not `none`). A question's text is the title, a blank line, the body. Links: always `<DRV-ID>:<path>` to the old file; plus `<file>@<commit>` when `file` holds no whitespace and the model's `check_link` accepts it. Properties: a Defect keeps `evidence` and `actor`, a Risk `actor`, when the value is exactly one of DEC-0046's; every other property is empty. Skip reasons, a closed list: not UTF-8; no front matter; front matter not TOML; no `id` or an `id` not `NB-` and four digits; no `status` or one not `open`, `fixed` or `obsolete`; a `kind` outside the 13 values above; a key outside `id`, `status`, `source`, `file`, `commit`, `kind`, `actor`, `evidence`, `disposition`, `fixed_by`; one of those keys not a string; no text after the front matter; a title or body the model refuses (`check_line`, `check_body`), with its message. Fixtures first (see Notes), then unit tests in `note/import/tests.rs`, written first: each fixture's planned note in full (type, status, title, body, links, properties), and one synthetic file per skip reason.

2. **`minifactory note import` writes the planned notes, a human gate, tests first.** A subcommand `Import` of `NoteCommand` with `--dry-run` (milestone 3); `Command::writes` classes it a write; help: "Import the notes of the archive drive named notebook, once (DEC-0046). A human gate." `require_human` (exists) runs first: an agent role exits 3 naming `note import` and DEC-0010, and the store is not opened. The drive is found by `find` (exists in `notebook.rs`, make it `pub(crate)`); none exits 1 with one line saying no drive named `notebook` exists. The last save is read as `notebook` reads it. Files go in path order, under one `writer` (exists) for the whole run, each file its own `retried` attempt; a second file with an `id` met earlier in the run is skipped naming the first path. Each planned note is created by the human at the project scope (a Question non-blocking, no options), then its move appended by the human when its target is not its first status. Plain output, one line per file: `imported <path> <ID> <type> <status>` or `skipped <path> <reason>`, then `import <DRV-ID> done imported <n> completed <n> already <n> skipped <n>`, then the `unsent` lines (`sync::unsent`, exists) when an authority is set. Type words as `note write`, and `question`. Human form: the count line, each skipped line, `→ minifactory notes --all`. JSON: one object with `drive`, `dry_run`, the four counts, and `files`, each with `path`, `outcome`, `id`, `type`, `status`, `reason` (null when absent). Exit 0 when the run ends, skips included. `marker.rs` and `race.rs` gain a row each; the guide gains a row. End-to-end tests first in `tests/cli/note_import.rs`.

3. **A second run, a completed note and a dry run write only what is missing, tests first.** Before writing, the command reads every stored note of the six types and every question, and takes those holding a drive link equal to `<notebook DRV-ID>:<path>`, the first in identifier order when several do. Such a file is not created again: when that note is in its first status and the planned target is another, the missing move is appended and the line is `completed <path> <ID> <type> <status>`; otherwise the line is `already <path> <ID> <type> <status>` and nothing is written. With `--dry-run` nothing is written and no counter moves: lines read `would-import <path> - <type> <status>` and `would-complete <path> <ID> <type> <status>`, `already` and `skipped` as in a run, the count line says `dry-run` in place of `done`, and `unsent` lines are not printed. End-to-end tests first: a second run, a hand-made first-status note linking a fixture path, a dry run before and after a run.

## Checklist

- [ ] For each fixture file listed in Notes, the planned note has the type, target status, title, body, links and properties that milestone 1 states, compared in full. Shown by unit tests in `note/import/tests.rs`.
- [ ] Each of the ten skip reasons of milestone 1 is returned for its synthetic file, with a one-line reason naming the field or rule; `README.md` and `TRIAGE-2026-11-27.md` give "no front matter". Shown by unit tests.
- [ ] `file = "review method"` with a valid sha (NB-0018), and a commit `"review-2 and review-3"` (NB-0017), give no code link and `file:` and `commit:` lines in the body; a valid path and sha give the link `<file>@<commit>` and no such lines. Shown by unit tests.
- [ ] A Defect with `evidence = "reproduced"` and `actor = "normal use"` stores both; `actor = "maintainer"` on a risk (NB-0226) and `evidence = "read the code"` leave the property empty and add the `actor:` or `evidence:` line. Debt, Note, Trap and Question store no property. Shown by unit tests.
- [ ] `disposition = "none"` adds no line; any other disposition is the body's last line; NB-0079, the longest real body, is planned under 2048 bytes; a synthetic text that makes the body over 2048 bytes is skipped with the model's message. Shown by unit tests.
- [ ] `note import` by the human on a `notebook` drive holding the fixtures exits 0 and creates one note per importable fixture, at the project scope, author human: `notes --all --json` lists each with the type, status, title and links of the plan, the risk fixed in the notebook `mitigated`, the trap fixed `obsolete` with reason `fixed in the notebook as NB-0055`, the note fixed `archived`, the question fixed `answered`, every question `blocking` false. Shown by an end-to-end test.
- [ ] The plain output has one line per file of the drive in path order and the count line with the right counts; the JSON holds the same; the human form holds the count line and the skipped lines only. Shown by end-to-end tests.
- [ ] A skipped file writes nothing: a drive holding only skipped files leaves `state_of` equal before and after, and no counter moves. A second file with the `id` of an earlier one is skipped naming the earlier path, and the earlier one is imported. Shown by end-to-end tests.
- [ ] `note import` by each of the four agent roles exits 3 with one line naming `note import` and DEC-0010, inside a repository and outside one; a repository with no drive named `notebook` exits 1 and writes nothing. Shown by end-to-end tests.
- [ ] A second `note import` exits 0, prints `already` for each imported file and `imported 0`, and leaves `state_of` equal. A note created by hand at its first status with a drive link to a fixture whose plan is `fixed` is reported `completed` and reads back `fixed`, with no second note for that file. Shown by end-to-end tests.
- [ ] `note import --dry-run` before any run prints `would-import` lines and `dry-run` in the count line and leaves `state_of` equal; after a run it prints `already` lines. Shown by end-to-end tests.
- [ ] `note import` refuses a malformed role marker as DEC-0035 says (`tests/cli/marker.rs`) and waits for a held store lock, then fails naming it with nothing written (`tests/cli/race.rs`).
- [ ] Preserved behaviour: `minifactory notebook` prints what it printed before (`tests/cli/notebook.rs` unchanged and passing), and every existing test passes with its assertions unchanged, apart from the rows and counts added in `marker.rs` and `race.rs`. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0046's Consequences is the mapping; DEC-0049 makes imported questions non-blocking.
- MIS-0077's report: how `note write` creates under the lock and why a `Created` record always reads back in its first status (`create` in `stored.rs` resets it), hence a move appended after creation. MIS-0080's report: `Question::write`, the question's links, and `ListedType` in `notes.rs`, the seven type words.
- The note template and `notebook.rs` give the old shape and the parsing to reuse. The real files drift from the template: 12 kind values plus none, free-text `actor`, `evidence` and `disposition`, `fixed_by` on 10 files, `file = "review method"` on 2.

**Fixtures.** Copy these files of `work/notebook/`, byte for byte, into `crates/minifactory-cli/tests/fixtures/notebook/`: `README.md`, `TRIAGE-2026-11-27.md`, and the `NB-` files numbered 0001, 0017, 0018, 0025, 0035, 0055, 0057, 0058, 0061, 0069, 0079, 0095, 0109, 0125, 0134, 0138, 0144, 0146, 0151, 0185, 0209, 0211, 0212, 0221, 0226. They cover each kind, each old status, the four types without `fixed`, and the drift above. Synthetic skip cases are written inline in the tests. Read them with paths from `CARGO_MANIFEST_DIR`.

**Choices made by the author.**
- `note import`, not `notes import`: `note` is the writing command of the Work circle and holds the human gates; `notes` is a read.
- The old `NB-NNNN` is kept twice: as the drive link `<DRV-ID>:<path>` to the archived file, which is also the idempotence key, and as the body line `notebook: <NB-ID>`.
- The title is the file name's slug, the reviewer's own short title: 153 of 239 first sentences exceed the 120-character title cap.
- A fixed trap becomes `obsolete` (a trap has no `fixed`), a fixed risk `mitigated`, a fixed or obsolete note `archived`, a fixed or obsolete question `answered`.
- A field that cannot be a property or a link stays as a body line rather than refusing the note; a file is skipped only for the closed list of milestone 1, so a human fixes it and runs again.
- Not a single transaction: each file is written alone, and a crash leaves a state that the next run completes (milestone 3).
- Exit 0 with skips: a skip is a reported outcome. `--dry-run` exists because the import cannot be undone (DEC-0006: nothing is deleted).
- Lane `full`: it writes the store and is a human gate. Difficulty `medium`: the mapping is decided here and tests decide each case; the coupling is the store write MIS-0077 already built.

**Existing code to reuse.** `split`, `field`, `find` in `notebook.rs`; `drive_read` and `files` as `notebook::run` uses them; `create` and the move helpers, `word_of`, `scope_text` in `note.rs`; `require_human` in `actor.rs`; `writer`, `retried`, `now` in `write.rs`; `sync::unsent`; `NoteBase::new`, `check_link`, `Trap::write`, `Note::write`, `Question::write` in the model; for a Debt, Defect or Risk with empty properties, the public fields of the type with a base from `NoteBase::new` (a stored note may lack them); `state_of`, `step`, `Repo`, and `folder`, `code_commit` of `tests/cli/drive.rs`, and the notebook drive setup of `tests/cli/notebook.rs` (copy it, that file is not in `touches`).

**Stop conditions.** If MIS-0080 is not valid when this mission starts, stop. If the model refuses a move by the human that this mission plans, or a change is needed in `minifactory-model`, `minifactory-store` or another file outside `touches`, stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it.
