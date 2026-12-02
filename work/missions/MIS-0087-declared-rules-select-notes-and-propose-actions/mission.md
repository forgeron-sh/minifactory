+++
id = "MIS-0087"
title = "Rules: a rule file is read into a closed model, and evaluating it over notes and missions proposes actions, with no I/O"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0023", "DEC-0046", "DEC-0047", "DEC-0049", "DEC-0050"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0050-rules-on-notes-propose-never-decide.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "work/decisions/DEC-0049-a-question-may-be-blocking-or-not.md",
  "crates/minifactory-cli/src/checks.rs",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/alert.rs",
  "crates/minifactory-model/src/question.rs",
]
touches = [
  "Cargo.lock",
  "crates/minifactory-model/Cargo.toml",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/tests.rs",
  "crates/minifactory-model/src/alert.rs",
  "crates/minifactory-model/src/alert/tests.rs",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/tests.rs",
]
drives = []
+++

## Objective

DEC-0050 lets a repository declare rules in `.minifactory/rules.toml` that count typed notes (DEC-0046) and propose work: a draft mission, an alert, or an entry in the inbox. Nothing reads that file today. After this mission the model holds the whole of it, without I/O: `rule::parse(text)` turns the file's text into a closed `RuleSet` or one `RuleError` naming the rule and the cause; `rule::evaluate(&RuleSet, &Facts)` returns, for a snapshot of every note and every mission, the `Proposal`s the rules make, acting once per set of notes; and `Mission`, `Alert` and `Question` record the rule that proposed them and, for a mission, the notes it links, with constructors that build each from a proposal. MIS-0088 reads the file, builds the facts from the store, writes the proposals and runs the rules at their points; it depends on this mission.

## Scope

**Out of scope.**
- Reading `.minifactory/rules.toml`, building `Facts` from the store, writing any entity, `minifactory rules check`, running rules after a verdict or a note, moving notes to `fixed`, and the example rule set of `minifactory init`: MIS-0088.
- A comparison other than "at least N" (`at_most`, `exactly`, a range): every rule of DEC-0050's examples counts up to a threshold, and a rule that fires on few notes would propose work on nothing.
- Grouping by anything but a code link's file path (by directory, by scope, by initiative): DEC-0050's example groups on files only.
- Templating a proposal's title with the notes or the file (`{path}`, `{count}`): the title is the rule's, as written; the file and the notes are in the body and the links.
- Conditions on a note's author, title, body or links other than code links: DEC-0050 names type, status, scope, properties, file globs and age.
- The periodic coherence agent: DEC-0050 leaves it to a later decision.
- Drive scopes and images: MIS-0085 and MIS-0086.

**Accepted risks.**
- A rule is identified by its `name`. Renaming a rule in the file makes it a new rule: the notes linked to an open proposal of the old name are counted again, and the rule may propose them a second time. Accepted: the human edits the file, and the duplicate ends at a human gate.
- The model cannot check that a link in `Facts` names an entity that exists: a mission's or an alert's link to a missing note excludes nothing and fails nothing, as for every link today.
- `Alert::raise_by_rule`, `Question::ask_by_rule` and `Proposal::mission` write at the project scope whatever the role that ran the rules, because the rule, a file of the repository, decides and not the role. The scope rule of DEC-0046 still applies to every other write. MIS-0088 bounds who can change the file (see its accepted risks).

**Review focus.**
- The refusals of the rule file: each input class listed in milestone 1, one test each, and the accepted shapes beside them (milestone 1).
- The selection: each filter alone and combined, empty properties of an imported note, a note with no code link under a `files` filter or `group = "file"`, and the age counted strictly after the note was written (milestone 3).
- Acting once per set: a note linked to an open proposal of the same rule is not counted, one linked to a closed, done or abandoned one, or to another rule's, is (milestone 3).
- Grouping: a note with code links to two files counted in one group only, the groups taken in path order, and a group below the threshold consuming nothing (milestone 3).
- Entities stored before this mission read back and serialize back byte for byte (milestone 2).

## Milestones

