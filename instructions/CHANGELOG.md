# Changelog

## 4.7.0 (2026-12-06)

The `triage` agent writes its recommendation with `ticket recommend` (DEC-0114, MIS-0286) in place of a project question that begins "Recommend".

Changed:
- `triage`: where the gate refuses a move, the agent runs `minifactory ticket recommend <ID> accept --priority P`, `wontdo --reason R` or `duplicate <OTHER-ID>`. Five ways to write instead of four.

Expected effect: a recommendation is one row of the Inbox with the action and its author, and the sweep of `veto` or `auto` can pass it, which a question never allowed.

Measure: recommendations written, and how many the human refuses.

## 4.6.0 (2026-12-06)

The `triage` agent gets its procedure (DEC-0114, MIS-0265), replacing the placeholder.

Changed:
- `triage`: reads the decisions, the open missions and deliveries and the other tickets, then does one thing per ticket: accept, won't do, duplicate, group into a draft delivery (never an initiative), ask, or leave for shaping. Its move out of `triage` is the gate `gate.triage-ticket`: where the server refuses it, the agent writes its choice as a non-blocking project question instead. A risk is only ever recommended.

Expected effect: tickets in `triage` leave it, or carry a stated recommendation, without the human reading each one first.

Measure: tickets accepted or set to won't do by a triage session, and how many of them the human then reverses.

## 4.5.0 (2026-12-06)

The steward is retired and the `triage` agent takes its place (DEC-0114). Its text is a short placeholder until MIS-0265 writes the procedure.

Removed:
- `steward`: the whole text, with its grouping of notes into draft deliveries and the interval that started it.

Added:
- `triage`: a placeholder text for the agent bound to the project that treats the tickets in `triage`. It reads, asks non-blocking questions at the project scope, and changes nothing.

Expected effect: no session runs under the old name; the `triage` agent exists and waits for its procedure.

Measure: sessions of the `triage` role started before MIS-0265 merges, expected none.

## 4.4.0 (2026-12-06)

The role texts become skills that `minifactory start` loads into the worktree (DEC-0116), and read the workspace of `.minifactory/` instead of asking the CLI for it (DEC-0115).

Changed:
- The author, coder, reviewer and fixer read the mission, its milestones, its decisions and the review from `.minifactory/` and use `minifactory show` and `minifactory log` only for what the folder does not hold.
- `minifactory start` writes the role's skill as `minifactory-write-mission`, `minifactory-implement-mission`, `minifactory-review-mission` or `minifactory-apply-fixes` in the skills folder of the agent tool, excluded from commits. A tool with no skills folder gets `.minifactory/INSTRUCTIONS.md`, which the README names.

Expected effect: no turn spent on fetching a brief, and a method the tool applies by itself.

Measure: tool calls before the first edit of a coder session.

## 4.3.0 (2026-12-06)

The note family is removed (DEC-0067), so the roles read tickets with `minifactory ticket list` and write no plain note.

Changed:
- `minifactory notes --for` and `--scope` become `minifactory ticket list --for` and `--scope` in the coder, fixer, reviewer, author and steward texts.
- The "Writing a note" sections lose the plain note, and the reviewer no longer archives one: only a trap is set obsolete or moved to the project.

Expected effect: no agent runs the retired `notes` command.

Measure: sessions whose log holds a refused `minifactory notes`.

## 4.2.0 (2026-12-06)

The review gains its finder and verifier skills and the rules of a re-review (DEC-0086).

Added:
- `review-contract`, `review-defects` and `verify-finding`: the contract finder, the defect finder and the verifier of one finding, each with the do-not-flag list.
- `review-mission`: the lead's part, and the shape of `review.md` (verdict, blocks with trigger and proof, chores, coverage).
- Re-review rules in the model: a new finding outside the fix diff is a ticket, and a finding asking to undo an earlier round is dropped unless marked security.

Expected effect: fewer blocks that did not deserve a round.

Measure: blocks overturned by a human, and tickets from reviews that were declined.

## 4.1.0 (2026-12-05)

A removed test is accepted by `minifactory check mission` when the report lists it under "Tests removed" with a reason, and the report format names that section.

