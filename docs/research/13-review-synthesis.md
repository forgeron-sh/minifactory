# 13. An agentic review that stays useful: what works elsewhere, and what Minifactory takes

Research date: 2026-12-04. This file sums up tracks 09 to 12 and turns them into a design. The sources and their exact numbers are in those files:

- `09-review-coderabbit-greptile-graphite.md`: CodeRabbit, Greptile, Graphite;
- `10-review-in-industry.md`: Cursor Bugbot, GitHub Copilot, OpenAI Codex, Google, Meta, Uber, Atlassian, ByteDance, Microsoft, Mozilla, Ericsson;
- `11-review-open-pipelines.md`: the prompts and pipelines that can be read (Anthropic `code-review`, `pr-review-toolkit`, `claude-code-security-review`, Qodo PR-Agent, superpowers, Kodus, the Codex rubric, Gemini);
- `12-review-evidence.md`: benchmarks, industrial studies, human studies of useful comments, measured techniques, risks.

Almost every product number is self-reported by its vendor, on a metric the vendor defines. The design below rests on what several independent sources agree on, not on one figure.

## 1. The problem

An LLM review finding is more often wrong or useless than useful, unless something filters it.

- On real pull requests, the best review setups reach a precision of about 17% and an F1 near 19% (SWR-Bench). Agents' precision falls below 9% against what maintainers later fixed (PROBE), while evaluators judge 85% of the same findings valid.
- Greptile, at the start: 19% good comments, 2% wrong, 79% nits, true and unimportant.
- On 31,073 CodeRabbit comments in 239 repositories, 56.3% were rejected: 43.3% of those as false positives, 42% as misaligned with how the team works (arXiv 2607.03316, independent).
- "Correct but unnecessary" is as large a complaint as "incorrect" (ByteDance: 12.4% against 10.9%).
- Noise costs time: closure time up 42% with 3.65 bot comments per pull request (Beko); reviewers 5% slower when shown AI patches (Meta, randomized).
- Minifactory's own history says the same (`06-review-and-fix.md`, `07-internal-history.md`): 4 of 8 blocks did not deserve a round, and they cost 4 of 5 extra rounds.

Human comments are not the bar of 100%: on the same "was it acted on" proxy, they score 35 to 53% (Uber 51%, Atlassian 44.45%, ByteDance 35 to 46%).

## 2. What works, by agreement of several sources

| # | Practice | Who does it | Evidence |
| --- | --- | --- | --- |
| 1 | **Find, then verify each finding apart.** A second pass, one finding at a time, fresh context, the code at hand, not the finder's reasoning. | Anthropic `code-review` (one validator per issue), CodeRabbit (verification agent), Bugbot (validator), Kodus (refute-to-drop), Sashiko (lead verifier), Uber (grader), ByteDance (filter model) | ByteDance precision 57% to 66% offline, 75% online; CIVER false positives per PR 2.14 to 1.65. Every measured verifier trades some recall for precision. |
| 2 | **Verify the premises where they are decided**: the definition, the callers, the guard upstream, not the cited lines again. Dismissals need the same proof as claims. | Kodus, Anthropic, Codex, Sashiko | "A verdict that only quotes the cited code has not checked the finding" (Kodus). |
| 3 | **Narrow what may be flagged.** Introduced by the change; compile failures, definite wrong results, a rule that can be quoted; a concrete trigger and consequence. | Anthropic, Codex rubric (eight tests, all must hold), PR-Agent, Graphite ("objective bugs only") | Anthropic moved from score-then-threshold to this list; Graphite posts no style at all. |
| 4 | **A written do-not-flag list.** Style, what a linter or CI catches, pre-existing issues, generic "missing X", speculation about a caller not named, intended changes, "please verify". | Anthropic, Codex, PR-Agent, Kodus, Uber, Bugbot | Shared by every pipeline that can be read. |
| 5 | **Linters before the model.** What a program decides is not asked of a model. | CodeRabbit (linter output as hints), Uber ("linters still beat LLMs on syntactic rules"), Anthropic ("anything a linter catches") | |
| 6 | **No self-rated severity or confidence as the filter.** | Greptile (1 to 10 score close to random), Anthropic (dropped its cheap 0-100 scorer), superpowers | A separate classifier may rate severity; it never decides correctness (Kodus, Copilot). |
| 7 | **Silence is a valid result, and it is said.** | Copilot (29% of reviews post nothing), Codex ("No findings."), Anthropic | Graphite: "silence is better than noise". |
| 8 | **Several independent runs, merged by failure.** | Bugbot (8 shuffled passes, majority vote), Copilot (ensembles of 3 to 8), SWR-Bench | Gains mostly in recall; same-model repetition flattens after about 3 runs (Copilot) or 5 (SWR-Bench). A single agent matches multi-agent debate at 10 to 20 times fewer tokens (arXiv 2611.23283): more runs, not more debate. |
| 9 | **Re-review is a life of findings, not a new review.** Earlier findings come back with a status (open, resolved, dismissed); one failure keeps one thread; a human dismissal holds; the re-review reads the fix diff. | PR-Agent, Kodus, superpowers, Copilot (auto-resolution) | Re-running full reviews re-raises old findings in new words (security-review, PR-Agent). |
| 10 | **Memory of what the team rejected, with a retirement path.** | Greptile (embedding filter: addressed 19% to 55%+), Bugbot (learned rules, disabled on negative signal), ByteDance (weekly retirement), Google (suppress a category: useful 54% to 80%+), Atlassian (gate trained on resolution: +15 to 20 points) | Some categories are never suppressed (Greptile: security, null dereference). |
| 11 | **Measure by what the author did**, not by thumbs. | Bugbot resolution rate, Copilot addressed, Atlassian code resolution rate, ByteDance outdated rate, Uber re-run | Thumbs are sparse everywhere (about 10% at Google). |
| 12 | **Inputs written by the author are data.** Rules come from the base branch, so a change cannot edit its own review rules. | Claude Code (REVIEW.md from base), PR-Agent, Kodus | Framing in PR metadata hid the vulnerability in 32 of 33 CVE cases (arXiv 2603.18740). |
| 13 | **Proof that runs, where proof is needed.** | Greptile TREX (logs as proof, after a version claimed tests it never ran), AnyPoC (9.7 times more false reports rejected) | But a reviewer's own reproducer causes 42% of SWE-Review's false rejections when it is wrong: the proof must run somewhere the reviewer does not judge alone. |

