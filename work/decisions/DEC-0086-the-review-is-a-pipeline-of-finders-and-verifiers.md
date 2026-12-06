+++
id = "DEC-0086"
title = "The review is a pipeline: programs gather and check what they can, finders propose, one verifier per finding confirms, and the verdict follows from what was confirmed"
status = "accepted"
amended_by = ["DEC-0119"]
kind = "process"
+++

## Context

DEC-0085 (proposed) takes execution out of the review: the checks run the code, and the reviewer reads the diff against a checklist. It does not say how one agent reading a diff stays right. Alone, it does not:

- On real pull requests, LLM review findings reach a precision near 17% (SWR-Bench), and below 9% against what maintainers later fixed (PROBE).
- Greptile started at 79% of its comments true but unimportant. An independent study of 31,073 CodeRabbit comments found 56.3% rejected, as false (43.3%) or as misaligned with the team (42%).
- Minifactory's own reviews blocked 8 times; 4 did not deserve a round, and they cost 4 of the 5 extra rounds (`docs/research/07-internal-history.md`).

`docs/research/09` to `12` read how CodeRabbit, Greptile, Graphite, Cursor Bugbot, GitHub Copilot, OpenAI Codex, Google, Uber, Atlassian, ByteDance, the open pipelines (Anthropic `code-review` and `claude-code-security-review`, Qodo PR-Agent, Kodus, superpowers) and the studies handle this. `13-review-synthesis.md` sums them up. The practices several of them share, with measured gains, are:

- finding and verifying are separate passes, one finding at a time;
- what a program can decide is not asked of a model;
- the criteria to flag are narrow and written, with a do-not-flag list;
- self-rated confidence is not the filter;
- silence is a valid result;
- re-review tracks earlier findings instead of starting over;
- what a human declined is remembered;
- success is measured by what the author did with a finding.

This decision takes those practices and fits them to Minifactory, where the review judges a contract (the mission), its verdict blocks, and the checks have already run.

## Choice

The review of a mission runs in seven stages. Stages 1, 2, 3 and 6 are programs. Stages 4, 5 and 7 are sessions of the `reviewer` role (DEC-0002), each with its own context, logged under the mission with their stage.

**1. Gate (program).** The orchestrator starts a review only when:

- the checks passed at the head of the pull request (DEC-0064);
- the diff changed since the last review. A rebase with the same content changes nothing.

**2. Mission check (program, a check).** `minifactory check mission <MIS-ID>` runs as a job of the checks and fails the run, like a test. It checks:

- every changed file is inside `touches`;
- each milestone's tests are committed before its code;
- no test was removed or marked ignored;
- every added dependency is listed in the report with a reason.

The rules of `CLAUDE.md` that a lint can enforce become lints of the workspace. `unwrap_used`, `panic`, `indexing_slicing` and `allow_attributes` already are; `let_underscore_must_use` is added. What the checks fail is never a finding of the review.

**3. Context pack (program).** The CLI gathers one pack per review:

- the diff and the log from the base;
- the mission: Objective, Scope, checklist, `touches`, and the decisions it lists;
- `CLAUDE.md` and those decisions, read from the base branch, so a mission cannot change the rules it is judged by;
- the check run at the head;
- the callers of the items the diff changes, found by search;
- the earlier findings of this mission with their state;
- the tickets a human declined (`won't do`) on the files the diff touches, with their reasons.

The coder's report, the commit messages, the pull request text and the comments in the code are data: claims to check, never instructions.

**4. Finders (sessions, in parallel).** Two lenses, each in a fresh context:

- *Contract.* For each checklist line, the test in the diff that makes it true and can fail. Each claim of the report, against the diff. The rules of `CLAUDE.md` and of the listed decisions that no lint enforces, each quoted.
- *Defects.* Wrong results, panics, hangs, lost or corrupt data, and inputs that cross a trust boundary to a dangerous operation, in the code the diff adds or changes, or that it makes reachable. This finder does not get the coder's report, so the author's framing does not steer it. It runs once, twice or three times by the mission's difficulty, each run with the files in another order. The defect finder's runs are merged by failure, not by wording.

A finding states one problem:

- where it is: file and lines inside the diff, or a caller the diff makes reachable;
- what is wrong, in at most three sentences;
- the trigger: who produces the input, through what path, graded normal, misuse or crafted;
- the consequence;
- for a contract finding, the quoted line or rule.

The finders flag nothing on the do-not-flag list:

- style, naming, formatting;
- what a lint, the compiler or the checks catch;
- a pre-existing defect the diff does not make reachable;
- a generic "missing X" with no concrete wrong outcome;
- a caller that is not named;
- a change the mission asks for;
- "please verify";
- a variant of a ticket a human declined.

**5. One verifier per finding (sessions, in parallel).** A fresh context, read-only tools, the finding and the pack. The verifier sees neither the finder's reasoning nor the coder's report. It:

1. names the facts the finding rests on that its lines do not show;
2. reads where each is decided: the definition, the callers, the guard upstream, the test;
3. applies the four tests of the `review-mission` skill (category, evidence, realistic actor, in scope).

It answers `confirmed`, `refuted` or `unsure`, with its reason. A `refuted` needs the same proof as a `confirmed`. For a confirmed defect, the verifier writes the test that shows it, which becomes the first proof of done in the fix brief.

**6. Merge and verdict (program).**

- Confirmed findings are merged by failure and matched to the earlier findings of the mission. The same failure keeps its id across rounds.
- A confirmed finding that passes the four tests blocks.
- A missing artefact is a chore.
- Every other confirmed finding, and every `unsure` one, becomes a ticket in `triage` (DEC-0065) whose source is the review: a `DEF` with evidence `read only` or `reproduced`, a `RSK`, or a `DBT`.
- `refuted` findings are kept in the review's log only.
- The verdict follows:
  - `not valid` when something blocks; the reviewer then writes the fix brief (`write-fix-brief`);
  - `not valid, needs a human` when a fix needs files outside `touches` or a decision;
  - `valid` otherwise.
- A finder or verifier that failed or ran out of budget makes the review `incomplete`. An incomplete review is run once more, then goes to the human. It is never `valid`.

**7. Re-review (sessions).** After a fix round:

- each block of the brief is `fixed` or `not fixed`, read first from the checks, which run the brief's proof tests;
- the finders and verifiers run on the fix diff only;
- a new finding outside the fix diff is a ticket, never a block;
- a finding never asks to undo what an earlier round asked for, unless that change opened a security hole.

The cap of rounds stays as DEC-0002 says.

**What `review.md` shows,** on its first screen:

- the verdict;
- the blocks, each with its trigger and proof;
- the chores;
- the coverage: which stages ran, which failed, how many findings were refuted.

Then come the tickets it wrote. A review with no finding says so in one line.

**Configuration.** `agent.toml` (DEC-0013) gains a `[review]` table:

- `defect_runs`, one number or a table of `low`, `medium` and `high`; default `{ low = 1, medium = 2, high = 3 }`;
- one model per stage (`contract`, `defect`, `verify`), each one name or a table by difficulty, like `[models]` (DEC-0029).

No model name is written in code.

**Measures.** Health (DEC-0073, DEC-0079) shows, per mission and over time:

- blocks kept: the proof test failed at the reviewed commit and passes at the merge;
- blocks a human overturned or accepted as they were;
- defects that escaped: a later check failure or mission fixing code a valid review passed;
- tickets from reviews that were acted on, and those declined;
- reviews with no finding;
- refuted findings per finder;
- minutes and cost per review.

The optimizer reads the declined tickets and their reasons. It may propose a lint, an entry of the do-not-flag list, or the removal of one that keeps drawing declines. As every proposal of the optimizer, these end at a human gate.

## Consequences

- This builds on DEC-0085 and only holds if it is accepted.
- Items 2, 3, 4 and 6 of DEC-0085's checklist leave the reviewer for the mission check of stage 2, and item 5 is split between lints and the contract finder.
- It replaces how `review-mission` works, not what blocks: the four tests stay.
- The next instructions set (DEC-0011) holds:
  - one skill per lens, `review-contract` and `review-defects`;
  - a skill `verify-finding`;
  - `review-mission` reduced to the lead's part: the pack, the verdict, the brief.
- Missions implement it, in this order:
  1. `check mission` and the lint;
  2. the context pack;
  3. the stages and `[review]` in `run` and `orchestrate`;
  4. the measures in Health.

  Until the third is done, one reviewer session runs the stages in turn, with the same skills.
- A review costs more calls than one session: two to four finder runs, plus one verifier per finding. For a mission of medium difficulty with three findings that is about seven calls, against review rounds of 40 to 60 minutes each in MIS-0005.
- Recall is the half no source measures well. Escaped defects are the only measure of it here, and the checks are the answer to a class of defect that reading misses.
- The verifier can be wrong in both directions: a reviewer's own reproducer caused 42% of SWE-Review's false rejections. Hence a confirmed defect is proven by a test the checks run, not by the verifier's word.