1. **The rule file is parsed into a closed `RuleSet` or refused with one cause, tests first.** A new model module `rule.rs` (submodules under `rule/` as the coder sees fit) and a `toml` dependency in `minifactory-model` (workspace version, exists). `rule::parse(text: &str) -> Result<RuleSet, RuleError>` checks the whole file before returning anything, on the pattern of `checks::parse` in `crates/minifactory-cli/src/checks.rs` (exists; copy its shape, do not share code with the CLI). The file is a list of `[[rule]]` tables, unknown keys refused at every level. A rule holds: `name` (`RuleName`: 1 to 40 characters from `a-z`, `0-9` and `-`, not starting with `-`, unique in the file); `types`, a non-empty list of the seven note words `debt`, `defect`, `risk`, `note`, `trap`, `alert`, `question`; `status`, a non-empty list, each value a status of at least one listed type; optional `scope`, a non-empty list of `project`, `initiative`, `mission`; optional property lists `severity`, `priority`, `effort`, `evidence`, `actor`, `level`, each non-empty, each value read by that property's existing parser in `note.rs` (exists, reuse), and optional `blocking` (a boolean), each property allowed only when every listed type has it (DEC-0046's table; `blocking` is the question's); optional `files`, a non-empty list of non-blank globs in the syntax of `glob.rs` (exists); optional `missions_since`, an integer from 1; optional `group`, whose only value is `"file"`; `at_least`, an integer from 1, required; and exactly one action table: `[rule.propose]` with `title`, `lane`, `difficulty`, `model` (read by the parsers of `Lane`, `Difficulty`, `ModelName` in `entity.rs`, exist), allowed only when `types` holds nothing but `debt` and `defect`; `[rule.alert]` with `title` and `level`; or `[rule.inbox]` with `title`. Each `title` passes `note::check_line` (exists). A file with no `[[rule]]`, or empty, is accepted and holds no rules. `RuleError` is a `thiserror` enum whose message names the rule by its name, or by its position from 1 when the name is the fault, and the key. Unit tests first, in `rule/tests.rs`, one per refused class and per accepted shape of the checklist, each failing before the code. Leaves `Facts` and evaluation to milestones 2 and 3.

2. **Missions, alerts and questions record the rule that proposed them, and every note type gives its facts, tests first.** `Mission` gains `rule: Option<RuleName>` and `links: Vec<EntityId>`, `Alert` and `Question` gain `rule: Option<RuleName>`, each with the serde default and skipped when empty, as `Mission::initiative` is (exists in `entity.rs`); `Mission::new`, `Alert::write`, `Question::ask` and `Question::write` set none, so every existing caller compiles unchanged. A `Facts` value holds `notes: Vec<NoteFacts>` and `missions: Vec<MissionFacts>`. `NoteFacts` is built from each of `Debt`, `Defect`, `Risk`, `Note` (`plain_note.rs`), `Trap`, `Alert` and `Question` by a pure function per type, and holds: its `EntityId`, its type, its status as the type's own word, its scope (`Question::scope`, exists), each property the type has (empty when the stored note lacks it), `blocking` for a question, the paths of its code links, when it was written (`asked_at` for a question), and, for an alert and a question, its `rule`, its entity links, and whether it is open (an alert `raised` or `acknowledged`, a question `open`). `MissionFacts` is built from a `MissionSnapshot` and the time it became `done`, given by the caller (none when it is not done), and holds its id, its state, that time, its `rule` and its `links`. Unit tests first, in `entity/tests.rs`, `alert/tests.rs`, `question/tests.rs` and `rule/tests.rs`: a mission, an alert and a question serialized in the shape before this mission (a fixed JSON string in the test) read back with no rule and no links and serialize back byte for byte; one with them reads back equal; one facts test per type, including a debt imported with no priority nor effort. If adding the fields breaks a construction outside `crates/minifactory-model`, stop and say so in the report.

3. **Evaluating the rules over the facts returns the proposals, once per set of notes, and each proposal builds its entity, tests first.** `rule::evaluate(&RuleSet, &Facts) -> Vec<Proposal>` is pure and deterministic: rules in file order, notes in `EntityId` order. For each rule, a note is *selected* when its type and status are listed, its scope kind is listed (when `scope` is set), each property list holds its value (an empty property never matches), `blocking` equals the question's, one of its code-link paths matches one glob of `files` (when set; a note with no code link never matches), and, when `missions_since` is set, at least that many missions have a done time strictly after the note was written. A selected note is then *taken*, and not counted, when a mission open (any state but `done` and `abandoned`), an open alert or an open question whose `rule` is this rule links it. Without `group`, the remaining notes give one proposal when they are at least `at_least`. With `group = "file"`, a group is formed per distinct code-link path of the remaining notes, in byte order of path; each group's notes not yet used by this rule in this evaluation give one proposal when they are at least `at_least`, and are then used; a group below the threshold uses none. A `Proposal` holds the rule's name, its action and title, the notes, the group's path when grouped, and a body: its first line is `Proposed by rule <name> of .minifactory/rules.toml.`, then the path line `File: <path>` when grouped, then for a mission one line `- <ID> <title>` per note. `Alert::raise_by_rule` and `Question::ask_by_rule` build, from a proposal of their action, an entity at the project scope, linking each note, carrying the rule, written by the given author and time: the alert in `raised` at the rule's level, the question `open`, not blocking, with no option, its text the title, a blank line and the body; each checks its content and its author (`NoteAuthor::check`, exists) and not the scope rule. `Proposal::mission(id, milestones)` gives a `Mission` with the title, body, lane, difficulty and model of the rule, its `touches` the sorted distinct code-link paths of the notes, its `rule` and its `links`; `Proposal::milestone(id, mission)` gives its one milestone at position 1, titled `Fix the linked notes, tests first`, its body the proposal's. A proposal of one action cannot build another's entity (a type, or a refusal tested). Unit tests first in `rule/tests.rs`, `alert/tests.rs` and `question/tests.rs` for each case of the checklist.

