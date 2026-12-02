+++
id = "MIS-0082"
title = "Instructions: the coder, fixer and reviewer write and read typed notes through the CLI"
status = "draft"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0001", "DEC-0011", "DEC-0037", "DEC-0046", "DEC-0049"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/decisions/DEC-0049-a-question-may-be-blocking-or-not.md",
  "work/decisions/DEC-0037-minifactory-ships-the-role-instructions-of-the-projects-it-runs.md",
  "instructions/README.md",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/cli.rs",
  "work/missions/MIS-0078-notes-are-read-through-the-cli/report.md",
]
touches = [
  "crates/minifactory-cli/instructions/author.md",
  "crates/minifactory-cli/instructions/coder.md",
  "crates/minifactory-cli/instructions/fixer.md",
  "crates/minifactory-cli/instructions/reviewer.md",
  "crates/minifactory-cli/src/instructions.rs",
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The role instructions the binary ships (DEC-0037, `crates/minifactory-cli/instructions/`, printed by `minifactory instructions <role>`) still run the notebook of DEC-0005: the coder and the fixer write proposals as files in `findings/` of the mission drive and list them under "Notebook candidates" in their report; the reviewer judges them and writes one file per note in the drive named `notebook`; every role reads `minifactory notebook`. MIS-0074 to MIS-0080 built the typed notes of DEC-0046 and DEC-0049 and the commands `minifactory note ...`, `minifactory notes` and `question ask --blocking`, and MIS-0081 imports the old drive. After this mission the four texts name no notebook: the coder and the fixer write what they notice as typed notes at their mission's scope and claim fixes with `note claim`; the reviewer reads the notes with `notes`, judges every note the coder and the fixer wrote, moves the statuses of the notes the mission touched, and writes its own notes at the project scope; one suggested template per type replaces the single note template. The instruction set becomes 2.0.0, and `docs/getting-started.md` documents `minifactory note`. This is the last mission of phase A of the typed notes initiative; it starts once MIS-0081 is merged, since both change the guide.

## Scope

**Out of scope.**
- This repository's `.claude/skills/`, `work/` (`work/notebook/`, `work/prompts/`, `work/FLOW.md`) and `instructions/README.md`: this repository does not run on Minifactory (DEC-0001) and has no store to write notes in, so its skills keep writing `work/notebook/` files. The two sets differ only in where a note goes and how it is read; the method (four blocking tests, fix brief, rounds) stays the same in both. Where this is said: see milestone 3.
- Alerts in the agent texts: DEC-0046 lets anyone raise one, but when an agent should is not decided, and the rules of DEC-0050 are the planned source. A later mission.
- The author writing notes: the author text only switches its reading from `notebook` to `notes`.
- Any change to a command, the model or the store: removing `findings/` from the imposed layout of the mission drive, removing or refusing `minifactory notebook`, and the import (MIS-0081).
- Initiatives and the initiative scope (DEC-0048), drive scopes (DEC-0047), rules on notes (DEC-0050), the coherence agent.

**Accepted risks.**
- The tests check the words of the texts, not what an agent does with them: whether agents follow the new steps is seen in use only, as for every earlier version of the set (measure: logging only).
- A project that upgrades without running `minifactory note import` has agents that no longer read its old notebook: the guide tells the human to import once (milestone 3).
- A note's title and body are capped (120 characters, 2048 bytes). The coder and the fixer put longer detail in their mission drive and link it; the reviewer, who writes nothing in the mission drive, keeps its notes within the cap.

**Review focus.**
- A note the coder writes about a file outside the mission's touches is not listed by `notes --for <MIS-ID>`, which matches code links against the touches: the reviewer must read the mission's own notes with `notes --scope <MIS-ID>` (milestone 3).
- Each template line gives exactly the property options `note write` requires for its type, which refuses a missing one and one of another type (milestone 1).
- No note the coder or the fixer wrote is left open at the mission's scope without the reviewer's ruling (milestone 3).
- No reference to the notebook drive, `findings/` proposals or "Notebook candidates" left in any of the four texts (milestones 2 and 3).

## Milestones

1. **One template per type in the coder, fixer and reviewer texts, tests first.** Each of `coder.md`, `fixer.md` and `reviewer.md` gains a section titled exactly `## Writing a note`, the same in the three files apart from the scope it names (`--scope <MIS-ID>` for the coder and the fixer, `--scope project` for the reviewer). For each type it says, in one or two sentences, when to choose it (defect: a latent bug; debt: design, refactoring, naming or a missing test; risk: what could go wrong, not yet seen; trap: a lesson the next agent must know; note: anything else; question: what waits on the human's answer), then gives a command line and a body skeleton. The command lines are `minifactory note write debt|defect|risk|trap|note ... --title "<one line, at most 120 characters>" --body "<the skeleton>"` with exactly the property options of the type and their values: debt `--priority <urgent|high|medium|low>` and `--effort <XS|S|M|L|XL>`; defect `--severity <critical|high|medium|low>`, `--effort`, `--evidence <reproduced|read only>` and `--actor <normal use|plausible misuse|crafted>`; risk `--severity` and `--actor`; trap and note none. Defect, debt and risk lines carry `--link <path>@<commit>`, said to be needed for `notes --for` to find the note. The question line is `minifactory question ask "<the question>" --option "<a full answer>" ... --blocking false`, said to stop nothing, and the section says a blocking question stays the one of "Asking the human". The section says that detail over 2048 bytes goes in a file linked as `--link <DRV-ID>:<path>`, and only in the coder's and fixer's texts that this file is `findings/<name>.md` of the mission drive. A unit test in `src/instructions.rs`, written first and failing first, cuts each of the three sections and checks each line above: the options of the type with every value DEC-0046 lists, and no option of another type on that line. Leaves the steps that use the section to milestones 2 and 3.

2. **The coder and the fixer write notes and claim fixes through the CLI, tests first.** In `coder.md` and `fixer.md`: Phase 0 and "Before starting" read `minifactory notes --for <MIS-ID>`, where a risk in status `accepted` is a risk the human accepted; what the agent notices outside its mission or item is written at once with the commands of `## Writing a note`, never fixed in code; the drive's `findings/` holds only detail linked from a note; when a change of the mission or of a fix item fixes a debt or a defect, the agent runs `minifactory note claim <ID> --link <MIL-ID or FIX-ID>` (a coder names its milestone, a fixer its item), and says that the reviewer sets it fixed. The report section "Notebook candidates" (coder's part 10, fixer's round report) becomes "Notes written": the identifier and title of each note and question the session wrote, read back with `minifactory notes --scope <MIS-ID>`. The words `notebook`, `Notebook candidates` and `findings/<MIS-ID>` leave both texts. In `src/instructions.rs`, `required` gains for the coder and the fixer `minifactory notes --for`, `minifactory notes --scope`, `minifactory note claim`, `--blocking false` and `Notes written`, and `minifactory notebook` moves out of `COMMON` (milestone 3 puts `minifactory notes` there for the four texts); a test, written first, checks that neither text holds `notebook` in any case. If a step needs a command the binary refuses to the coder or the fixer, stop and say so in the report.

3. **The reviewer judges and moves notes, the author reads them, and the set is 2.0.0, tests first.** In `reviewer.md`, "The notebook" becomes "The notes": the reviewer reads `minifactory notes --scope <MIS-ID>` (the notes and questions the coder and the fixer wrote) and `minifactory notes --for <MIS-ID>` (the notes on the touched files; an `accepted` risk does not block). Each live note at the mission's scope written by the coder or the fixer ends the review either moved with `minifactory note move-to-project <ID>` when it holds, or closed with `minifactory note obsolete <ID> "<reason>"` (debt, defect, risk, trap) or `minifactory note archive <ID>` (note) when it does not; a question is left for the human. For each note listed by `--for` that the mission settled: `minifactory note fix <ID>` (debt, defect; a claim names the fix), `minifactory note mitigate <ID>` (risk), `obsolete` or `archive`. What the reviewer notices is written at `--scope project` before the verdict; a suspicion from reading alone is a defect with `--evidence "read only"` or a non-blocking question at `--scope project`; a chore is a debt at the project scope; a fix brief's Non-goals name note identifiers. In `author.md`, `minifactory notebook` becomes `minifactory notes`. `COMMON` gains `minifactory notes`; `FORBIDDEN` gains `notebook` and `Notebook`; `required("reviewer")` gains the six `note` moves above and `--scope project`; tests first. Then `instructions/VERSION` reads `2.0.0` and `instructions/CHANGELOG.md` opens with a 2.0.0 entry; the doc comment of `src/instructions.rs` and the entry say the skills of `.claude/skills/` keep writing `work/notebook/` files (DEC-0001) and that only the place of notes differs; `docs/getting-started.md` documents `minifactory note`.

## Checklist

- [ ] `coder.md`, `fixer.md` and `reviewer.md` each hold a `## Writing a note` section with, for each of debt, defect, risk, trap and note, a `minifactory note write <type>` line holding exactly that type's property options of DEC-0046 (debt: priority, effort; defect: severity, effort, evidence, actor; risk: severity, actor; trap, note: none), each with every value DEC-0046 lists, and no option of another type; a `--link <path>@<commit>` on the debt, defect and risk lines; the scope `--scope <MIS-ID>` (coder, fixer) or `--scope project` (reviewer); and a `minifactory question ask ... --blocking false` line. Shown by a unit test in `src/instructions.rs` that fails on the texts before the change.
- [ ] The coder's and the fixer's texts name `minifactory notes --for`, `minifactory notes --scope`, `minifactory note claim` with a `--link` to the milestone (coder) or the fix item (fixer), `--blocking false`, and a report section "Notes written"; neither holds `notebook` in any case nor `findings/<MIS-ID>`. Shown by `each_text_names_the_commands_of_its_role` and a new unit test, both failing before.
- [ ] The reviewer's text names `minifactory notes --scope <MIS-ID>`, `minifactory notes --for <MIS-ID>`, `minifactory note move-to-project`, `minifactory note obsolete`, `minifactory note archive`, `minifactory note fix`, `minifactory note mitigate` and `minifactory note write` with `--scope project`, and says that every live note the coder or the fixer wrote at the mission's scope is moved to the project or closed before the verdict, a question excepted. Shown by `each_text_names_the_commands_of_its_role`, failing before; the rule on mission-scope notes is read by the reviewer in `reviewer.md`.
- [ ] Each of the four texts (author, coder, fixer, reviewer) holds `minifactory notes` and none holds `notebook` or `Notebook`. Shown by the `COMMON` and `FORBIDDEN` tests, failing before.
- [ ] Preserved: every `minifactory` command the four texts name exists in the binary (`the_embedded_texts_name_only_commands_of_the_binary`, unchanged), the merge round sections still pass `the_coder_and_the_reviewer_say_what_a_merge_round_is` and `tests/cli/instructions.rs` unchanged, and no other assertion of `src/instructions.rs` is weakened apart from `minifactory notebook` leaving `COMMON` (replaced by `FORBIDDEN`).
- [ ] `instructions/VERSION` reads `2.0.0`, and `instructions/CHANGELOG.md` opens with a 2.0.0 entry dated the day of its commit, listing the change of each role, saying that `.claude/skills/` and `work/` are unchanged because of DEC-0001, with the expected effect and "Measure: logging only, in `work/flow-log.md`." Shown by `head -20 instructions/CHANGELOG.md` and `cat instructions/VERSION` in the report.
- [ ] The doc comment of `src/instructions.rs` says the texts write notes with `minifactory note` while the skills write `work/notebook/` files, and why. Shown by the report quoting it.
- [ ] `docs/getting-started.md` documents `minifactory note write` (types, required properties, `--scope`, `--link`, the caps), `claim`, `fix`, `mitigate`, `obsolete`, `archive` and `move-to-project` with the roles allowed to run each, `accept`, `acknowledge` and `close` among the human gates, the plain line these commands print, and that agents of the set 2.0.0 read only `minifactory notes`, so a project with a `notebook` drive runs `minifactory note import` once. Shown by `grep -n "note move-to-project\|note claim\|note accept" docs/getting-started.md` in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0046 is the source of the types, their properties and values, and of who moves which status; DEC-0049 of the non-blocking question. DEC-0037 says the texts are adapted from the skills and kept in line by hand; `instructions/README.md` holds the versioning rule (MAJOR when the contract between roles changes: a file or a section). `src/instructions.rs` holds the tests to extend (`COMMON`, `FORBIDDEN`, `required`, `wrong_commands`). `cli.rs` holds the exact flags of `NoteWrite`, `NoteCommand` and `QuestionCommand`. MIS-0078's report says how `notes --for` matches (code links against touches) and what `notes` lists by default (live notes only).

**Choices made by the author.**
- 2.0.0, a major version: the channel between coder and reviewer changes (the `findings/` proposals and the report section "Notebook candidates" are replaced by notes in the store), which the README calls a change of contract between roles.
- `.claude/skills/` stays as it is. DEC-0037 keeps the two sets in line on the method; the place of a note cannot follow here, because this repository has no store (DEC-0001). The difference is written in two places only: the doc comment of `src/instructions.rs` and the changelog entry.
- The reviewer reads both `notes --scope <MIS-ID>` and `notes --for <MIS-ID>`: the first is where the coder's and fixer's notes are, whatever file they name; the second is the project's notes on the touched files, as `notebook --for` was.
- The reviewer writes its own notes at the project scope directly, as the old notebook was project-wide; it promotes the coder's notes rather than copying them, so their identifiers and authors stay.
- Both the coder and the fixer claim fixes: the model allows `note claim` to both (DEC-0046, "a coder or fixer"), and a hardening mission's coder fixes notes too.
- `findings/` stays in the drive for detail longer than a body, linked from the note: removing it from the imposed layout is code, out of scope.
- A question is never moved: the model has no such event, and answering is the human's.

**Commands the texts may name, as the binary has them** (check with `minifactory note --help`): `note write <TYPE> --title --body --scope --link... --priority --effort --severity --evidence --actor --level`; `note claim <ID> --link <LINK>` (coder, fixer; a code link or a fix item or milestone); `note fix <ID>` (debt, defect), `note mitigate <ID>` (risk), `note obsolete <ID> <REASON>` (debt, defect, risk, trap), `note archive <ID>` (note), `note move-to-project <ID>` (any of the six types), all reviewer or human; `note accept`, `acknowledge`, `close`, human gates. An agent writes at its own mission's scope; only the reviewer writes at `project`. Every `note` command prints one line, `<type> <id> <status> <scope> <title>` (the `View` of `src/note.rs`); check it by running one in a test repository before writing it in the guide.

**Existing code to reuse.** `wrong_commands`, `COMMON`, `FORBIDDEN`, `required` and the section-cutting pattern of `the_coder_asks_and_the_reviewer_blocks_a_merge_round_that_drops_a_side` (in `tests/cli/instructions.rs`, exists: copy the pattern, do not edit that file).

**Stop conditions.** If MIS-0081 is not merged when this mission starts, stop. If a step the texts need is refused by the binary to the role that takes it, stop and say so: the fix is code, not wording. If a change is needed outside `touches`, stop.