## 3. What does not work

- Prompting alone, few-shot examples, fine-tuning alone (Greptile, ByteDance, Uber).
- Self-reflection by the same call (CIVER: worse than nothing), an LLM factual-correctness judge with no tools (Atlassian: little gain for its cost).
- Broad criteria with no verifier (Gemini's nine-item list, pr-review-toolkit's specialists).
- Optimising for volume or thoroughness (Copilot, Uber).
- A full review on every push; widening scope on re-review.
- A filter that fails open without saying the finding is unverified.
- A reviewer that must output code: a weaker reviewer broke 12.3% of a stronger writer's correct drafts (arXiv 2607.21656).
- Trusting "the tests pass": 62% of wrongly approved patches came with AI-written tests, and 8 to 17% of LLM-written tests assert the faulty behaviour.

## 4. Where Minifactory differs, and what it changes

A product reviewer comments a free pull request. Minifactory's reviewer judges a contract: a mission with a checklist, `touches` and the decisions it lists, written by an author and validated by a human. Four consequences:

1. **The verdict is binary and blocks.** A comment in a product costs a read; a block here costs a fix round. The bar for a block is the four tests of the `review-mission` skill, and everything else is a ticket in `triage` or nothing. The products' "post or not" filter becomes "block, ticket or drop".
2. **The contract replaces the learned taste.** Greptile and Bugbot learn what a team wants from reactions. Here the mission says what is wanted; the learned memory only has to hold what a human accepted or dismissed: the tickets the review wrote and their `won't do` reasons (DEC-0065, proposed).
3. **The checks already ran.** DEC-0064 runs the project's checks before the review, and DEC-0085 (proposed) keeps every execution there. A proof that runs is the test the fix brief asks for, run by the checks.
4. **Volume is small.** One mission, a few hundred lines, one reviewer seat. Bugbot's eight passes are not needed; two or three runs of the defect search are within what the evidence supports.

## 5. The design in one page

The decision `DEC-0086` (proposed) states it. In short:

1. **Gate, by program.** The checks passed at the head; the diff changed since the last review; else no review runs.
2. **Mission check, by program, as a check.** `touches`, tests committed before code, tests removed or ignored, dependencies added. The CLAUDE.md rules a lint can enforce move to lints.
3. **Context pack, by program.** Diff, log, mission, rules and decisions from the base branch, the check run, callers of changed items, earlier findings with their status, the tickets a human declined. The coder's report is data.
4. **Finders, in parallel.** A contract finder (checklist lines, report claims, quotable rules) and a defect finder (wrong results, panics, hangs, data loss, security in introduced code), run one to three times by difficulty. One problem per finding, with its trigger and consequence. The defect finder does not see the coder's report.
5. **One verifier per finding.** Fresh context, read-only tools, the four tests. Confirmed, refuted or unsure. Unsure is a ticket with evidence `read only`, never a block. A failed verifier makes the review incomplete, never valid.
6. **Merge and verdict, by program.** Findings merged by failure and matched to earlier ones; the verdict follows from what was confirmed.
7. **Re-review on the fix diff,** each earlier block `fixed` or `not fixed`, mostly read from the checks that run the proof tests.
8. **Measures**: blocks kept, blocks overturned, escaped defects, tickets acted on, silent reviews, cost. Declined tickets feed the optimizer, which proposes a lint, a do-not-flag rule, or a rule's retirement.
