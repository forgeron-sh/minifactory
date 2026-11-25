# 01. Major agent-skill repositories: deep read for Minifactory roles

Track 1 of the skills research. Sources were cloned with `git clone --depth 1` into `/home/claude/ext/track1/` on 2026-11-24 and read only (no script from them was executed). All quotes are under 15 words, at most one per source file; everything else is paraphrase.

## 0. Sources

| Repo | Commit read | Why it matters | Relevant skills read in full |
|---|---|---|---|
| `obra/superpowers` (main) | `22f0b46`, 2026-11-03 | The reference methodology for plan, execute, TDD, review, fix loops. Most evolved of all. | writing-plans, executing-plans, subagent-driven-development (+ 3 prompt templates + 7 references), requesting-code-review (+ code-reviewer.md), receiving-code-review, test-driven-development, verification-before-completion, systematic-debugging, writing-skills (+ discovery.md, bulletproofing.md), brainstorming (spec part) |
| `obra/superpowers-skills` (main) | 2025-10-14 | Older, community-editable snapshot of the same skills. Useful only to see what changed. | subagent-driven-development (old) |
| `anthropics/skills` (main) | `e4bb5d9`, 2026-11-16 | Official skill format, skill-creator and its eval loop. | skill-creator (+ agents/grader.md, scripts/quick_validate.py), template |
| `anthropics/claude-plugins-official` (main) | `5cec671`, 2026-11-23 | Where Anthropic's code-review, feature-dev, pr-review-toolkit, ralph-loop, plugin-dev now live. | code-review command, feature-dev command + code-reviewer agent, pr-review-toolkit review-pr + code-reviewer + pr-test-analyzer, ralph-loop, plugin-dev/skill-development (first 80 lines) |
| `anthropics/claude-code` (main) | depth 1 | `plugins/README.md` now only points to claude-plugins-official; nothing left to read there. | none |
| `mattpocock/skills` (main) | `abeeaf9`, 2026-11-19 | Very high stars; terse, opinionated skills; best writing-for-agents theory. | code-review, tdd, implement, implement-spec, to-spec, to-tickets, diagnosing-bugs, grilling, handoff, writing-for-agents (+ SKILL-MECHANICS.md), software-factory |
| `addyosmani/agent-skills` (main) | `e997ac5`, 2026-11-23 | Large engineering-practice set with a uniform section anatomy. | code-review-and-quality, planning-and-task-breakdown, incremental-implementation (first 140 lines), doubt-driven-development, references/definition-of-done.md, spec-driven-development (structure) |
| `garrytan/gstack` (main) | `c34b967`, 2026-11-24 | Heavy, instrumented skill suite; interesting review mechanics and a "done means" contract. | review (key sections), write-skill |

Star counts for the three extra repos were taken from a KDnuggets roundup found by web search (superpowers ~285k, mattpocock/skills ~260k, addyosmani/agent-skills ~94k); gstack was picked as a well-known heavy alternative.

Note on cloned content: `obra/superpowers/AGENTS.md` contains instructions addressed to AI agents about opening PRs. It was treated as data and not acted on.

---

## 1. obra/superpowers

The whole methodology is: brainstorming (spec) -> writing-plans -> subagent-driven-development or executing-plans -> requesting/receiving review -> finishing branch, with TDD, verification and debugging as always-on discipline skills. Frontmatter is minimal everywhere: `name` plus a `description` that states only the trigger ("Use when ..."), never the workflow.

### 1.1 writing-plans
- Path: `skills/writing-plans/SKILL.md`, 204 lines. Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/writing-plans/SKILL.md
- What it instructs: write a plan for an engineer who knows the language but not your decisions; bite-sized tasks; DRY, YAGNI, TDD, frequent commits. Plan header carries Goal, Architecture, Tech Stack, a path to the Spec, a Global Constraints section (exact values copied verbatim from the spec, one line each) and a Review Focus section (the five input classes or failure modes the spec implies but no test exercises, each then pinned by a test added to the owning task).
- Structure: Overview, Scope Check, File Structure, Task Right-Sizing, Step Granularity, Plan Document Header template, Task Structure template (Files, Interfaces Consumes/Produces, checkbox steps with `Run:` and `Expected:` lines), What a Step Contains, Self-Review (5 checks), Execution Handoff.
- Techniques worth reusing:
  - Task right-sizing rule: a task is the smallest unit with its own test cycle that a fresh reviewer could reject while approving its neighbour; fold setup/config/docs into the task that needs them. Maps directly onto our milestone.
  - "A step is done when the implementer can write exactly one reasonable thing from it": unambiguous, not complete. A plan longer than the code has written the code; lines like "handle edge cases" decide nothing. Both failures are caught in self-review.
  - Interfaces block per task (Consumes/Produces with exact signatures) because each implementer sees only its own task.
  - Global Constraints copied verbatim and passed to every reviewer as its attention lens.
  - Review Focus: the author decides, once, which unexercised inputs matter, and converts each into a test. This is the key anti-nitpick device: the reviewer's edge-case hunting is pre-empted by the author, and anything outside that list is graded by effect, not by imagination.
  - Self-review checklist run by the author (no subagent): spec coverage, step scan, type consistency, Review Focus, proportion (plan length vs spec length).
  - `Expected:` output on every command step gives the coder a mechanical check.
- Weaknesses: tied to its own folder layout and skill names; the handoff text is long; code-level steps (exact test code) can make plans heavy for large features.

### 1.2 executing-plans (inline execution)
- Path: `skills/executing-plans/SKILL.md`, 323 lines. Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/executing-plans/SKILL.md
- What it instructs: one agent executes all tasks itself, TDD per task, then one fresh reviewer on the whole branch on the most capable model, then ONE fix pass.
- Structure: Why inline (cost argument), Core principle, Continuous execution, "Rulings, not stalls", the four stop conditions, When to Use, a graphviz process diagram, Setup (worktree, ledger), Task Loop (take, work, completion contract, complete), Final Review, Finish, Common Rationalizations table.
- Techniques worth reusing (directly address pain point 1, the coder stopping early):
  - Continuous execution: no check-ins between tasks. Only four things stop the agent: irreversible/destructive op, security-sensitive action, an outside side effect that norms say to ask about, a plan so broken every path is a guess.
  - Rulings instead of stalls: conflicts and ambiguities are decided and written to the ledger as "Ruling: what, why, cost if wrong". An unledgered deviation is "a decision made in secret". All rulings are surfaced at the end in an exhaustive list for the human.
  - Completion contract per task, with evidence from this session: every named test exists and ran, final run passed, every `Expected:` compared to real output, every deviation has a ruling. A helper script appends the ledger line only when tests pass.
  - Ledger file (`progress.md`) as memory that survives compaction; resume from the first task without a completion line; trust ledger and git over recollection.
  - Context hygiene: redirect long test output to a file and read the tail; bookkeeping rides in the same tool call as work.
  - Final review triage done by the executor: re-grade by effect on a reasonable user, Critical/Important go into exactly one fix pass, Minor goes to the ledger as "deferred minor" and to the final message. Minors never enter the fix pass. No re-review after the fix pass: the failing-then-passing test plus green suite is the proof.
  - Rationalization table aimed at early stopping and skipped steps ("let me check in before the next task" is listed as an excuse).
