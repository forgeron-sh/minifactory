+++
id = "DEC-0085"
title = "A mission has no lane: the review reads the diff against a fixed checklist, and the checks run the code"
status = "accepted"
amended_by = ["DEC-0119"]
kind = "process"
+++

## Context

DEC-0029 gives every mission a `lane`, `light` or `full`, written by the author and fixed at `ready`. The lane has one effect: in the `full` lane the reviewer adds the steps of `.claude/skills/review-mission/references/full-lane.md` (and step 9 of `crates/minifactory-cli/instructions/reviewer.md`):

- attack the invariants from a scratch project;
- run the new tests on the code before the change;
- read every changed test for a weakened assertion;
- look for a path that bypasses a rule;
- run the concurrency tests five times in a row.

Every one of these steps but two runs code. Since DEC-0064, GitHub Actions runs the checks before the review, and the reviewer no longer runs them. The review still runs builds, tests and attack campaigns of its own.

The research of `docs/research/06-review-and-fix.md` and `07-internal-history.md` says this execution does not pay:

- MIS-0008 passed a `full` lane review at the first round. Its CI then failed on a push defect with git 2.49 and later, which ordinary users hit. The attacks had found crafted objects instead.
- In MIS-0005, the fixes took 25 to 40 of about 270 minutes. The rest was review rounds that re-ran attack campaigns. Rounds 2 to 4 each blocked on a new crafted variant of the same finding.
- Of false approvals in SWE-Review, 82% cite passing tests, often written with the same assumptions as the patch. A reviewer that runs the tests adds nothing the checks do not.
- FLOW.md keeps the `light` lane only if it finds as many blocks as the `full` one. That count rewards blocking, and `flow-log.md` undercounts it anyway.

Review tools in wide use read instead of run. CodeRabbit builds a code graph and passes linter output and CI failure logs to the model as hints; it never runs the project. Anthropic's `code-review` plugin checks `CLAUDE.md` compliance and looks for bugs in the diff, and skips what a linter catches.

## Choice

**No lane.** A mission has no `lane`. The author does not choose one, `ready` does not fix one, and nothing in the flow depends on one. `difficulty` and `model` stay as DEC-0029 says: they choose the models, not the review.

**The checks run the code.** Everything that executes the project is a check of `.minifactory/checks.toml`, run by GitHub Actions on the head of the pull request (DEC-0064, DEC-0078):

- format, lint with warnings denied, the tests, as today;
- the concurrency tests five times in a row, as a check of its own, so a flaky test fails the run instead of a review.

**The review reads.** The reviewer runs no build, no test and no reproduction. It reads `git diff <base>..<head>`, `git log <base>..<head>`, the mission and the coder's report, and goes through one fixed checklist:

1. Each checklist line of the mission has a test in the diff that can fail, and the test is named.
2. Every changed file is inside `touches`.
3. Each milestone's tests are committed before its code.
4. No existing assertion is weakened and no test is removed or ignored.
5. The rules of `CLAUDE.md` that the lint does not catch hold in the diff: no `let _ =` on a fallible result, no `_` arm on this project's enums, no `#[allow]`, no panic or unchecked index outside tests, comments that say why.
6. A new dependency has a reason and no GPL, AGPL or LGPL licence.
7. The callers of what the diff changes, found by search, still hold, as far as reading shows.
8. The report says nothing the diff contradicts.

What the checks cover (format, lint, a failing test, a flaky test) is not a finding of the review.

**What a block needs.** A block still passes the four tests of the `review-mission` skill (category, evidence, realistic actor, in scope). Evidence changes:

- a finding on a mission line, a `touches` path or a rule is shown by quoting the line or rule and the lines of the diff;
- a finding of wrong behaviour is shown by a log of a check run at the reviewed commit, or by the test the fix brief asks the fixer to write first. The fixer commits that test before any fix, and the checks run it. If it passes on the reviewed code, the item is not reproduced: it becomes a note and the round goes on without it, as `apply-fixes` already says;
- a suspicion that none of these can show is a note of kind `question`.

**What is dropped.** The scratch-project attacks and the bypass search as campaigns of their own. A bypass the reader sees in the diff is a finding like any other. Running the new tests on the old code is replaced by checklist item 3, read from `git log`.

## Consequences

- DEC-0029's `lane` field, the `{lane}` placeholder and `--lane` are superseded. A mission implements the removal: the model's `Lane`, the plan key, the `propose` rule field, `show` and `run`. A snapshot written with a lane still reads: the key is ignored and is not written back. `{lane}` in a prompt is refused like any unknown placeholder. `difficulty` and `model` are untouched.
- DEC-0064 holds: the reviewer starts once the checks pass at the head, and now runs nothing at all.
- DEC-0060's card pills, DEC-0061's and DEC-0084's `lane` filter, and DEC-0068's size example ("1 mission, light lane") lose the lane. The factory prototype (DEC-0082) shows this: no lane filter, no lane pill or label, sizes and appetites counted in missions.
- `.minifactory/checks.toml` gains the repeated concurrency check. The workflow file follows from it (DEC-0078).
- `.claude/skills/review-mission/SKILL.md` is rewritten around the checklist above, `references/full-lane.md` is removed, `write-mission` loses its lane rules, `crates/minifactory-cli/instructions/reviewer.md` and `author.md` follow, and `work/FLOW.md` loses its two-lane table. This is the next version of the instructions set (DEC-0011), not part of this decision's text.
- The measure of the reviewer becomes the one of `06-review-and-fix.md` section 2.6: rounds and minutes per mission, blocks a human overturned or accepted as is, and defects that escaped to the checks or to a later mission.
- A defect only execution shows, and that no check covers, now goes unseen by the review. The answer is a check, not a reviewer that runs code.
