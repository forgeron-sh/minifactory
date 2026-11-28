+++
id = "MIS-0057"
title = "minifactory instructions prints the method of each agent role, written for a project that runs on Minifactory"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0005", "DEC-0010", "DEC-0011", "DEC-0013", "DEC-0035", "DEC-0037"]
context = ["CLAUDE.md", "work/decisions/DEC-0037-minifactory-ships-the-role-instructions-of-the-projects-it-runs.md", "work/decisions/DEC-0011-instructions-as-skills.md", "work/decisions/DEC-0005-findings.md", "work/decisions/DEC-0035-every-writing-command-checks-the-role-marker.md", ".claude/skills/", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "docs/getting-started.md"]
touches = [
  "crates/minifactory-cli/instructions/author.md",
  "crates/minifactory-cli/instructions/coder.md",
  "crates/minifactory-cli/instructions/reviewer.md",
  "crates/minifactory-cli/instructions/fixer.md",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/tests/cli/instructions.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

An agent launched by `run` in a project that runs on Minifactory learns the method of its role only from the prompt the human writes in `agent.toml` (DEC-0013). The skills of `.claude/skills/` (DEC-0011) are written for this repository's file flow and never name a `minifactory` command, so `docs/getting-started.md` carries every step by hand in its example prompt (NB-0177). DEC-0037 (accepted) decides the answer; this mission implements it and settles NB-0177.

After this mission:
- the binary embeds four instruction texts, one per agent role (`author`, `coder`, `reviewer`, `fixer`), in English, each the method of its skill adapted to a project that runs on Minifactory: every step that reads or changes the work is a `minifactory` command, never a file of `work/`;
- `minifactory instructions <role>` prints the text of that role on stdout, exit 0, reads nothing, writes nothing, needs no repository, and is a read command in `Command::writes` (DEC-0035, DEC-0037). `human` and any other word are refused;
- a unit test proves that every `minifactory <command>` a text names is a command of the binary, and, for a command with subcommands, that the word after it is one of them;
- the example prompt of `docs/getting-started.md` is the one line of DEC-0037.

**The skills each text adapts** (`.claude/skills/`, exist, unchanged by this mission):
- `author`: `write-mission` and `write-milestone`;
- `coder`: `implement-mission`, with its references `report-format.md` and `variants.md`;
- `reviewer`: `review-mission`, with its reference `note-template.md`, and `write-fix-brief`;
- `fixer`: `apply-fixes`.

**The commands an agent never runs** (the set the texts name below): the human gates `decision accept`, `decision reject`, `decision supersede`, `mission ready`, `mission resolve`, `mission hold`, `mission release`, `question answer`, `drive create`, `drive caps`, `drive clean`, `run`, `worktree`, `merge` and `orchestrate` (DEC-0010, each refused to an agent today), and `sync`, since `run` sends the session's records itself.

**Where the work of each role lives in a project on Minifactory**, verified against the code at `ab85fd8`:
- the mission, its milestones, its fix items: `minifactory show <ID>`, `minifactory board <MIS-ID>`, `minifactory log <MIS-ID>` (the last verdict's findings);
- the mission drive: its identifier is on the first line of `board`; its folder is `.minifactory/drives/<DRV-ID>/` in the mission's worktree, which `worktree` restores; its imposed layout accepts files only under `milestones/<MIL-ID>/`, `fixes/<N>/` (N from 1 to 3) and `findings/` (`Layout::allows`, model `drive/content.rs`); its writers are `coder` and `fixer` (`Drive::for_mission`); it is saved at `milestone start`, `milestone done`, `fix start`, `fix done`, by `minifactory drive save <DRV-ID>`, and by `run` when the session ends;
- the notebook: the drive named `notebook` (DEC-0005), free layout, writer `reviewer`, read with `minifactory notebook` and `minifactory notebook --for <MIS-ID>`; a note is a file whose `+++` front matter holds at least `id`, `status` (`open`, `fixed` or `obsolete`) and `file` (`notebook.rs`). A project may have none: `notebook` then prints the command a human runs to create it;
- the plan of `mission new --from`: TOML with `title`, `body`, `decided`, `touches`, `lane`, `difficulty`, `model` and one `[[milestones]]` table per milestone with `position`, `title` and `body` (`plan.rs`, `PLAN_FORMAT`). A plan is fixed once created;
- milestone steps are refused out of order: `start`, `tests-written --files`, `implementation-done --files`, `done`; the last `milestone done` and the last `fix done` of a round move the mission to review; the third `review not-valid` moves it to `problem`.

## Scope

**Out of scope.**
- `run` injecting the text into the prompt, or `agents` or `init` installing it in the project: DEC-0037 rules both out.
- Any change to `.claude/skills/`, `instructions/VERSION`, `instructions/CHANGELOG.md` or `instructions/README.md`: the set of DEC-0011 is unchanged in content, and the embedded texts are versioned with the binary (DEC-0037). See Notes.
- New verdict words in the CLI (`valid, chores pending`, `not valid, needs a human`): DEC-0011 leaves them out of the product. The reviewer text maps them onto the two existing verdicts and a question (Notes).
- A way for the human to discard a draft that an author replaced: a product gap noted for a later decision, not settled here.
- A test that every option (`--files`, `--finding`, ...) a text names exists: the reviewer checks the options the checklist lists by reading; the unit test covers commands and subcommands.
- `README.md`, and every section of `docs/getting-started.md` other than the two passages named in milestone 4.
- The files MIS-0056 edits (`merge.rs`, `orchestrate.rs`, `overview.rs`, `run.rs`, `init.rs`, `agents.rs`), and any line of `cli.rs` and `main.rs` other than the new command, its `writes` arm, its dispatch arm and its `mod` line.
- Every notebook note other than NB-0177.

**Accepted risks.**
- The texts and the skills drift apart when the method changes: DEC-0037 keeps them in line by hand. The doc comment of `instructions.rs` names the skills each text adapts, so the next change finds both.
- No real agent session follows the texts in this mission: the tests prove the commands exist and the required steps are named, not that a model obeys them. The next demo rehearsal is the live check.
- In a project without a notebook drive, the reviewer writes no note: the text says so and points to the creation command `notebook` prints, which a human runs.
- The name check reads a lowercase word after `minifactory ` (with a space) only: a path such as `.minifactory/drives/` or the capitalized product name is not read as a command. A text that writes a command another way (`mini factory`, a line break inside it) escapes the check.

**Review focus.**
- A command or subcommand named in a text that the binary lacks, or a checker that misses one at the subcommand level (milestone 1, then milestones 2 and 3).
- `human`, a capitalized role or an unknown word printing a text or exiting 0 (milestone 1).
- `instructions` refusing a malformed `MINIFACTORY_ROLE`, or failing outside a git repository (milestone 1).
- A text that sends the agent to a file of `work/`, to this repository's skills, or to a Rust tool, or that omits a step command its role needs (milestones 2 and 3).
- A reviewer text whose blocking rule or finding shape loses one of the four tests or the class of a fix item (milestone 3).

## Milestones

1. **`minifactory instructions <role>` prints the embedded text, and a checker finds every command a text names, tests first.** New binary test file `tests/cli/instructions.rs`, registered in `tests/cli/main.rs`, written first and failing before: for each of `author`, `coder`, `reviewer`, `fixer`, `instructions <role>` run in a temporary directory that is not a git repository exits 0 and prints on stdout exactly the bytes of `crates/minifactory-cli/instructions/<role>.md` (read in the test with `include_str!`), with stderr empty; the same with `MINIFACTORY_ROLE=Coder` set gives the same stdout and exit 0 (a read command, DEC-0035); `instructions human` exits 1 with one stderr line that names `human`, says it is not an agent role and lists the four roles, in the form `run` uses (`cannot run ... as human`, run.rs, exists); `instructions robot` and `instructions Coder` exit 1 with one stderr line and an empty stdout; `instructions` with no role exits 1; `--json` gives one value with `role` and `text`. New module `src/instructions.rs` embeds the four files with `include_str!` and holds a pure function that returns the names of the commands a text gets wrong, given the clap command tree (`<Cli as clap::CommandFactory>::command()`): it reads every `minifactory` followed by one space and a word of lowercase letters and hyphens; the word must be a top-level command; when that command has subcommands, the next word must be one of them. Unit tests first: it flags `minifactory frobnicate`, `minifactory milestone finish`, `minifactory review invalid MIS-0001` and `minifactory milestone` at the end of a line, and accepts `minifactory milestone tests-written MIL-0001 --files a`, `` `minifactory show MIS-0001` `` and `.minifactory/drives/DRV-0001/`; a unit test runs it on the four embedded texts and expects no name. `cli.rs` gains the `Instructions` variant, with `role: Role` as `run` takes it, in the read group of `Command::writes`; `main.rs` gains its `mod` line and dispatch arm. Each of the four files holds at least its title line at the end of this milestone; milestones 2 and 3 write them.

2. **The coder and fixer texts, tests first.** A unit test in `instructions.rs`, first and failing before, asserts that each text holds the literal strings listed for its role in the checklist, and that none of the four holds `work/`, `mission.md`, `.claude/`, `fix-brief` or `cargo` (the forbidden strings; a project on Minifactory has no such files and may not use Rust). Then `coder.md` adapts `implement-mission` and `fixer.md` adapts `apply-fixes` with the content the checklist lists for them, each step that reads or changes the work being a `minifactory` command of the Objective's lists; git stays the tool for commits and diffs. Notes go to the mission drive's folder at the paths of the imposed layout, findings for the notebook to its `findings/` folder (DEC-0005), and a blocked step becomes a question through `question ask`, after which the session ends. The name check of milestone 1 passes on both texts. If a step of either skill has no command or drive path to carry it, stop and say so in the report.

3. **The reviewer and author texts, tests first.** The unit test of milestone 2 gains the literal strings of these two roles, first and failing before. Then `reviewer.md` adapts `review-mission`, `write-fix-brief` and `note-template.md`, and `author.md` adapts `write-mission` and `write-milestone`, with the content the checklist lists for them. The reviewer's fix brief is the set of findings of `review not-valid`: one `--finding` per item, its first line the item's title, its body the item's fields. The reviewer maps the two verdicts the CLI lacks as Notes say. The author's mission is a plan file created with `mission new --from`, its body holding the Objective, Scope, Checklist and Notes sections in markdown. The doc comment of `instructions.rs` names, per text, the skills it adapts and says the two sets are kept in line by hand (DEC-0037). The name check passes on all four texts.

4. **`docs/getting-started.md` points the agent to `minifactory instructions`.** In section 3, "Example for the Claude Code CLI", the `prompt` of the example `agent.toml` becomes the one line of DEC-0037, `Run "minifactory instructions {role}" and follow it for {mission}.`, as valid TOML; the `command`, `[models]` and the bullet list after it are unchanged except where a sentence describes the old multi-line prompt. In section 2, "AGENTS.md", the sentence that says the agent's prompt carries the steps is replaced by one that names `minifactory instructions <role>`. No other line of the file changes. The coder writes the example to an `agent.toml` in a scratch configuration directory, runs `minifactory run <MIS-ID> coder --dry-run` on a scratch project and `minifactory instructions coder`, and puts both outputs in the report, so the guide's claim "Every command below was run" holds.

## Checklist

- [ ] For each role of `author`, `coder`, `reviewer`, `fixer`, `minifactory instructions <role>` in a directory that is not a git repository exits 0 and prints exactly the bytes of `crates/minifactory-cli/instructions/<role>.md`, with stderr empty; shown by binary tests in `tests/cli/instructions.rs` that fail before the change (milestone 1).
- [ ] With `MINIFACTORY_ROLE=Coder` set, `instructions coder` prints the same stdout and exits 0, and `Command::writes` puts `Instructions` in its read group; shown by a binary test and by reading `cli.rs` (milestone 1).
- [ ] `instructions human` exits 1 with one stderr line naming `human` as not an agent role and listing the four roles; `instructions robot`, `instructions Coder` and `instructions` with no role each exit 1 with one stderr line and an empty stdout; shown by binary tests (milestone 1).
- [ ] `instructions <role> --json` prints one JSON value whose `role` is the role and whose `text` is the file's text; shown by a binary test (milestone 1).
- [ ] The checker flags `minifactory frobnicate`, `minifactory milestone finish`, `minifactory review invalid MIS-0001` and a bare `minifactory milestone` at a line's end, and accepts `minifactory milestone tests-written MIL-0001 --files a`, `` `minifactory show MIS-0001` `` and `.minifactory/drives/DRV-0001/`; shown by unit tests in `instructions.rs` (milestone 1).
- [ ] The checker finds no wrong command in any of the four embedded texts; shown by a unit test in `instructions.rs` that runs on the embedded texts, not on copies (milestones 1 to 3).
- [ ] None of the four texts holds `work/`, `mission.md`, `.claude/`, `fix-brief` or `cargo`; shown by a unit test in `instructions.rs` (milestone 2).
- [ ] Each of the four texts holds `minifactory show`, `minifactory question ask`, `--option`, `MINIFACTORY_ANSWERS`, `minifactory notebook`, `minifactory mission ready`, `minifactory merge` and `minifactory orchestrate`, and says by reading that every command of the never-run set in the Objective is refused to it or not its to run, and that every step that reads or changes the work goes through `minifactory`; shown by a unit test for the strings and by reading (milestones 2 and 3).
- [ ] The coder text holds `minifactory board`, `minifactory milestone start`, `minifactory milestone tests-written`, `minifactory milestone implementation-done`, `minifactory milestone done`, `--files`, `minifactory checks`, `minifactory drive save` and `milestones/`; shown by the unit test (milestone 2).
- [ ] The coder text says, by reading: the milestones in `board` order; the contract with one row per requirement and per variant before any code, with the dimensions of `variants.md`; tests written and seen failing before `tests-written`, a commit of the tests, then the code and a commit, then `implementation-done` and `done`; the contract, notes with a `next:` line and the report in `.minifactory/drives/<DRV-ID>/milestones/<MIL-ID>/`; how to resume from those notes; the self-review gate of `implement-mission` before the last `milestone done`; the report shape of `report-format.md` mapping each checklist line to its test, written before the last `milestone done`; staying inside the mission's touches; no push, merge or pull request; the stop conditions of `implement-mission` ending in `question ask` (milestone 2).
- [ ] The fixer text holds `minifactory board`, `minifactory fix start`, `minifactory fix done`, `minifactory log`, `minifactory checks` and `fixes/`; shown by the unit test (milestone 2).
- [ ] The fixer text says, by reading: the round's items read with `board`, `show <FIX-ID>` and `log <MIS-ID>`; each item's evidence reproduced before any fix, and an item that looks wrong asked with `question ask`, not implemented; per item in order: `fix start`, siblings, tests first and committed, the fix committed, side effects, `fix done`; notes and the round's report in `.minifactory/drives/<DRV-ID>/fixes/<N>/`, written before the last `fix done`; no note fixed outside the items; `minifactory checks` once at the end (milestone 2).
- [ ] The reviewer text holds `minifactory board`, `minifactory log`, `minifactory checks`, `minifactory review valid`, `minifactory review not-valid`, `--finding`, `minifactory drive restore` and `minifactory drive save`; shown by the unit test (milestone 3).
- [ ] The reviewer text says, by reading: the coder's notes and report read in the mission drive's folder; `minifactory checks` and the branch's diff against its base read with git; each checklist line matched to a test that can fail; the four tests of a blocking finding (category, evidence, realistic actor, in scope) and the three rules after them, as `review-mission` words them; one `--finding` per blocking finding, its first line an imperative title and its body the fields of a `write-fix-brief` item (blocks because, evidence, actor, expected naming the whole input class, scope, proof of done, non-goals); that the third not-valid verdict sends the mission to `problem`; after a fix round, the previous round's items as the standard and the fix diff only; the mapping of chores and of "needs a human" given in Notes; notebook notes written as files of the notebook drive with the fields of `note-template.md`, restored and saved with `drive restore` and `drive save`, the coder's and fixer's `findings/` judged for entry, and no note written when the project has no notebook drive; never an edit of code or tests (milestone 3).
- [ ] The author text holds `minifactory mission new --from`, `minifactory list decisions`, `minifactory decision propose` and `[[milestones]]`; shown by the unit test (milestone 3).
- [ ] The author text says, by reading: the intent in one sentence and a split when it needs two deliverables; open choices asked with `question ask`, at most three, recommendation first; a missing decision proposed with `decision propose` and the mission not created; the checklist rules of `write-mission` (one observable claim per line with its proof, bounded quantifiers, allowed and refused cases paired, the two standard last lines); the Scope section; 2 to 5 milestones per `write-milestone`; `lane`, `difficulty` and `model` per `write-mission`; every field of the plan file; that a created plan is fixed, so a correction is a new mission; that `mission ready` is the human's (milestone 3).
- [ ] The doc comment of `instructions.rs` names the skills each text adapts and that the two sets are kept in line by hand (milestone 3).
- [ ] The example `prompt` of `docs/getting-started.md` is the line `Run "minifactory instructions {role}" and follow it for {mission}.`, the section 2 sentence names `minifactory instructions <role>`, `git diff` of the file shows no other changed line beyond the sentences describing the old prompt, and the report holds the output of `run --dry-run` with that example and of `instructions coder` (milestone 4).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0037 is the rule. DEC-0011 says what the skills are and that the CLI keeps the verdicts `valid` and `not valid`. DEC-0005 says who writes the notebook and that the coder and fixer propose findings in `findings/`. DEC-0035 is why `instructions` is a read command. `.claude/skills/` is the method to adapt: read the six skills and their references whole before writing a text. `cli.rs` and `main.rs` show how a command is added and classed. `docs/getting-started.md` holds the prompt to replace and the hand-written steps the texts now carry.

**Choices made by the author.**
- The texts live in `crates/minifactory-cli/instructions/<role>.md`, embedded with `include_str!`: one file per role reads and diffs as text, and the crate folder keeps them out of the root `instructions/` folder of DEC-0011, which versions the skills.
- `instructions/VERSION` and `CHANGELOG.md` do not change: they version the set of `.claude/skills/` (DEC-0011), whose content this mission does not change; DEC-0037 makes the embedded texts part of the binary's version. A later change of method that touches both sets bumps the set and changes the texts together.
- The role is parsed as `run` parses it (`Role` through clap), and `human` is refused by the command in the form `run` uses: exit 1 and one line, the convention of every refusal of the binary, clap's usage errors included.
- `--json` gives `role` and `text`, since every command takes `--json`.
- The name check is a unit test over the clap tree, not a binary test running `--help`: it needs no process per name and sees subcommands directly. It reads `minifactory` plus one space plus a lowercase word, so a text writes commands that way and never uses "minifactory" as a lowercase word before prose ("the minifactory binary" would fail the check: write "the binary").
- A required-strings unit test makes a stub text fail; the method content is checked by reading, against the items listed per role.
- The two verdicts the CLI lacks, in the reviewer text: a chore (a missing artifact) is not a blocking finding, so the verdict is `review valid` and the chore becomes a notebook note; a blocking finding whose fix needs a file outside `touches` or a new decision gives no verdict: the reviewer asks the human with `question ask` and ends, and the mission stays in review until the answer.
- Fix rounds: in the product every round is worked by a `fixer` session (`turn` in `run.rs`), so the fixer text covers rounds 1 to 3 alike and drops the "resumed coder" of DEC-0011's file flow.
- A notebook note's file is `<id>.md` at the root of the notebook drive, and its `id` is `<MIS-ID>-<n>`, n counting from 1 within that review: unique without a counter, and `notebook` reads any string.
- An author launched on an existing draft reads it with `show`, runs the self-check of `write-mission` on it, and when it fails writes a corrected plan as a new mission and asks the human with `question ask` which to validate.
- `docs/getting-started.md`: the brief limits edits to the agent-prompt section; the section 2 sentence "the agent's prompt below carries the steps instead" becomes false with the one-line prompt, so it is replaced too, and nothing else.
- Lane `light`: no store write, no concurrency, no human gate added, no adversary. Difficulty `medium`: the code is small, but four texts must adapt six skills faithfully to commands the coder must check one by one; tests decide the commands, reading decides the method. Model `sonnet`, per the mapping of `work/FLOW.md` (DEC-0008).

**Existing code to reuse.** `Role` and its parser (model `role.rs`, exists); the refusal of `human` in `run::run` (run.rs, exists) as the message form; `Output` and its `insert` (output.rs, exists); `minifactory`, `Run` and the temporary-directory helpers in `tests/cli/common.rs` (exist, reuse; `run_marked` in `tests/cli/marker.rs` shows how a marker is set).

**Coordination.** MIS-0056 runs in parallel and may edit help text in `cli.rs`. Keep the `cli.rs` and `main.rs` edits to the new variant, its doc comment, its arm in `Command::writes`, its dispatch arm and its `mod` line, so the two merge without conflict. `Command::writes` is an exhaustive match: adding the variant without its arm does not build, which is the point.

**Stop conditions.** Stop and say so in the report when:
- a step a skill requires has no command, option or drive path to carry it in the product;
- a command a text needs is refused to that role by the code (for example a drive the role may not save);
- a file outside `touches` must change.

**Notebook.** This mission settles NB-0177. NB-0175 (`agents` does not say to commit `AGENTS.md`) is about `agents` and stays open.
