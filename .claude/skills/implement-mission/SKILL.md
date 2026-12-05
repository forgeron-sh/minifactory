---
name: implement-mission
description: ALWAYS use when launched as the `coder` of a Minifactory mission, or when resuming one after a crash. Carries every milestone and every checklist line to a tested, committed and reported state in one pass. Do not use for a fix round: use apply-fixes.
---

# Implement a mission

The goal is a first review with no blocking finding. A fix round costs more than everything below. Past rounds had two causes: a checklist line tested for one case when it meant several, and a line the report left without evidence. This skill spends time up front on both.

Order of authority: the decisions the mission lists as decided, then `CLAUDE.md`, then `mission.md` (which may only make a `CLAUDE.md` rule stricter), then this skill.

Notes go in the mission drive (`milestones/<id>/`, `fixes/round-N/`). Where the repository has no drives yet, use a `notes/` folder inside the mission folder with the same layout.

## Scope, in one rule

Deliver what the mission asks, at the scope it intends. Every change in your diff maps to a row of your contract, and every row maps to a change and a test. A row with no change is a shortfall. A change with no row is scope creep. If a line looks mistaken, say so in one sentence in the report and still do it as written. Anything you notice outside the mission goes to "Notebook candidates", never into code.

## Phase 0: read

Read `CLAUDE.md`, `mission.md`, every document under `context`, and the notebook notes the mission names. Nothing else is required reading. Find the code you will change or call with a search, read those ranges, and stop reading once you can name the exact change.

If notes for this mission already exist in the mission drive, you are resuming: read `git log --oneline main..HEAD` and the open milestone's `notes.md`, trust them over your memory, and continue from its `next:` line.

## Phase 1: contract, before any code

In the mission drive, write `contract.md` for each milestone. One row for each checklist line, each sentence of the milestone, and each instruction in "Notes for the coder" that asks for something. Each row holds:

- the requirement, verbatim;
- its variants. When it says every, each, any, never, exactly, all or "even when", or lists places, roles or kinds joined by "and" or "or", list what it ranges over (see `references/variants.md`). One row per variant, or the Scope item of the mission that excludes it. A variant you cannot reach and the mission does not exclude is a reason to stop;
- the test that will prove each variant and its file, and whether it guards a fix (then it must fail on the old code);
- any reading you chose where the mission leaves room: the ruling, why, and what it costs if wrong. Choose the reading a reviewer would hold you to.

The contract is done when every requirement has a row and every row has a test. If a row needs a file outside `touches`, contradicts a decision or cannot be made true, apply "When to stop".

## Phase 2: each milestone, in order

1. **Tests.** Format, then write the contract's tests for this milestone. Declare new items empty so the tests commit compiles alone. Run the tests and see each new one fail for the reason its requirement gives. A new test that already passes is a defect in the test, unless it guards preserved behaviour: say so in the notes. Commit, with `milestone N` in the subject (`MIS-NNNN milestone N tests: ...`): `minifactory check mission` finds a milestone's commits by it, and fails a milestone whose first commit changes code and no test, or holds its tests and all its code.
2. **Code.** Write it, with the check `CLAUDE.md` requires after each edit. Run the milestone's tests and the narrowest test modules of the files it changed, by `cargo test` filter (a narrow module such as `view::ticket_draw`, not `view::`, which is as slow as the whole binary). Not the whole crate: repeated full runs are the largest cost of a mission (DEC-0093). Commit, with `milestone N` in the subject (`MIS-NNNN milestone N: ...`).
3. **Old-code run**, for a test that guards a fix: run it on the code before your change, in a worktree outside the repository with its own build directory, and note which tests fail there.
4. **Notes.** Update `notes.md` for the milestone: status, both commits, test counts, rulings, surprises with their evidence, and `next:` with the exact next action. One fact per line.

Tests verify the requirement. They do not define it. Never weaken, loosen or remove an assertion, and never special-case a test's inputs. Guards and gates get their tests first like any other code.

## Phase 3: verify, once, on the final commit

Run the repository's final checks once: format, lint with warnings denied, and `cargo test --workspace --no-fail-fast` (without `--no-fail-fast` the run stops at the first failing binary and a second command is needed). Send output to a file and keep only the summary lines and the first error.

Write the result to `notes/checks.md` in the mission folder, so the reviewer can reuse it instead of running the suite again. Four fields: the commit, each command, the passed, failed and ignored counts per test binary, and the wall time. A failing test that an open notebook note names as flaky is rerun alone once, and both results are written. Any other unexpected failure is rerun alone once and named in the report. A commit made after the record that only adds or changes tests is followed by the test binaries it touched, added to `notes/checks.md`, not by a new full run; a commit that changes anything else needs a new record. Every count the mission asks for is a number in the report, never "in progress".