Added:
- `implement-mission`: the "Tests removed" item in `references/report-format.md`, before Dependencies: one line per removed test, naming it and giving the reason. `minifactory check mission` reads the section by its heading.

Expected effect: fewer branches that dodge the check by their name.

Measure: missions whose report holds a "Tests removed" section against missions where `check mission` failed on a removed test.

## 4.0.0 (2026-12-05)

The reviewer starts only when the host's checks passed at the head, and runs nothing (DEC-0064, DEC-0085). What counts as evidence for a block changes, so the version is major.

Removed:
- `reviewer`: running `minifactory checks` at the start of a review, of a fix round and of a merge round, and the failing test the reviewer ran itself as evidence.

Added:
- `reviewer`: a rule that it is started only on a mission in `in review` and runs no build or test.

Expected effect: a review spends no session on what the host's checks already decided.

Measure: reviewer sessions per mission and their cost, compared with 3.1.0.

## 3.1.1 (2026-12-05)

The binary's instructions no longer name `minifactory merge` and `minifactory orchestrate`, which DEC-0110 retires with the local run machinery.

Removed:
- `author`, `coder`, `reviewer`, `fixer` and `steward` (the texts shipped by the binary): `minifactory merge` and `minifactory orchestrate` in the list of commands that are not the role's.

## 3.1.0 (2026-12-05)

Every skill and every file of the binary's instructions ends with a debrief of five fields (DEC-0091), and says that `minifactory report` writes the same thing at any time.

Added:
- A `Debrief` section at the end of each skill and each instructions file: observed, workaround, cost, evidence and suspected cause, where "nothing to report" is valid and nothing blocks the mission.

Expected effect: friction that agents met reaches the events instead of staying in their sessions.

Measure: reports per mission in the `report` source, and how many the inspection corroborates.

## 3.0.0 (2026-12-04)

A mission has no lane, and the reviewer reads instead of running (DEC-0085); the checks run what a program can decide, `minifactory check mission` among them (DEC-0086 stage 2). What counts as evidence for a block changes, so the version is major.

Removed:
- `review-mission`: the steps of `references/full-lane.md` (scratch-project attacks, old-code runs, the bypass search, the concurrency runs) and the file itself; running the checks by the case of `notes/checks.md`; the attempts to break the riskiest invariants.
- `write-mission` and `author` (the text shipped by the binary): the `lane` field and its rule.
- `reviewer` (the text shipped by the binary): the lane in what it reads, and step 9 of the `full` lane.

Changed:
- `review-mission`: reads the diff, the log from the base, the mission, its decisions and the report, and goes through the reading checklist of DEC-0085 without what `check mission` covers (files outside `touches`, milestone order, removed or ignored tests, an added package with no line in the report). A block of wrong behaviour is shown by a check run at the reviewed commit or by the test the fix brief asks for first; after a fix round, the proof of done is read in the checks run at the new head.
- `implement-mission`: `milestone N` in the subject of each milestone's commits, which `check mission` reads; one run of `check mission` in the self-review; the report gains a Dependencies section.

Not changed: the binary's `reviewer` text still runs `minifactory checks`, which now holds the concurrency and mission checks; making it read only waits for the GitHub flow of DEC-0064 (MIS-0127).

Expected effect: review rounds no longer spent on attack campaigns or on reruns of what the checks run, and fewer blocks that a human overturns.

Measure: rounds and minutes per mission, blocks a human overturned or accepted as they were, and defects that escaped to the checks or to a later mission (DEC-0085), in `work/flow-log.md`.

## 2.2.1 (2026-12-03)

`minifactory milestone tests-written` refuses a test file that is not committed (DEC-0053). No role gains or loses a duty, so the version is a patch.

Changed:
- `coder` (the text shipped by the binary): `git commit` the tests, then `minifactory milestone tests-written`, which refuses a file that is untracked or differs from `HEAD`.

Not changed: the skills of `.claude/skills/`, which already say to commit the tests first.

Expected effect: the hash recorded at `tests-written` names tests the commit holds, so a reviewer can read them at that hash.

Measure: `tests-written` refusals per mission in the coder's logs.

## 2.2.0 (2026-12-02)

A commit is tested in full once (DEC-0093), the author lists the tests a mission makes false (DEC-0094), and a test has a time budget (DEC-0096). No role gains or loses a duty it had, so the version is minor.