## Checklist

- [ ] `rule::parse` accepts, each into the values written: the three rules of the example in Notes; a file with only comments; an empty file; a rule using every optional key at once. Shown by unit tests in `rule/tests.rs`.
- [ ] `rule::parse` refuses, each with a `RuleError` naming the rule (by name, or by position when the name is at fault) and the key, these inputs: text that is not TOML; an unknown key at the top, in a rule and in each of the three action tables; a name empty, of 41 characters, with an uppercase letter, starting with `-`, and used twice; `types` missing, empty, or holding `mission`; `status` missing, empty, or `fixed` with `types = ["risk"]`; `scope` empty or holding `repository`; `severity = ["critical"]` with `types = ["debt"]`; `effort = ["XS"]` with `types = ["defect", "risk"]`; `effort = ["XXL"]`; `blocking` with `types = ["debt"]`; an empty property list; `files` empty or holding `""`; `missions_since = 0` and `-1`; `group = "directory"`; `at_least` missing, `0` and `-1`; no action table and two action tables; `[rule.propose]` with `types = ["debt", "question"]`; a lane, a difficulty and a level outside their lists; a title blank, of 121 characters, and holding a line break. Shown by one unit test per input.
- [ ] A mission, an alert and a question serialized in the shape before this mission read back with no `rule` and no `links` and serialize back byte for byte; with them set they read back equal. Shown by unit tests in `entity/tests.rs`, `alert/tests.rs`, `question/tests.rs`.
- [ ] `NoteFacts` of each of the seven note types holds its identifier, type, status word, scope, its own properties and no other, its code-link paths and its time; a debt imported with no priority nor effort gives empty ones; an alert and a question give their rule, links and whether they are open, for each of their statuses. Shown by unit tests.
- [ ] Each filter selects alone: a note of an unlisted type, an unlisted status, an unlisted scope kind, a property value not listed, an empty property, a question of the other `blocking`, and a note whose code links match no glob are each not counted, while one passing every filter is. Shown by one unit test per filter, each with a note on each side.
- [ ] With `missions_since = 2`, a note written at time T is counted when two missions are done after T, and not when one is done after T and one at exactly T, or when the missions after T are `running` or `abandoned`. Shown by unit tests.
- [ ] With `at_least = 3`, three selected notes give one proposal listing them in `EntityId` order, and two give none. Shown by unit tests.
- [ ] Acting once per set: a note linked to a mission of the same rule in each of `draft`, `ready`, `running`, `review`, `problem` and `held`, to a `raised` or `acknowledged` alert of the same rule, and to an `open` question of the same rule is not counted; a note linked to such a mission in `done` or `abandoned`, to a `closed` alert or an `answered` question of the same rule, or to an open entity of another rule or of no rule, is. Shown by one unit test per case.
- [ ] With `group = "file"` and `at_least = 2`: notes on `a.rs` and `b.rs` give one proposal per file with enough notes, in path order; a note with code links to both `a.rs` and `b.rs` is in the proposal for `a.rs` only; a group of one note on `c.rs` gives nothing; a note with no code link is in no group. Shown by unit tests.
- [ ] A proposal's body starts with `Proposed by rule <name> of .minifactory/rules.toml.`, has `File: <path>` when grouped, and, for a mission, one `- <ID> <title>` line per note. Shown by unit tests.
- [ ] `Alert::raise_by_rule` gives a `raised` alert at the project scope, at the rule's level, linking each note, with the rule set, for an agent author with a session and for the human; it is refused for an agent author without a session. `Question::ask_by_rule` gives an `open`, non-blocking question with no option at the project scope, linking each note, with the rule set. `Proposal::mission` and `Proposal::milestone` give a mission with the rule's title, lane, difficulty, model, the sorted distinct code-link paths as `touches`, the rule and the notes as `links`, and its one milestone at position 1. A proposal of one action does not build another action's entity. Shown by unit tests.
- [ ] `crates/minifactory-model` does no I/O: `rule` reads nothing from disk or the environment (the reviewer reads `rule.rs` and `rule/`), and `Cargo.toml` gains `toml` only, with a comment saying why.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, and `cargo check --workspace` builds with no change outside `touches`. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0050 is the rule; DEC-0046 gives the seven note types, their statuses and which type has which property; DEC-0049 the question's `blocking` and its life cycle. `checks.rs` is how a repository-declared TOML file is parsed today: `deny_unknown_fields`, the whole file checked before anything is returned, one cause per refusal. `note.rs` has the property parsers and `check_line`; `alert.rs` and `question.rs` are the two entities a rule writes besides a mission.