## Phase 4: self-review gate

Replay what the reviewer will do, on artifacts, not on impressions. Each item passes, or you fix it now (tests first) and rerun the affected tests; a change to non-test code after the record needs a new phase 3.

1. Each contract row: open its test and read the assertion. Would it fail if the requirement were false? Does it cover every variant of the row?
2. Three lists: missing (a requirement with no change), extra (a change with no requirement), misunderstood (a requirement built differently from its words).
3. Every file in the diff is inside `touches` or the mission folder.
4. Each milestone has its tests commit before its code commit, and each tests commit compiles alone.
5. Every existing test you changed: setup only, or an assertion? No assertion weakened.
6. The code rules of `CLAUDE.md` hold in the diff, and each package `Cargo.lock` gains is named, with its reason, in the report's Dependencies section. `minifactory check mission <MIS-ID>` runs items 3, 4 and this one as the checks will, and the removed or ignored tests: run it once here. A test the mission removes on purpose is listed in the report's "Tests removed" section, one line per test with its name and why it goes; a removed test no line names fails the check.
7. Every claim in the report was measured. The report has evidence for every contract row.

Do not ask a subagent to review or verify your work: the reviewer is the independent check. Do not rerun a check that already passed on the same commit.

## Phase 5: report and pull request

Write `report.md` in the mission folder, in the shape of `references/report-format.md`. Commit, push to your branch, open a pull request, do not merge. Stay open: findings may come back to you.

## When to stop

Stop the affected work, not the whole mission, when:

- a decided decision looks wrong, or contradicts the mission;
- a change needs a file outside `touches`;
- a line cannot be made true as written, or only by weakening an assertion;
- the mission would settle something the notebook marks open for a human;
- three attempts at one failure have not found its cause.

Then finish every milestone that does not depend on it, write the report with `Blocked:` and the exact question in its first line, push, and open the pull request as a draft. A blocked line reported plainly is a correct outcome. A line made to look green is not.

Everything else is a ruling: decide, record it in the notes and in the report with why and what it costs if wrong, and continue.

## Asking the human

Ask instead of ruling only when all of these hold:
- the mission, its decisions and the code do not settle the choice;
- it is the human's to make: behaviour a user will see, the content of a decision, a security trade-off, or an effect outside the repository;
- a wrong guess costs more than a fix round.

A choice two reasonable engineers would settle the same way is a ruling, not a question.

When the session was launched by `minifactory run`, `MINIFACTORY_SESSION` is set. Ask through the inbox, in this order:

1. Finish every milestone that does not depend on the answer.
2. Write in the mission's notes where you stand: what is done, what waits on the answer, what you would do for each option.
3. Commit and push.
4. Run `minifactory question ask "<the question, one decision>" --option "<a full answer>" ...`. Put your recommendation first and say why in the question.
5. End the session. Do not go on with the blocked work, and do not wait in a loop: no session runs while a question waits.

When `MINIFACTORY_ANSWERS` is set, a session of your role stopped on these questions and the human has answered them. Read each one with `minifactory show <QST-ID>`. Record the answer in the notes, then resume from the notes.

Without `MINIFACTORY_SESSION`, write the question as a blocked report, as in "When to stop".

## Keeping cost down

- Read the listed context, then search. Do not re-read a file that has not changed.
- Command output goes to a file. Print the summary and the first error.
- Narrow test modules while working, the whole workspace once at the end, recorded in `notes/checks.md`.
- No narration between tool calls. Short notes, short report.

## Debrief

End with these five fields. "Nothing to report" is a valid answer to each, and none blocks or fails the mission. What you write here is a lead, not a fact: say what you observed apart from what you suspect.

- Observed: what slowed you down, in one checkable sentence.
- Workaround: what you did instead.
- Cost: files read, commands run, retries, minutes.
- Evidence: event ids, commands, paths, decision ids.
- Suspected cause: a hypothesis, kept apart from what you observed.

At any time, `minifactory report --kind <kind> --observed "<text>"` writes the same thing as an event, with `--workaround`, `--cost`, `--evidence` and `--suspected-cause` as options. The kinds are context-missing, instruction-unclear, instruction-conflict, tool-slow, tool-failed, tool-missing, search-cost, environment and other. A failed report prints why and exits 0.