Added:
- `author`: before the checklist, searches the tests and the source files that decide the behaviour for each behaviour the mission changes or removes, lists the existing tests that become false in Notes with their files, and puts those files in `touches`; the self-check gains the matching line.
- `coder` and `fixer`: a record of the final checks in `notes/checks.md` (commit, each command, passed, failed and ignored counts per binary, wall time), with a flaky test named in an open note rerun alone once.
- `reviewer`: states which case of the reuse rule applied, and measures the tests the mission adds against the 10-second budget.

Changed:
- `coder` and `fixer`: after a milestone, run the milestone's tests and the narrowest test modules of the changed files instead of the whole crate; at the end, one run of fmt, clippy and `cargo test --workspace --no-fail-fast`.
- `reviewer`: when the head is the commit of `notes/checks.md`, runs fmt, clippy, the tests the mission adds or changes, the old-code runs and its attacks, and not the whole suite; it runs the whole suite when the head differs, the record is missing or incomplete, or CI on that commit is red.

Not changed: the texts shipped by the binary (`crates/minifactory-cli/instructions/`), which run `minifactory checks` in a project's store; reusing a recorded result there needs a product change and its own decision. `work/FLOW.md` and `work/prompts/` follow in MIS-0112.

Expected effect: about 8 minutes less per mission on the coder's side and 5 to 7 on the reviewer's, and fewer stops on a test or file the mission had not foreseen.

Measure: elapsed minutes per mission in `work/flow-log.md`, compared before and after; per mission, the files of the final diff outside `touches` and the changed tests Notes did not name.

## 2.1.0 (2026-12-02)

A fifth role, the steward (DEC-0051), is added to the set. No existing role behaves differently, so the version is minor.

Added:
- `steward`: launched by `minifactory run --steward`, bound to the project and not to a mission. Reads `minifactory notes`, `minifactory list initiatives`, `minifactory list decisions` and the project's `AGENTS.md`; groups the live notes that no draft or active initiative gathers into draft initiatives with `minifactory initiative new --title --goal --link <ID>...`; asks one non-blocking question at the project (`minifactory question ask --scope project --blocking false`) where the course and an accepted decision or the direction disagree. Every other command is refused to it, and it never moves a status.

Not changed: `author`, `coder`, `reviewer` and `fixer`. The skills of `.claude/skills/` and `work/` do not gain a steward, because this repository does not run on Minifactory (DEC-0001) and has no store for a steward to read.

Expected effect: the notes agents write are grouped into proposals a human can activate, instead of waiting until a hardening mission is written by hand.

Measure: logging only, in `work/flow-log.md`.

## 2.0.0 (2026-12-02)

The notebook of DEC-0005 is replaced by the typed notes of DEC-0046 and DEC-0049. The channel between coder and reviewer changes, so the version is major.

Changed:
- `coder` and `fixer`: read `minifactory notes --for <MIS-ID>`; write what they notice outside their mission or item at once as a typed note at their mission's scope, with one template per type and `question ask --blocking false`; claim fixes with `minifactory note claim <ID> --link <MIL-ID or FIX-ID>`. The `findings/` of the drive holds only detail linked from a note. The report section "Notebook candidates" becomes "Notes written".
- `reviewer`: reads `minifactory notes --scope <MIS-ID>` and `minifactory notes --for <MIS-ID>`; before the verdict, moves each live note of the coder and the fixer to the project (`note move-to-project`) or closes it (`note obsolete`, `note archive`), leaves questions to the human, and moves the notes the mission settled (`note fix`, `note mitigate`, `obsolete`, `archive`). Writes its own notes at the project scope, with the same templates.
- `author`: reads `minifactory notes` instead of `minifactory notebook`.

Not changed: the skills of `.claude/skills/` and `work/` keep writing `work/notebook/` files, because this repository does not run on Minifactory (DEC-0001); only the place of a note differs, the method is the same. A project with a `notebook` drive runs `minifactory note import` once when it upgrades.

Expected effect: what agents notice is typed, scoped and ruled on in the store, with no note left open at a mission's scope after its review.

Measure: logging only, in `work/flow-log.md`.

## 1.4.0 (2026-12-01)