**The example rule set**, which milestone 1's first test parses (MIS-0088 ships it through `minifactory init`):

```toml
[[rule]]
name = "small-debts-on-one-file"
types = ["debt"]
status = ["open"]
effort = ["XS", "S"]
group = "file"
at_least = 5

[rule.propose]
title = "Harden a file where small debts gather"
lane = "light"
difficulty = "low"
model = "sonnet"

[[rule]]
name = "critical-defect-or-risk"
types = ["defect", "risk"]
status = ["open"]
severity = ["critical"]
at_least = 1

[rule.alert]
title = "A critical defect or risk is open"
level = "critical"

[[rule]]
name = "question-left-open"
types = ["question"]
status = ["open"]
blocking = false
missions_since = 10
at_least = 1

[rule.inbox]
title = "A question has waited ten missions"
```

**Choices made by the author.**
- Two missions: this one is the model, pure and testable alone; MIS-0088 is I/O, the store and the CLI.
- `toml` in the model: parsing text is not I/O, and keeping every refusal of the file in the model tests them in one place, as `PlanIssue` keeps the plan's rules there.
- A rule is identified by `name`, with the constraints of a check's name (DEC-0023's file, `checks.rs`), and "from the same rule" is a `rule` field on the mission, the alert and the question, not a link: a link names an entity, a rule is not one, and DEC-0046's link kinds stay as they are.
- A mission links its notes with a new `links: Vec<EntityId>` field; an alert and a question already have links.
- "An open draft" in DEC-0050 is read as the proposed mission while it is in any state but `done` and `abandoned`: once the human validates the draft it is no longer `draft`, and counting its notes again would propose them a second time while the first mission runs. A `done` mission's notes are moved to `fixed` (MIS-0088), so an `open`-status rule no longer selects them.
- An "open alert" is `raised` or `acknowledged`; the inbox entry gets the same treatment as the alert and the draft (an `open` question of the same rule), though DEC-0050 names only the two: without it each run would add one more entry for the same notes.
- The inbox entry is a non-blocking question at the project scope (DEC-0049): `minifactory status` is the inbox and already lists such questions after the blocking items, and answering it is the human's gate. No new entity.
- `[rule.propose]` only over debts and defects: DEC-0050 has the mission move its notes to `fixed` once valid, and only those two types have `fixed`.
- `status` must be in at least one listed type (a union, so `types = ["debt", "trap"]` with `status = ["open", "active"]` is fine), while a property must belong to every listed type (a debt never has a severity, so a severity filter over debts and defects would silently drop the debts).
- `status` is required: a rule with no status filter would keep counting fixed notes for ever.
- Age is strictly after the note's time, so a note written in the second its mission became done does not count that mission.
- An empty file or one with only comments holds no rules, unlike `checks.toml`: MIS-0088's `init` writes the example rules commented out.
- The proposal's body names the notes for a mission only; an alert's and a question's body would hit the 2048-byte cap of DEC-0046 with many notes, and their links already list them.

**Existing code to reuse.** `Priority`, `Effort`, `Severity`, `Evidence`, `Actor`, `Level` and `check_line` in `note.rs`; `glob::matches`; `Lane`, `Difficulty`, `ModelName`, `Mission::new`, `Milestone::new` in `entity.rs`; `Question::scope`; `NoteAuthor::check`; `note::check_links`; the `as_str` and `ALL` of every status enum; `EntityId`'s `Ord`.

**Stop conditions.** If adding a field to `Mission`, `Alert` or `Question` needs a change outside `touches`, stop and say so. If an entity stored before this mission does not read back unchanged with the serde default alone, stop and say why. If a decision listed above looks wrong, stop and say so; do not edit it.
