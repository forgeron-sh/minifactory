+++
id = "MIS-0088"
title = "Rules: `rules check` shows what each rule would do, and the rules write a draft, an alert or an inbox entry after a note or a verdict"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0010", "DEC-0023", "DEC-0034", "DEC-0035", "DEC-0040", "DEC-0041", "DEC-0046", "DEC-0049", "DEC-0050"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0050-rules-on-notes-propose-never-decide.md",
  "work/missions/MIS-0087-declared-rules-select-notes-and-propose-actions/mission.md",
  "work/missions/MIS-0087-declared-rules-select-notes-and-propose-actions/report.md",
  "crates/minifactory-cli/src/checks.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/init.rs",
]
touches = [
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/rules/**",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/plan.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/rules.rs",
  "crates/minifactory-cli/tests/cli/help.rs",
  "crates/minifactory-cli/tests/cli/init.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

MIS-0087 gives the model the rule file of DEC-0050 and a pure evaluation that returns proposals. Nothing reads `.minifactory/rules.toml` or acts on a proposal yet. After this mission `minifactory rules check` lists what each rule would do and writes nothing; after `note write`, `question ask`, `review valid` and `review not-valid` the rules run once and write each proposal through the existing store paths, as a `draft` mission, a `raised` alert or an `open` non-blocking question (the inbox entry), and stop there: no rule validates, accepts, answers or closes anything. A `valid` verdict on a mission a rule proposed moves its linked debts and defects to `fixed`, as DEC-0050 says. `minifactory init` writes DEC-0050's example rule set, commented out, when the file is missing. This mission starts from MIS-0087 once it is valid.

## Scope

**Out of scope.**
- Rules running after a note's status moves (`note fix`, `obsolete`, `archive`, `acknowledge`, `close`, `accept`, `mitigate`), after `answer`, after `mission new` or any other command than the four above: DEC-0050 names a review verdict and a note written.
- An on-demand run that writes (`rules run`, `rules check --apply`): DEC-0050's on-demand command only lists.
- Changing the selection, the grouping, the bodies or the refusals of the rule file: MIS-0087 settled them.
- Writing the example rules active, or overwriting an existing `.minifactory/rules.toml`: see Notes.
- Listing rule-proposed entities apart in `status` or the view: they are a draft mission, a raised alert and a non-blocking question, which `status` and the view already show.
- Moving notes to `fixed` from a `valid` verdict on a mission no rule proposed, or moving a risk, a trap, a note, an alert or a question: only debts and defects have `fixed`, and only a rule's mission links notes.
- The coherence agent, drive scopes, images: a later decision, MIS-0085, MIS-0086.

**Accepted risks.**
- Rules are read from `.minifactory/rules.toml` at the root of the worktree the command runs in, as `minifactory checks` reads `checks.toml`. An agent can edit that file in its mission's worktree and trigger a rule there. What it can write is bounded to a draft mission, a raised alert and a non-blocking question, each waiting on a human gate, and the edit is outside its mission's `touches`, which the reviewer sees in the diff.
- Two clones can each propose for the same notes before a `sync`: refs from two clones are not checked together (DEC-0006), as for every cross-entity check. On one clone the run happens under the command's store lock (DEC-0034), so two commands do not both propose for the same notes.
- The proposals of one run are written one after the other, after the command's own write. If one fails, the command's own write and the earlier proposals stand, and the output says which proposal failed and why. The notes moved to `fixed` after a `valid` verdict are likewise written after the verdict, not in its transaction.
- Every run reads every note and every mission, and the history of each done mission for its done time. At hundreds of entities this is accepted; no cache is built.

**Review focus.**
- Writing nothing: `rules check` with proposals, a refused file and a missing file leaves every ref unchanged (milestone 1).
- No rule decides: after a run, the new mission is `draft`, the alert `raised`, the question `open` and not blocking, and no other entity's ref moved (milestone 2).
- Once per set across runs: a second command after a proposal proposes nothing for the same notes, in each of the three actions (milestones 2 and 3).
- Without `.minifactory/rules.toml`, the output of the four commands is byte for byte what it was (milestones 2 and 3).
- `review valid` on a rule's mission moves exactly its `open` debts and defects, and leaves fixed, obsolete and unlinked notes as they are (milestone 3).

## Milestones

1. **`minifactory rules check` lists what each rule would do and writes nothing, tests first.** A new CLI module `rules.rs` and a `Rules` subcommand of `Command` with one subcommand, `check`. It reads `.minifactory/rules.toml` from the worktree root as `checks::run` reads its file (exists, follow it): in a bare repository it exits 1 saying there is no worktree; when the file is missing it prints `rules none` and `note no .minifactory/rules.toml: this repository has no rules` and exits 0 (DEC-0050); a file `rule::parse` refuses exits 1 with one line, `cannot use the rules in .minifactory/rules.toml`, the model's cause, and a fix naming the format. Otherwise it builds `Facts` (MIS-0087) from the store: every note of the seven types, read as `notes.rs` reads them (exists, reuse), and every mission with the time it became `done`, the `written_at` (exists in the store's `read.rs`) of the first record of its `log` whose state is `done`. It prints, per rule in file order, one line per proposal, `rule <name> <action> <IDs space-separated>`, with `action` one of `mission`, `alert`, `inbox`, then `file <path>` on the same line when grouped, or `rule <name> none` when it proposes nothing; with `--json`, `{ "rules": [ { "name", "action", "proposals": [ { "notes", "title", "file" } ] } ] }`. It exits 0 whatever it lists. `Command::writes` classes it as a read; `help.rs` puts `rules` in the reads circle ("What each rule of .minifactory/rules.toml would do; writes nothing"). End-to-end tests first in a new `tests/cli/rules.rs`, notes and missions written through the existing commands. Leaves writing to milestone 2.

2. **After `note write` and `question ask`, the rules write their proposals, and nothing decides, tests first.** One function in `rules.rs` runs the rules inside a command's `writer` (exists in `write.rs`), after the command's own write: it reads the file and the facts under the same lock, evaluates, and writes each proposal in order. A mission through `mission.rs`'s `create` (exists, reuse; the `Plan` of `plan.rs` gains the rule and the links, which a plan file cannot set, so `mission new` still refuses them as unknown keys), from `Proposal::mission` and `Proposal::milestone`; an alert from `Alert::raise_by_rule`; a question from `Question::ask_by_rule`, each allocated and created as `note write` and `question ask` create theirs. The author is the command's actor: the human, or the agent role with the session named by the environment (`question::session_of_env`, exists). `note write` and `question ask` call it after their write. When the file is missing, nothing is read and the output is unchanged byte for byte. Otherwise the output gains one line per entity written, `rule <name> <action> <ID> <n> notes`, and the JSON a `rules` array of `{ "rule", "action", "id", "notes" }`; a refused file or a failed write adds `note rules not run: <cause>` or `note rule <name> failed: <cause>`, the JSON a `rules_error`, and the command still exits 0, its own write done. `show <MIS-ID>` of a mission with a rule prints `rule <name>` and one `link <type> <ID> <status> <title>` per linked note, after its other links (`link` in `read.rs`, exists). End-to-end tests first in `tests/cli/rules.rs`.

3. **After a verdict the rules run, and a valid rule mission moves its open debts and defects to `fixed`, tests first.** `review valid` and `review not-valid` call the function of milestone 2 after the verdict, with the same output additions and the same unchanged output without the file. Before running the rules, `review valid` on a mission whose `links` are not empty appends, for each linked debt and defect whose status is `open`, the `fixed` event by the reviewer role, through the path `note fix` uses (exists in `note.rs`, reuse); linked notes already `fixed` or `obsolete`, and linked entities of other types, are left as they are. Its output gains one line per note moved, `fixed <ID>`, and the JSON a `fixed` array; a failed move adds `note <ID> not fixed: <cause>` and exits 0, the verdict recorded. A mission with no links gives no line and no key. End-to-end tests first in `tests/cli/rules.rs`, the mission carried to review with the existing commands and helpers of `tests/cli/common.rs`.

4. **`minifactory init` writes the example rule set, commented out, and the guide says how rules work, tests first.** In a repository with a worktree and no `.minifactory/rules.toml`, `init` writes it: a comment saying the rules are examples to set per repository (DEC-0050), then the three rules of MIS-0087's Notes, each line prefixed with `# `. A file already there is left byte for byte, whatever it holds. A bare repository gets none. The output gains `rules written .minifactory/rules.toml` or `rules kept .minifactory/rules.toml`, and the `note` line of `checks.toml` gains a sibling for `rules.toml` (`git add -f`, since the exclusion hides the folder); the JSON gains `rules`: `written`, `kept`, or null. `docs/getting-started.md` gains a short section: the file, its keys, the three actions, the four points where rules run, `rules check`, and that nothing a rule writes is decided. End-to-end tests first in `tests/cli/init.rs`; one test strips the `# ` prefixes from the written file and runs `rules check` on it, which exits 0 and lists the three rules.

## Checklist

- [ ] `rules check` without the file prints `rules none` and the note and exits 0; with a file `rule::parse` refuses (an unknown key, a duplicate name) it exits 1 with one line naming `.minifactory/rules.toml` and the cause; in a bare repository it exits 1. Shown by end-to-end tests in `tests/cli/rules.rs`.
- [ ] `rules check` with a rule over five open `XS` debts on one file prints `rule <name> mission <five IDs> file <path>`; with a critical defect, `rule <name> alert <ID>`; with a rule of `missions_since = 2` and a non-blocking question written before two missions became done, `rule <name> inbox <ID>`, and `rule <name> none` with one done and one `running`; `--json` holds the same. Every ref is equal before and after each run (`state_of`). Shown by end-to-end tests.
- [ ] `rules check` is a read: under a malformed role marker it behaves as other reads do (`Command::writes` false), and `minifactory --help` lists `rules` among the reads and nowhere else. Shown by the unit test in `help.rs`, `tests/cli/help.rs`, and a test in `tests/cli/rules.rs`.
- [ ] Without `.minifactory/rules.toml`, `note write`, `question ask`, `review valid` and `review not-valid` print the same text and JSON as before this mission. Shown by the existing tests passing unchanged and one test per command in `tests/cli/rules.rs`.
- [ ] With the alert rule, `note write defect --severity critical` by the human and by a coder under its marker and session creates the defect and one alert, `raised`, at the project scope, linking the defect, its `rule` set, its author the command's actor; the output has `rule <name> alert <ALR-ID> 1 notes`. A second `note write` of an unrelated note proposes nothing more. Shown by end-to-end tests.
- [ ] With the inbox rule, `question ask` after the threshold creates one `open`, non-blocking question with no option, linking the selected questions, its `rule` set, and it is listed by `status` among the questions that block nothing; with the mission rule, the fifth small debt on one file creates one `draft` mission whose `touches` is that file, whose `links` are the five debts, with one milestone and its own drive, listed by `status` as waiting for `ready`, and `show <MIS-ID>` prints `rule <name>` and five `link debt` lines. A sixth debt on that file proposes nothing. Shown by end-to-end tests.
- [ ] No rule decides: after each of the three actions, every ref other than the command's own entity and the entities the rule created is unchanged (`state_of` compared ref by ref), the mission is `draft`, the alert `raised`, the question `open`. Shown by end-to-end tests.
- [ ] A refused file after `note write` leaves the note written, prints `note rules not run: <cause>`, exits 0, and writes no other entity. Shown by an end-to-end test.
- [ ] `review not-valid` and `review valid` run the rules after the verdict: a critical defect written during the review without the rules file, then the file added, gives an alert after the verdict. Shown by end-to-end tests.
- [ ] `review valid` on a rule's mission linking two `open` debts, one `fixed` debt, one `obsolete` defect and one `open` defect sets the two debts and the open defect `fixed` by `reviewer`, prints `fixed <ID>` for each, and leaves the other two unchanged; `review valid` on a mission with no links changes no note and prints no `fixed` line. After it, `rules check` no longer counts those notes for that rule. Shown by end-to-end tests.
- [ ] `mission new` with a plan file holding `rule` or `links` exits 1 as a plan that cannot be read, writing nothing. Shown by an end-to-end test.
- [ ] `init` in a repository without the file writes it, every rule line commented, and prints `rules written`; run again, or with a file already there, it leaves the file byte for byte and prints `rules kept`; in a bare repository it writes none and its JSON holds `rules` null. The written file with its `# ` prefixes stripped passes `rules check`, which lists the three rules by name. Shown by end-to-end tests in `tests/cli/init.rs`.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from `tests/cli/init.rs` and `tests/cli/help.rs`, each change named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0050 is the rule. MIS-0087's mission and report give the model you call: `rule::parse`, `Facts`, `rule::evaluate`, `Proposal`, the two `*_by_rule` constructors, and the example rule set in its Notes. `checks.rs` is how the CLI reads a repository-declared file from the worktree root and reports a refused one. `mission.rs` holds `create`, which allocates a mission, its milestones and its drive under the lock. `review.rs` is where the verdict is recorded (`valid` through `declare`, `not_valid` through `retried`). `note.rs` holds `note write` and the status moves, `fix` among them. `init.rs` writes the exclusion and the `checks.toml` note this mission extends.

**Choices made by the author.**
- The inbox entry is a non-blocking question at the project scope (MIS-0087's choice): `status` is the inbox and already shows it; answering it is the human's gate (DEC-0049).
- The rules run inside the command's own `writer`, after its write, so the store lock (DEC-0034) covers the read of the facts and the writes. A failure in the rules never undoes the command's own write and does not change its exit code: the note or the verdict is what the agent asked for, and the output says what the rules could not do.
- The author of what a rule writes is the actor of the command that ran it. A rule is not a role, and DEC-0046's author is a role and a session.
- "After a note is written" is `note write` and `question ask`; the entities a rule writes do not run the rules again, so one command makes one run.
- `init` writes the example rules commented out. Written active, they would act in every repository `init` touches, including the test fixtures of 28 test files, and DEC-0050 says the values are each repository's to set. MIS-0087 accepts a file with only comments as one with no rules. If the human wants them active, it is a change to this line and to `tests/cli/init.rs` only.
- The `fixed` moves are by the reviewer role, which DEC-0046 allows, at a `valid` verdict, which is what DEC-0050's "once valid" means.

**Existing code to reuse.** `checks::run`'s reading of the file and its failures; `notes.rs`'s reading of every note type; `Store::log` and `Store::written_at`; `mission::create`, `plan::Plan`; `note::create` and the question's creation in `question.rs`; `question::session_of_env`; `writer`, `retried`, `now`; `note::fix`'s move; `read.rs`'s `link`; `state_of`, `run_as`, `Repo` and the review helpers of the CLI tests.

**Stop conditions.** If MIS-0087's model lacks something this mission needs, stop and say what; do not change `crates/minifactory-model`. If a change is needed outside `touches` (another command's output, the view, `status.rs`), stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it.