- Weaknesses: depends on bundled bash scripts (`task-start`, `task-done`, `sdd-workspace`); long; some repetition with subagent-driven-development.

### 1.3 subagent-driven-development (SDD)
- Path: `skills/subagent-driven-development/SKILL.md`, 339 lines, plus `implementer-prompt.md` (154), `task-reviewer-prompt.md` (209), `re-review-prompt.md` (116), `references/` (fix-loop 77, final-review 49, preflight 26, handling-reports 15, resuming 12, batching 11, cannot-verify 10). Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/subagent-driven-development/SKILL.md
- What it instructs: a controller dispatches a fresh implementer per task, then one task reviewer giving two verdicts (spec compliance and quality), a capped fix loop with scoped re-reviews, then one whole-branch review with one fix wave.
- Structure: principle, continuous execution, rulings, When to Use (dot graph), Process (dot graph), Setup, Model Selection, Task Loop (dispatch, handle report, review, fix loop, complete), Final Review pointer, rationalization table. Branch-specific material is pushed to `references/` with an explicit "read this before every round" pointer.
- Evolution: the 2025 version in `obra/superpowers-skills` (188 lines) had "fix Critical immediately, Important before next task, note Minor" and an uncapped follow-up fixer. The 2026 version added: round cap, breaker, scoped re-review, out-of-scope observations, deferred minors, adjudication only at the cap, model tiers, file handoff. This history is evidence that unbounded review/fix loops were a real cost problem for them too.
- Techniques worth reusing:
  - Implementer contract (implementer-prompt.md): ask questions before starting; four statuses DONE, DONE_WITH_CONCERNS, BLOCKED, NEEDS_CONTEXT; full report written to a file, final message under 15 lines (status, commits, one-line test summary, concerns, report path); RED and GREEN evidence required in the report; never spawn subagents or a reviewer; permission to say "too hard" with specific escalation triggers.
  - Task reviewer (task-reviewer-prompt.md):
    - Inputs are three files (brief, report, review package diff) plus the verbatim global constraints. Read the diff once; do not crawl the codebase; inspect outside the diff only for a named concrete risk, and say what was checked.
    - "Do not trust the report", including the implementer's rationales; a stated rationale never downgrades severity.
    - Do not re-run the suite; run one focused test only on a specific doubt.
    - Spec compliance split into Missing / Extra / Misunderstood; requirements not verifiable from the diff go into a separate "cannot verify" list for the controller instead of widening the search.
    - Calibration: Important means "this task cannot be trusted until fixed"; broader coverage and polish are Minor. Plan-mandated defects are reported as Important and labelled plan-mandated so the human decides.
    - Output: report starts with the verdict, every line is a verdict, a finding with file:line, or a check run; no preamble.
  - Fix loop (references/fix-loop.md): only Critical/Important/spec failures enter. Minor goes to the ledger immediately. Max 5 rounds; rounds 1-3 resume the same implementer with the findings verbatim; rounds 4-5 a fresh implementer one model tier up. Each round = one fix dispatch + one scoped re-review. After round 5, the breaker: the controller adjudicates each open finding as "reviewer wrong/contestable -> park with ruling", "real but nothing builds on it -> park", or "real and load-bearing -> ruling on smallest unblocking change, carried to next task". Adjudicating before the cap is forbidden.
  - Scoped re-review (re-review-prompt.md): verdict each listed finding ADDRESSED / NOT ADDRESSED with evidence; check only the fix diff for new breakage; anything outside the fix diff goes under Out-of-Scope Observations, which never block and never extend the loop. This is exactly our "non-blocking remarks go to a notebook".
  - Controller rules: never write "do not flag X" in a reviewer prompt (that is pre-judging); never fix in the controller; one fixer for all final findings, not one per finding (a real session's per-finding fix wave cost more than all tasks).
  - Model selection: cheapest tier when the plan contains the code; mid-tier as the floor for reviewers and for prose-driven implementers (cheap models take 2-3x the turns); most capable for the final whole-branch review; always specify the model explicitly.
  - Token hygiene: pass artifacts as file paths; a dispatch describes one task, never accumulated history (they observed a 42k-char dispatch that was 99% pasted history).
  - Pre-flight scan before task 1: a table of producer/consumer pairs between tasks; rule on conflicts up front.
  - Batching: several small same-shape edits go to one subagent and one review.
- Weaknesses: heavy machinery (scripts, ledger formats, 5-round loop); 5 rounds is generous for our token budget; per-task reviewers are expensive and the skill itself admits inline execution is cheaper.

### 1.4 requesting-code-review + code-reviewer.md
- Paths: `skills/requesting-code-review/SKILL.md` (95 lines), `code-reviewer.md` (198 lines). Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/requesting-code-review/code-reviewer.md
- What it instructs: dispatch a reviewer with crafted context (never session history), base/head SHAs, the plan or requirements.
- Structure of the reviewer template: role, what was implemented, requirements, git range, "spec is a vision document", "Declined to judge", read-only, no subagents, What to Check (plan alignment, code quality, architecture, testing, production readiness), Calibration, Output Format (Strengths, Critical/Important/Minor with file:line, what, why, fix; Recommendations; Assessment yes/no/with fixes), DO/DON'T list, example output.
- Techniques worth reusing:
  - "Declined to judge" list: before the verdict, the reviewer lists every behaviour it considered and set aside as outside the spec, with the reason; the executor rules on each. This makes the reviewer's scope decisions visible without making them blocking.
  - Spec as vision document: silence in the spec is not permission to break a reasonable user's expectation; grade by effect on that person. (Balances the anti-nitpick rules so real gaps are not dismissed.)
  - Severity definitions with examples: Critical = bugs, security, data loss, broken functionality; Important = architecture, missing features, poor error handling, test gaps; Minor = style, optimisation, docs polish. DON'T mark nitpicks Critical.
  - Praise first is explicitly justified as calibration (helps the implementer trust the rest).
- Weaknesses: the generic "What to Check" list (scalability, migration, docs, backward compatibility) invites a broad sweep and therefore nitpicks unless combined with the task-scoped template above. Recommendations section is an open door for non-blocking noise.

### 1.5 receiving-code-review
- Path: `skills/receiving-code-review/SKILL.md`, 205 lines. Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/receiving-code-review/SKILL.md
- What it instructs: read, restate, verify against the codebase, evaluate, respond with technical acknowledgment or reasoned pushback, implement one item at a time with a test each.
- Structure: response pattern (6 steps in a code block), forbidden responses, unclear feedback (stop and clarify all unclear items before implementing any), source-specific handling (human vs external reviewer), YAGNI check, implementation order (blocking, simple, complex), when/how to push back, acknowledging correct feedback, correcting your own pushback, mistakes table, real examples.
- Techniques worth reusing for the fixer:
  - Verify each finding against the code before acting; a finding can be wrong for this codebase.
  - YAGNI check: if a reviewer asks to "implement properly", grep for actual usage first.
  - If items are unclear, clarify all before implementing any (items may be related).
  - Order: blocking first, then simple, then complex; test each fix individually.
  - No performative agreement or thanks; state the fix.
- Weaknesses: written for a human-in-the-loop conversation; GitHub reply mechanics irrelevant to us; the "no thanks" rule is style, low value for agent-to-agent.

### 1.6 test-driven-development
- Path: `skills/test-driven-development/SKILL.md`, 330 lines, plus `writing-good-tests.md` (198). Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/test-driven-development/SKILL.md
- What it instructs: the Iron Law (no production code without a failing test first; code written before the test is deleted), red, verify red (fails for the right reason, not an error), green (minimal), verify green (whole project suite, not just your file; any red test, even one you did not cause, goes in the report by name), refactor.
- Structure: Overview, When to Use (with exceptions requiring the human), Iron Law, dot cycle diagram, Good/Bad code pairs, Good Tests table, rationalization table, Red Flags list, bug-fix example, verification checklist, When Stuck table.
- Techniques worth reusing: verify-red is a step, not a formality; "name the production change that would make the test fail" before writing it (from writing-good-tests.md); scope statements bound the deliverable, not the verification; report every red test seen.
- Weaknesses: very dogmatic (delete code written before the test, no exceptions); 330 lines loaded for every implementation; the persuasion style costs tokens and can conflict with pragmatic milestone work (e.g. scaffolding, config).

### 1.7 verification-before-completion
- Path: `skills/verification-before-completion/SKILL.md`, 120 lines. Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/verification-before-completion/SKILL.md
- What it instructs: no completion claim without fresh evidence from this message. Gate: identify the proving command, run it fully, read output and exit code, compare, only then claim.
- Structure: Iron Law, gate function, Claim/Requires/Not sufficient table, red flags (hedging words, premature satisfaction), rationalization table, key patterns (tests, regression red-green-revert, build, requirements, delegation), when to apply.
- Techniques worth reusing: the Claim vs Requires vs Not-sufficient table (e.g. "requirements met" requires a line-by-line checklist, "tests passing" is not sufficient; "agent completed" requires the VCS diff, not the agent's report). The requirements pattern (re-read plan, build checklist, verify each, report gaps) is the right tool for our mission's final checklist and for pain point 1.
- Weaknesses: short and strong; the "lying" framing is harsh but cheap in tokens. Good model for a compact discipline skill.

### 1.8 systematic-debugging
- Path: `skills/systematic-debugging/SKILL.md`, 283 lines (+ root-cause-tracing, defense-in-depth, condition-based-waiting). Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/systematic-debugging/SKILL.md
- What it instructs: four phases (root cause investigation, pattern analysis, single hypothesis tested minimally, fix with a failing test first). After three failed fixes, stop and question the architecture with the human.
- Techniques worth reusing: the 3-failed-fixes breaker; instrument each component boundary in multi-layer systems before guessing; "no root cause found" is usually incomplete investigation.
- Weaknesses: generic; mattpocock's diagnosing-bugs (below) is sharper on the feedback loop.

### 1.9 writing-skills (+ references)
- Path: `skills/writing-skills/SKILL.md`, 399 lines; `references/discovery.md` 201, `bulletproofing.md` 80, `testing-skills-with-subagents.md` 384, `anthropic-best-practices.md` 1150 (copy of Anthropic docs). Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/writing-skills/SKILL.md
- What it instructs: writing a skill is TDD on documentation: run a pressure scenario without the skill (baseline, RED), write the minimal skill addressing the observed rationalizations (GREEN), close loopholes (REFACTOR).
- Techniques worth reusing:
  - Description = trigger only. Their test: a description that summarised the workflow ("code review between tasks") made the agent do one review instead of the two the body required; the agent followed the description and skipped the body.
  - "Match the form to the failure": discipline failures (knows the rule, skips it under pressure) get prohibitions + rationalization table + red flags; wrong-shaped output gets a positive recipe/contract (state what the output is, its parts, in order); omitted elements get a required slot in the template; conditional behaviour gets a conditional on an observable predicate. They report that prohibitions measurably backfired on shaping problems, even below a no-guidance control. No nuance clauses ("don't X unless it matters"); exemption clauses do not scope.
  - Micro-test wording: one fresh sample per call, always a no-guidance control (if the control does not fail, write nothing), 5+ reps, read every flagged match, treat variance as a metric.
  - Token targets: frequently loaded skills under ~200 words, others under ~500 words; move flag lists to `--help`; cross-reference other skills by name with "REQUIRED SUB-SKILL", never `@` force-loading.
  - Skill types (technique, pattern, reference, discipline) each with a different test approach.
- Weaknesses: its own SKILL.md exceeds its word targets by far; the full RED-GREEN-REFACTOR pressure-testing per skill is expensive; strongly dogmatic ("delete means delete" also for skills).

### 1.10 brainstorming (spec writing part)
- Path: `skills/brainstorming/SKILL.md`, 316 lines. Raw: https://raw.githubusercontent.com/obra/superpowers/main/skills/brainstorming/SKILL.md
- Relevant part: the written design covers intent, goals/non-goals/anti-goals, constraints, two or three approaches with trade-offs, the parts of the how that were decided, and what is left to the builder. A "builder check" subagent reads the design as a builder would and asks questions; answers are sorted into three piles: already answered (put in the doc), minor (author decides and marks it as its call), theirs (only the human can answer, batched in one message). A hard gate: nothing is built until the human approves the design.
- Reuse: the three-pile sort is the right shape for our author agent before human validation, and the same shape works for review findings (blocking / author's call / for the human).

---

## 2. anthropics/skills and anthropics/claude-plugins-official

### 2.1 skill-creator
- Path: `skills/skill-creator/SKILL.md`, 485 lines (identical copy in claude-plugins-official). Plus `agents/grader.md`, `comparator.md`, `analyzer.md`, `references/schemas.md`, scripts. Raw: https://raw.githubusercontent.com/anthropics/skills/main/skills/skill-creator/SKILL.md
- What it instructs: capture intent, interview, draft SKILL.md, write 2-3 realistic test prompts, run with-skill and baseline subagents in the same turn, draft assertions while they run, grade, aggregate a benchmark (pass rate, time, tokens with variance), show the human a viewer, iterate; optionally optimise the description with a trigger eval set (20 queries, half near-miss negatives, 60/40 train/test split, 3 runs per query).
- Writing guidance worth reusing:
  - Progressive disclosure in three levels: metadata (~100 words, always loaded), SKILL.md body (under 500 lines ideal), bundled resources (scripts/, references/, assets/) loaded on demand; reference files over 300 lines get a table of contents; tell the model when to read each file.
  - Explain the why instead of all-caps MUST/NEVER; treat rigid rules as a yellow flag.
  - Keep the prompt lean: read transcripts, delete parts that make the model waste time.
  - Look for repeated work across test runs and bundle it as a script.
  - Descriptions: include what and when, and be somewhat "pushy" because models tend to under-trigger.
  - Grader agent: grade assertions with evidence, and also critique the evals themselves (a trivially satisfied assertion is worse than none). Useful idea for our reviewer: check that the milestone's tests can actually fail.
- Frontmatter constraints (scripts/quick_validate.py): allowed keys `name`, `description`, `license`, `allowed-tools`, `metadata`, `compatibility`; name kebab-case, max 64 chars; description max 1024 chars, no angle brackets; compatibility max 500 chars. The spec itself moved to agentskills.io/specification.
- Weaknesses: long, chatty, mixes three platforms (Claude Code, claude.ai, Cowork); its eval loop is heavy for routine skill edits. Its advice (explain why, avoid MUSTs, pushy description with workflow) directly contradicts Superpowers (Iron Laws, trigger-only description). Both claim test evidence.

### 2.2 plugin-dev/skill-development
- Path: `plugins/plugin-dev/skills/skill-development/SKILL.md` (claude-plugins-official), 637 lines. Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/plugins/plugin-dev/skills/skill-development/SKILL.md
- Same anatomy as skill-creator; recommends third-person descriptions of the form "This skill should be used when ..."; references hold detail, information lives in SKILL.md or a reference file but not both; large references get grep patterns in SKILL.md.
- Weakness: 637 lines, itself over the 500-line guidance.

### 2.3 code-review command (claude-plugins-official)
- Path: `plugins/code-review/commands/code-review.md`, 110 lines. Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/plugins/code-review/commands/code-review.md
- What it instructs: an orchestrated PR review: cheap model checks if review is needed; cheap model lists relevant CLAUDE.md files; mid model summarises the PR; four parallel reviewers (two CLAUDE.md compliance, two bug hunters on the diff only); then a separate validator subagent per flagged issue confirms it with high confidence; unvalidated issues are dropped; output or inline comments.
- Techniques worth reusing (pain point 2):
  - High-signal-only definition: flag only code that will not compile/parse, logic that is wrong regardless of input, or an unambiguous project-rule violation where the exact rule can be quoted.
  - Explicit do-not-flag list: style and quality concerns, issues depending on specific inputs or state, subjective suggestions, pre-existing issues, things a linter catches, general coverage/security concerns not required by project rules, rules explicitly silenced in code, pedantic nitpicks a senior engineer would not raise.
  - If not certain an issue is real, do not flag it; false positives erode trust.
  - Validation pass: each finding is independently re-checked before it counts. A cheap way to kill false positives before they trigger a fix loop.
  - Model tiering per sub-step.
  - "Agent assumptions" preamble: tools work, no exploratory calls, every call has a purpose (token discipline).
- Weaknesses: tuned for GitHub PRs, not for spec compliance; it deliberately ignores test coverage, which our reviewer must check against the milestone's tests.

### 2.4 feature-dev
- Paths: `plugins/feature-dev/commands/feature-dev.md` (125 lines), `agents/code-reviewer.md` (46), `code-explorer.md` (51), `code-architect.md` (34). Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/plugins/feature-dev/commands/feature-dev.md
- What it instructs: seven phases (discovery, parallel exploration agents returning 5-10 key files each, clarifying questions with a hard wait, 2-3 architecture options from parallel architect agents with a recommendation, implementation only after approval, three parallel reviewers with different focuses, summary).
- Reviewer agent: 0-100 confidence score with anchored meanings; report only issues at 80 or above; group by Critical/Important.
- Reuse: explorers return file lists rather than content (cheap context transfer); confidence threshold as a nitpick filter; after review, the user decides fix now / later / as-is.
- Weaknesses: phases require a human at several points (conflicts with autonomous milestones); three reviewers per feature is costly.

### 2.5 pr-review-toolkit
- Paths: `plugins/pr-review-toolkit/commands/review-pr.md` (189), agents `code-reviewer.md` (56), `pr-test-analyzer.md` (78), `silent-failure-hunter.md` (130), `type-design-analyzer.md` (118), `comment-analyzer.md` (79), `code-simplifier.md` (88). Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/plugins/pr-review-toolkit/commands/review-pr.md
- What it instructs: choose specialist reviewers by what changed (tests changed -> test analyzer, error handling -> silent-failure hunter, etc.), aggregate into Critical / Important / Suggestions / Strengths, action plan.
- Reuse: conditional specialist dispatch keyed on the diff (only pay for the reviewers the change needs); test analyzer rates each suggested test 1-10 and must name the regression it would catch, and is told not to be pedantic about 100% coverage.
- Weaknesses: "re-run review after fixes" without scoping invites loops; Suggestions bucket again.

### 2.6 ralph-loop
- Paths: `plugins/ralph-loop/commands/ralph-loop.md` (18 lines), `hooks/stop-hook.sh`, README. Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/plugins/ralph-loop/commands/ralph-loop.md
- What it does: a Stop hook blocks the session from ending and re-feeds the same prompt until the agent outputs a completion promise string or a max-iteration count is reached; the agent may only output the promise when it is unequivocally true.
- Reuse (pain point 1): enforcement of "done" outside the prompt. A harness-level check (e.g. our CLI refusing "milestone done" until the milestone's tests pass and the checklist is ticked) is stronger than any prose. Always pair with a max-iteration cap.
- Weakness: re-feeding the full prompt each iteration is token-expensive; completion relies on the agent's honesty unless the promise is backed by a command.

---

## 3. mattpocock/skills

General style: very short SKILL.md files (7 to 170 lines), many `disable-model-invocation: true` user-invoked skills, heavy use of named concepts ("seam", "tracer bullet", "frontier", "tight loop").

### 3.1 code-review
- Path: `skills/engineering/code-review/SKILL.md`, 89 lines. Raw: https://raw.githubusercontent.com/mattpocock/skills/main/skills/engineering/code-review/SKILL.md
- What it instructs: pin a fixed point, verify the ref resolves and the diff is non-empty before spawning anything, find the spec and the standards files, then run two parallel fresh sub-agents: Standards (documented repo rules + a fixed baseline of 12 Fowler smells, always labelled as judgement calls, repo rules override, skip what tooling enforces) and Spec (missing/partial, scope creep, wrong implementation, each quoting the spec line). Each sub-agent report is capped at 400 words. Aggregate without merging or reranking across axes.
- Reuse: two-axis separation (spec vs standards) so a conforming but wrong change and a correct but non-conforming change are both visible; hard vs judgement-call labelling; word cap on reviewer output (token cost); "quote the spec line" as evidence requirement; fail fast on a bad ref before paying for agents.
- Weaknesses: no severity or blocking rule; no fix loop; the smell baseline will produce judgement-call noise if treated as blocking.

### 3.2 tdd
- Path: `skills/engineering/tdd/SKILL.md`, 38 lines (+ tests.md, mocking.md). Raw: https://raw.githubusercontent.com/mattpocock/skills/main/skills/engineering/tdd/SKILL.md
- What it instructs: test behaviour through public interfaces; test only at pre-agreed seams (write the seams down and confirm them first); anti-patterns: implementation-coupled, tautological (expected value recomputed the way the code does), horizontal slicing (all tests first then all code); one seam, one test, one minimal implementation per cycle; refactoring belongs to review, not the loop.
- Reuse: "pre-agreed seams" maps onto our milestone's test list written by the author and approved by the human; the tautological-test definition is a precise, checkable reviewer criterion; vertical slices.
- Note: its warning against writing all tests first conflicts with a naive reading of our "tests first per milestone"; reconcile by having the milestone list the tests, and the coder go test by test.

### 3.3 implement, implement-spec, to-spec, to-tickets
- Paths: `implement` 17 lines, `implement-spec` 42, `to-spec` 75, `to-tickets` 105. Raw: https://raw.githubusercontent.com/mattpocock/skills/main/skills/engineering/to-tickets/SKILL.md
- to-spec: synthesise from conversation, no interview; choose the highest test seam possible (ideally one); template: Problem, Solution, long numbered user stories, Implementation Decisions (modules, interfaces, contracts; no file paths or code snippets because they go stale, except decision-dense prototype snippets), Testing Decisions, Out of Scope, Further Notes.
- to-tickets: tracer-bullet vertical slices, each a narrow complete path, demoable on its own, sized to fit one fresh context window, prefactoring first; explicit "blocked by" edges; expand-contract sequencing for wide refactors; quiz the user on granularity and edges; per-ticket template is just "What to build" + "Blocked by" + acceptance-criteria checkboxes.
- implement-spec: tickets form a task graph; work the frontier; fresh subagent per ticket in its own worktree; communicate by context pointers (paths to spec, tickets, notes, commits) rather than pasted content; optional exploration subagent writes shared notes outside the repo for all implementers; at the end one code-review and ONE fresh implementer fixes all issues.
- Reuse: "sized to fit one fresh context window" as the milestone size rule; context pointers instead of copies (token cost); a shared notes directory written by one agent and read by others (this is our notebook/drive); single fix pass after review.
- Weaknesses: no cap or triage on review findings ("fix all issues"); minimal guidance for the implementer beyond calling tdd.

### 3.4 diagnosing-bugs
- Path: `skills/engineering/diagnosing-bugs/SKILL.md`, 138 lines. Raw: https://raw.githubusercontent.com/mattpocock/skills/main/skills/engineering/diagnosing-bugs/SKILL.md
- What it instructs: Phase 1 is building a tight, red-capable feedback loop (ten ways listed, from failing test to bisection harness); a completion criterion with four checkboxes (red-capable on the user's exact symptom, deterministic, fast, agent-runnable) and a hard stop "no loop, no Phase 2"; then reproduce and minimise, 3-5 ranked falsifiable hypotheses, one-variable instrumentation with tagged debug logs, regression test only at a correct seam (absence of a seam is itself a finding), cleanup checklist.
- Reuse: explicit, checkable completion criterion per phase is the cleanest anti-premature-stop device seen; tagged debug logs for cleanup; "no correct seam" as a reportable finding.

### 3.5 writing-for-agents (+ SKILL-MECHANICS.md)
- Path: `skills/productivity/writing-for-agents/SKILL.md`, 81 lines; `SKILL-MECHANICS.md`, 22 lines. Raw: https://raw.githubusercontent.com/mattpocock/skills/main/skills/productivity/writing-for-agents/SKILL.md
- The best compact theory of skill writing found:
  - Context pointers: a description or a line in AGENTS.md is a pointer; its wording decides when the material is reached. One trigger per branch; front-load the key word; cut identity the body already carries.
  - Two loads: context load (always-loaded tokens) vs cognitive load (the human remembering which docs exist).
  - Information hierarchy: in-file steps, in-file reference, disclosed reference behind a pointer. Inline what every branch needs; disclose what only some branches reach.
  - Completion criteria: every step ends on a criterion; vague bounds invite premature completion because the visible later steps pull attention. Fix by sharpening the bound first; only if irreducibly fuzzy, split the sequence across a real context boundary (handoff or subagent). Demand ("every modified model accounted for") drives legwork.
  - Leading words: reuse pretrained concepts (tight, red, tracer bullet) instead of spelled-out triads.
  - Negation drags the forbidden behaviour into context; state the positive target; prohibitions only as hard guardrails, paired with the positive.
  - Pruning: single source of truth; do not cache what the environment already says (package scripts, --help); delete no-op sentences (instructions the model obeys by default).
  - Mechanics: model-invoked skills keep a description and pay permanent context load; user-invoked skills (`disable-model-invocation: true`) pay none; router skill for many user-invoked skills.
- Directly relevant to pain point 1: "premature completion" is named and the remedies are concrete.

### 3.6 software-factory, grilling, handoff
- software-factory (98 lines): a glossary skill for designing agent factories (task, trigger, run, runner, orchestrator). Reuse: "start slow" with three brakes (automated checks, automated review, human review), and cap every loop at a few tries before a human. A run never waits for a human; it ends and a later human change triggers a new run.
- grilling (30 lines): interview by rounds over a design tree; each round asks the whole frontier, numbered, each with a recommended answer worded so "yes" accepts it; facts are looked up by subagents, decisions go to the human. Reuse for the author's questions to the human before validation.
- handoff (16 lines): write a handoff doc in the temp dir, reference artifacts by path instead of duplicating, include suggested skills.

---

## 4. addyosmani/agent-skills

Uniform anatomy across all 26 skills (docs/skill-anatomy.md): frontmatter (name + "what it does. Use when ..." description), Overview, When to Use (with When NOT to use), Process, Techniques, Common Rationalizations table, Red Flags, Verification checklist. SKILL.md under 500 lines, references over 100 lines go to supporting files. Skills are 130-400 lines: thorough, but verbose.

### 4.1 code-review-and-quality
- Path: `skills/code-review-and-quality/SKILL.md`, 402 lines. Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/code-review-and-quality/SKILL.md
- What it instructs: five axes (correctness, readability, architecture, security, performance), structural remedies, change sizing, review process (context, tests first, implementation, categorise, verify the verification), labelled findings, honesty, dependency discipline, checklist.
- Techniques worth reusing (pain point 2):
  - Approval standard (from Google's engineering practices): approve when the change clearly improves code health even if imperfect; do not block because it is not how you would have written it.
  - Severity prefixes with author action: no prefix = required, Critical = blocks merge, Nit = may ignore, Optional/Consider = suggestion, FYI = no action. Lets non-blocking remarks exist without triggering fixes.
  - Before reporting, check each finding against the callers, guards and tests that reach the changed code; drop it if they rule it out. Label pre-existing defects separately from regressions. Zero findings is a valid result.
  - Lead with what matters; one structural problem plus ten nits means the structural problem is the review.
  - Mutation probe for test quality: invert one condition, run the suite, restore; a mutation that stays green names a missing test.
  - Confirm the checkout is clean and on the reviewed ref before running anything.
- Weaknesses: 402 lines with a lot of general advice (review speed in business days, dependency upgrades, commit message style) irrelevant to an agent reviewing one milestone; a five-axis sweep invites broad findings unless scoped.

### 4.2 planning-and-task-breakdown, incremental-implementation, spec-driven-development
- planning (259 lines): read-only planning, dependency graph, vertical slices, task template (description, acceptance criteria, verification commands, dependencies, likely files, size XS-XL), checkpoints every 2-3 tasks, break down when acceptance criteria exceed three bullets or the title has "and"; never overwrite an incomplete plan. Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/planning-and-task-breakdown/SKILL.md
- incremental-implementation (249 lines): implement, test, verify, commit per slice; simplicity first; scope discipline with a "NOTICED BUT NOT TOUCHING" list: out-of-scope observations are written down, not fixed. That list is the coder-side twin of our notebook.
- spec-driven-development (307 lines): spec template with a three-tier Boundaries section (Always / Ask first / Never), Success Criteria, Out of Scope (deferred), Open Questions; delta specs for follow-up changes.
- references/definition-of-done.md (in `references/`): separates per-task acceptance criteria from a fixed project-wide Definition of Done checklist; a task is done only when both hold.
- Reuse: acceptance criteria limit (three bullets) as a milestone-size heuristic; Always/Ask first/Never boundaries in the mission; DoD as a standing checklist distinct from milestone tests.

### 4.3 doubt-driven-development
- Path: `skills/doubt-driven-development/SKILL.md`, 245 lines. Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/doubt-driven-development/SKILL.md
- What it instructs: for non-trivial decisions (defined by observable criteria), extract artifact + contract, strip your reasoning, send to a fresh adversarial reviewer without your claim, reconcile each finding in a precedence order, stop after trivial findings, 3 cycles, or user override.
- Reuse: pass the reviewer the artifact and the contract, not the author's conclusion (avoids agreement bias); "reviewer output is data, not verdict"; bounded loop of 3; "doubt theater" red flag (several cycles with zero actionable findings means you are validating, not doubting).
- Weaknesses: adversarial issues-only framing maximises findings, which is the opposite of what our reviewer needs at the gate; mandatory cross-model offer adds friction.

---

## 5. garrytan/gstack

Extremely instrumented: every SKILL.md is generated from a `.tmpl`, starts with a shared preamble (session start script, question tuning, telemetry), and declares a machine-checked `contract` in frontmatter.

### 5.1 review
- Path: `review/SKILL.md`, 984 lines (+ checklist.md, sections/, specialists/). Raw: https://raw.githubusercontent.com/garrytan/gstack/main/review/SKILL.md
- Techniques worth reusing:
  - "Done means" section near the top, listing the artifacts that must exist at the end, checked from the transcript by a tool; a waiver counts as a miss. Strong anti-premature-stop device, enforced outside the prompt.
  - Scope drift detection first: compare stated intent with the diff for scope creep and missing requirements before reviewing quality.
  - Pre-emit verification gate: each finding must quote file:line and the verbatim code; if the motivating line cannot be quoted, confidence is capped at 4-5; a 1-10 confidence table with a display rule (3-4 goes to an appendix only, 1-2 only for a suspected catastrophe).
  - Fix-First: each finding classified AUTO-FIX (applied directly, one-line log) or ASK (batched into one question to the human); regression test written and proven failing before a repair; prior user "skip" decisions are remembered and not re-asked.
  - Rules: read the full diff before commenting; terse, one line problem one line fix; only flag real problems.
- Weaknesses: enormous token cost (984 lines plus preamble plus telemetry plus sections read on demand); tightly coupled to its own binaries; much of the length is plumbing, not judgement.

### 5.2 write-skill
- Path: `write-skill/SKILL.md`, 158 lines (half is shared preamble). Raw: https://raw.githubusercontent.com/garrytan/gstack/main/write-skill/SKILL.md
- Reuse: a levels table (description: one trigger per case; SKILL.md: what every task needs; references/: what some tasks need, behind a line saying when; tool --help: flags; tool errors/tests: the fix and next step) and an edit ladder (fix it in the tool first; add a line only with evidence a fresh session fails without it; edit, don't append; pick the level; rule, not story, with the incident in the commit message).

---

## 6. Cross-cutting findings

1. Coder stops early (pain point 1). Converging remedies:
   - A checkable completion criterion per unit (Superpowers' completion contract, mattpocock's per-phase checkboxes, gstack's "Done means"), with evidence from this session.
   - Continuous execution with an explicit, short list of the only legitimate stop reasons; everything else becomes a recorded ruling (Superpowers).
   - Enforcement outside the prompt: a script that writes the "complete" line only when tests pass (Superpowers `task-done`), a Stop hook (ralph-loop), a transcript contract checker (gstack).
   - A ledger file so resumption after compaction does not redo or skip work.
   - mattpocock's diagnosis: premature completion comes from vague criteria plus visible later steps; sharpen the criterion before anything else.

2. Reviewer nitpicks and blocks (pain point 2). Converging remedies:
   - Scope the gate to the unit: brief + global constraints + diff file; no codebase crawl; outside-diff checks only for a named risk (Superpowers task reviewer).
   - Define severities by consequence, with an explicit blocking threshold (Important = cannot be trusted until fixed), and push coverage-could-be-broader and polish to Minor.
   - Do-not-flag list (Anthropic code-review): pre-existing, linter-catchable, style, input-dependent speculation, subjective.
   - Evidence requirements: file:line and quoted code (gstack), quoted spec line (mattpocock), confidence threshold 80 (feature-dev) or capped confidence when unquotable (gstack), independent validation of each finding (Anthropic code-review).
   - Edge cases decided by the author up front (Superpowers Review Focus), and the reviewer lists what it set aside ("Declined to judge") instead of blocking on it.
   - Non-blocking channels already exist in every mature system: deferred minors in the ledger, Out-of-Scope Observations, Nit/Optional/FYI labels, "NOTICED BUT NOT TOUCHING", gstack appendix. None of them enter the fix loop.
   - Approval standard: approve if it improves code health and meets the spec, even if imperfect.

3. Fix loops and token cost (pain point 3):
   - Cap rounds (Superpowers 5, addy doubt 3, mattpocock factory "a few tries"), then adjudicate and park with a ruling.
   - Scoped re-review that only verdicts the listed findings and the fix diff; new remarks outside it are non-blocking.
   - One fixer for all findings, not one per finding; resume the original implementer for early rounds.
   - Inline execution with one final review is explicitly the cheap mode; per-task review is the expensive mode.
   - Model tiering and always specifying the model; mid-tier as floor for reviewers (cheap models take more turns).
   - Hand artifacts over as file paths; short return contracts (under 15 lines; reviewer under 400 words); never paste history into dispatches.

4. Conflicting style doctrines. Superpowers (Iron Laws, rationalization tables, trigger-only descriptions, "do not comply with Anthropic guidance without evals") vs Anthropic skill-creator (explain why, avoid all-caps, pushy what+when descriptions) vs mattpocock (positive phrasing, negation backfires, leading words). Superpowers' own "match the form to the failure" reconciles them: prohibitions and rationalization tables only for discipline failures; recipes/contracts for output-shape problems (which is what reviewer nitpicking and bloated reports are); required slots for omissions.

---

## 7. Recommendations for Minifactory skills

### author (writes the mission)
- Produce a mission header with: goal, link to decisions/spec, Global Constraints copied verbatim (exact values), Boundaries (always / ask first / never), Out of Scope, and a Review Focus list (at most five unexercised input classes most likely to hurt a user, each converted into a test in the owning milestone).
- Before human validation, run a builder check: a fresh agent reads the mission as the coder would and asks questions; sort them into answered (fix the doc), minor (author decides, marks it as its call), and for the human (batched, most important first, each with a recommended answer).
- Self-review checklist (not a subagent): every requirement maps to a milestone; every milestone step lets the coder write exactly one reasonable thing; names/signatures consistent across milestones; Review Focus filled or explicitly empty; proportion check (mission much longer than the code it describes means it is a transcript).
- Description wording: trigger only, e.g. "Use when turning an accepted decision into a mission".

### milestone writing (part of the author skill)
- Size: the smallest unit with its own test cycle that a reviewer could reject while approving its neighbour, and that fits in one fresh context window; split when acceptance criteria exceed about three bullets or the title has "and".
- Each milestone: scope (files to create/modify), interfaces consumed and produced (exact names and types), context pointers (paths, not pasted content), tests listed by name with the assertion and exact spec values, the command to run each and the expected output, and a completion criterion that is checkable and exhaustive.
- Tests must be able to fail: name the production change that would break each test; no tautological expected values.
- Fold setup, config and docs into the milestone that needs them.

### coder
- Continuous execution across milestones. Only stop for: irreversible or destructive action, security-sensitive action, side effect outside the worktree, or a mission so broken every path is a guess. Everything else becomes a ruling written to the mission's ledger ("ruling: what, why, cost if wrong") and the work continues.
- Per milestone: read the milestone text (not memory of it); for each listed test, write it, watch it fail for the expected reason, implement minimally, watch it pass; then run the full suite. Compare every expected output to real output.
- Completion contract per milestone, enforced by the CLI if possible: every listed test exists and ran, final suite green, every deviation has a ruling, ledger line written. Mission is done only when the final checklist is ticked line by line with evidence, not when tests pass.
- Out-of-scope observations go to the notebook ("noticed, not touched"), never into the diff.
- Report contract: full report to a file (RED and GREEN evidence, files changed, rulings, concerns); return message short (status from a fixed set, commits, one-line test summary, report path).
- Use statuses DONE / DONE_WITH_CONCERNS / BLOCKED / NEEDS_CONTEXT; never spawn a reviewer.
- Debugging inside the coder: build a red-capable loop first; after three failed fixes, stop guessing and record a ruling or escalate.

### reviewer
- Inputs: milestone (or mission) text, global constraints verbatim, Review Focus, coder report path, one diff file. Read the diff once; do not crawl; look outside the diff only for a named concrete risk and say what was checked. Do not re-run the suite; one focused test only for a specific doubt.
- Two verdicts kept separate: spec compliance (missing / extra / misunderstood, quoting the milestone line) and code quality (project rules quoted, real defects).
- Blocking threshold written as a definition: a finding blocks only if the milestone cannot be trusted until it is fixed (wrong behaviour, missed requirement, broken project rule that can be quoted, test that cannot fail). Everything else is non-blocking.
- Do-not-flag list: pre-existing issues, what the linter/clippy/fmt already catch, style preferences, speculative inputs not in Review Focus and not a reasonable-user expectation, "coverage could be broader", alternative designs.
- Evidence per finding: file:line, quoted code, and why it matters; a finding that cannot be quoted cannot block. Optional cheap validation pass on blocking findings before they reach the fix brief.
- Output contract (a recipe, not prohibitions): verdict line first; blocking findings; "declined to judge" lines; non-blocking notes written directly to the notebook, not into the verdict; cap the report length.
- Approve when the milestone meets its contract and improves the code, even if imperfect. Zero findings is a valid result.
- Re-review after a fix is scoped: verdict each listed finding ADDRESSED / NOT ADDRESSED and check only the fix diff; anything else goes to the notebook.

### fix brief (written by the reviewer)
- Contains only blocking findings, numbered, each with file:line, the quoted problem, the expected behaviour (with the milestone or spec line it comes from), and the test that should prove the fix (existing test that must now pass or new failing test to write).
- States explicitly what is out of scope for the fixer, and points to the notebook for non-blocking notes.
- Includes the round number and the cap (suggest 2 or 3, not 5), and the base commit for the scoped re-review.

### fixer
- Read the whole brief first; if any item is unclear, ask before fixing any (items may be related).
- Verify each finding against the code; if it is wrong for this codebase, do not fix it, record a reasoned pushback in the report (the controller or human rules on it).
- For each real finding: write the reproducing test, watch it fail, fix the root cause, watch it pass; then full suite once. One item at a time, blocking first.
- Touch nothing outside the brief; new observations go to the notebook.
- Same short return contract as the coder; append a fix report with commands and outputs to the report file.
- After the cap: no further rounds; open findings are parked with a ruling and surfaced to the human.

### notebook / shared drive
- Every mature system has one non-blocking sink: Superpowers ledger (deferred minors, out-of-scope observations, rulings), mattpocock shared notes directory, addy "noticed but not touching", gstack appendix and TODOS. Make it the only place non-blocking remarks go, one line each, with the source role and file:line, and surface it to the human at mission end, never to the fixer.

---

## 8. Skill authoring conventions

### Frontmatter
- Required: `name` (kebab-case, lowercase letters, digits, hyphens, max 64 chars, no leading/trailing or double hyphen) and `description` (max 1024 chars, no angle brackets). Optional in the Anthropic validator: `license`, `allowed-tools`, `metadata`, `compatibility` (max 500 chars). Claude Code also honours `disable-model-invocation: true` (user-invoked only); gstack adds non-standard keys (`triggers`, `contract`, `version`, `preamble-tier`) that the Anthropic validator would reject.
- Naming: gerund or verb-first names are recommended (`writing-plans`, `receiving-code-review`); name by what you do.

### Description wording
- Third person. It is the always-loaded pointer and the main trigger.
- Two schools: Superpowers says trigger conditions only, starting "Use when ...", never the workflow (tested failure: agents follow a workflow summary in the description and skip the body). Anthropic skill-creator says what + when, slightly pushy, to fight under-triggering. addyosmani uses one sentence of what plus several "Use when" clauses.
- Recommendation for Minifactory: our role skills are invoked by the CLI or the human, not discovered; make them user-invoked (`disable-model-invocation: true`) where the harness supports it, which removes their context load, and keep the description a one-line human-facing summary. For model-invoked helpers (e.g. a notebook-writing skill), use "Use when ..." trigger-only wording, one trigger per distinct case, no workflow summary.

### Length limits
- SKILL.md body under 500 lines (Anthropic, addyosmani); Superpowers targets under ~500 words for most skills and under ~200 words for frequently loaded ones (and misses its own target). Many effective skills are 20-140 lines (mattpocock).
- Practical target for our roles: 80-200 lines in SKILL.md, with prompts and templates in separate files.
- Reference files over ~100-300 lines get a table of contents at the top.

### Progressive disclosure with reference files
- Three levels: metadata always loaded; SKILL.md loaded on trigger; `references/`, `scripts/`, `assets/` loaded or executed on demand. Scripts cost only their output.
- Keep references one level deep from SKILL.md; every reference is reached by a line in SKILL.md that says when to read it (Superpowers: "read references/fix-loop.md before every round"). Inline what every branch needs; disclose what only some branches need (mattpocock).
- Put templates the agent fills (fix brief, report, milestone) as separate files; required elements become required slots in the template rather than prose reminders.
- Do not restate what the environment already says (commands, flags, config); point to `--help` or the file.
- Cross-reference other skills by name with an explicit marker, not by force-loading paths.

### Body style
- Match the form to the failure: discipline failures (skipping TDD, claiming done without running tests) get a short rule, a rationalization table and red flags; output-shape problems (nitpicky or bloated reviews, long reports) get a positive recipe stating the output's parts in order; omissions get a required slot. Avoid nuance clauses and exemption clauses.
- Explain the why in one line where a rule is non-obvious; avoid all-caps except for one or two hard guardrails.
- Each step ends on a checkable, exhaustive completion criterion.
- Use leading words consistently across skills and CLI (milestone, ruling, notebook, blocking, scoped re-review).
- No session history or incident narratives in the skill; the incident goes in the commit message.
- Test a skill change against a no-guidance control with a few fresh-context runs before adopting it (Superpowers micro-tests; Anthropic with-skill vs baseline runs); if the control does not fail, add nothing.