A merge round whose two sides cannot both stand asks the human (NB-0224), and says where its notes go (NB-0223).

Changed:
- `coder`: in a merge round, when keeping one side's behaviour drops the other's, the coder does not choose: it asks with `minifactory question ask`, naming both missions and both outcomes and recommending one, and finishes the round as answered. When both intents can stand together it merges without asking. Its notes go in `fixes/merge-<n>/` of the mission drive, written with the file tools.
- `reviewer`: a merge round that drops either side's intent without an answer from the human is a blocking finding.

Expected effect: no choice between two validated missions is made by an agent alone, and a merge round's reasoning is saved in the drive.

Measure: logging only, in `work/flow-log.md`.

## 1.3.0 (2026-12-01)

A merge conflict is no longer left to the human (DEC-0042).

Changed:
- `coder`: a new section "A merge round": merge the base the item names into the mission branch with a merge commit (no rebase, no force push), keep the intent of both sides, run the checks, commit, `fix done`.
- `reviewer`: a new section "After a merge round": judge the merge commit and the diff since the last verdict, against the mission and the base's changes, blocking only under the usual tests.
- `fixer`: says a merge round is not its own.

Expected effect: a conflict between two missions on the same files is resolved by an agent and reviewed before the base moves, with no unreviewed hand merge.

Measure: logging only, in `work/flow-log.md`.

## 1.2.0 (2026-11-27)

One rule added at the human's request.

Changed:
- `write-mission` and `write-milestone`: when a mission changes a function's signature, every caller, tests included, is found by search and put in `touches`. MIS-0039 edited `orchestrate.rs` outside its touches for this reason (NB-0140).

Expected effect: no coder stopped, or edits accepted outside `touches`, because a changed signature breaks a caller the author did not list.

Measure: logging only, in `work/flow-log.md`.

## 1.1.0 (2026-11-25)

Two rules added at the human's request.

Changed:
- `implement-mission`: a new section "Asking the human". It says when a choice is a question rather than a ruling. A session launched by `run` asks through the inbox (`minifactory question ask`) and stops. A session started with `MINIFACTORY_ANSWERS` reads the answers and resumes from its notes (DEC-0017).
- `write-milestone` and `write-mission`: a new variant of a project enum and every exhaustive match it breaks go in one milestone, found by search, tests included. MIS-0020 and MIS-0022 each left the workspace unbuildable between two milestones (NB-0079).

Expected effect: no broken build between milestones when an enum grows; questions reach the human through the inbox instead of a report read only at review.

Measure: logging only, in `work/flow-log.md`.

## 1.0.1 (2026-11-25)

Installed in this repository. No change of behaviour: the skills are unchanged and live in `.claude/skills/`; this folder keeps the README, the changelog and the evaluation protocol. The orchestration rules were adopted by DEC-0011, mapped onto the current model (verdicts `valid` and `not valid` in the CLI, three fix rounds then `problem`).

Measure: logging only, in `work/flow-log.md`. No evaluation protocol is run for now.

## 1.0.0 (2026-11-24)

First versioned set. Baseline for comparison: the prompts in `work/prompts/` at the same date ("v0"), at commit a0a9714 of this repository.

Added:
- `write-mission` and `write-milestone`. No author instruction existed before.
- `write-fix-brief` and `apply-fixes`. Fix rounds were described only inside the coder and reviewer prompts.
- `implement-mission`: a contract with variants before code, a self-review gate, stop rules, notes for resuming.
- `review-mission`: four blocking tests, the verdicts `valid, chores pending` and `not valid, needs a human`, a re-review limited to the fix brief and the fix diff, notebook upkeep.

Changed against v0:
- A crafted input blocks only when the mission names that adversary.
- A reachable security defect blocks even when no checklist line covers it, and so does a wrong result on an input the mission covers or that normal use produces.
- On a later review, a variant outside the class the fix brief named is a note.
- A missing report artifact is a chore, not a fix round.

Expected effect, to be measured:
- fewer fix rounds per mission and fewer agent minutes to a clean merge;
- seeded-defect recall of the reviewer not lower than v0 by more than 10 points;
- false blocks on clean diffs not higher than v0.

Result: not measured yet. The first step is a run of v0 against itself to size the run-to-run noise.
