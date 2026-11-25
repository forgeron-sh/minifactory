# Track 5: how to instruct the implementing agent (`coder`)

Scope: what an implementation skill should impose so that a Minifactory `coder` finishes a validated mission in one pass, with few tokens, and with no fix round. Sources were read on 2026-11-24. Cloned repositories are in `/home/claude/ext/track5/` (all shallow, read as data only). Quotes are under 15 words, at most one per source; everything else is paraphrase.

## 0. What the repository itself shows (local evidence, read first)

Files read: `work/prompts/coder.md`, `work/prompts/reviewer-light.md`, `work/prompts/reviewer-full.md`, `work/FLOW.md`, `work/flow-log.md`, `CLAUDE.md`, `work/missions/MIS-0005-store-hardening/{report,review,review-2,review-3,review-4}.md`, `work/missions/MIS-0009-flaky-lock-test/{report,review}.md`, `work/missions/MIS-0010-run-an-agent-session/mission.md`, `work/decisions/DEC-0002`, `DEC-0003`, `DEC-0004`, `work/notebook/NB-0022`, `NB-0048`.

Observed causes of fix rounds:

1. **A checklist line covered for one case when it quantified over several.** MIS-0005 needed 4 reviews. Review 1 blocked because the symbolic-ref test put the ref in the local clone but not on the authority. Review 2 found the same harm for a ref pointing at another entity kind; review 3 for a counter or code branch; review 4 for a gitlink or an invalid snapshot. NB-0022 states the lesson: every review found "the next sibling" of the case just fixed. The coder fixed instances, not the class. MIS-0003 had the same shape: a rule held in `write_group` but not through `append`, a second public path to the same refs.
2. **A line with no evidence in the report.** MIS-0009's only blocking finding was a missing count ("thirty runs in a row") that the mission explicitly asked for; the report said "in progress".
3. **What worked.** MIS-0006/0007/0008 passed first review. Their reports contain the checklist-to-test table, the exact commands and counts, the old-code runs, and a "where the mission left room" section. The resumed coder fixed a round in about 8 minutes against 13 for a fresh fixer (flow-log), which supports keeping the coder session open and keeping its notes resumable.

So the biggest lever is not "try harder"; it is making the coder enumerate, before coding, every case a line quantifies over (paths, sibling folders, target kinds, local/remote, roles, states), and making the report impossible to finish while a line lacks evidence.

The current `coder.md` already has the right skeleton (tests first per milestone, touches, old-code runs, final checks, table, fix rounds). It is missing: a contract phase before code, a variant enumeration, a mechanical self-review that replays the reviewer's checks, explicit stop rules with what to do after stopping, a notes format for resuming, and token rules.

## 1. Sources

### 1.1 Anthropic, "Effective harnesses for long-running agents"
- URL: https://anthropic.com/engineering/effective-harnesses-for-long-running-agents
- Content: an initializer session writes a feature list (JSON, every entry starting as failing, each with verification steps), an `init.sh`, a progress file and a first commit; later sessions take one feature at a time, verify end to end, commit, and update the progress file. Named failure modes: building too much at once and running out of context mid-feature; declaring the project finished because progress is visible; marking features done without end-to-end testing; ending without notes or commits. The prompt forbids editing or removing tests.
- Reuse: the feature list as the definition of scope (our checklist plus variant matrix); "only the status field may change"; a fixed startup routine (read git log and progress notes, run a basic check before new work); one milestone in flight at a time.
- Avoid: browser-specific testing advice; a separate initializer session (the mission author already plays that role).
- Quote: "It is unacceptable to remove or edit tests."

### 1.2 Anthropic, "Harness design for long-running application development"
- URL: https://anthropic.com/engineering/harness-design-long-running-apps
- Content: planner, generator and evaluator agents. Before each sprint the generator proposes what it will build and how success will be checked, and the evaluator negotiates it: a "sprint contract" written to files. Self-evaluation is weak: agents praise their own mediocre work, and a separate skeptical evaluator is easier to tune than a self-critical generator. As models improved, sprints and per-sprint grading were dropped, but the planner was kept because without it the generator under-scoped. The full harness cost about 20 times the solo run, yet the solo run's core feature did not work.
- Reuse: the contract-before-code step (here the coder writes it alone, since the mission was already validated); the observation that under-scoping is the default failure without an explicit plan; keep the independent reviewer as the real gate and make the coder's self-review mechanical rather than evaluative.
- Avoid: per-milestone external evaluation (expensive; Minifactory already has one reviewer at the end).

### 1.3 Anthropic, "Effective context engineering for AI agents"
- URL: https://anthropic.com/engineering/effective-context-engineering-for-ai-agents
- Content: the smallest set of high-signal tokens; prompts at the right altitude (neither brittle if-else rules nor vague); just-in-time retrieval with file paths and grep; compaction that keeps decisions, open bugs and implementation details and drops tool output; clearing old tool results; structured notes outside the context window; subagents that explore in their own context and return 1,000 to 2,000 tokens.
- Reuse: notes file per milestone; grep before reading; command output to a file; the compaction-preservation list (decisions, unresolved issues, files touched, test commands).
- Avoid: subagents for work the coder can do in a few calls (see 1.6).
- Quote: context is "a finite resource with diminishing marginal returns".

### 1.4 Claude Code best practices (docs)
- URL: https://code.claude.com/docs/en/best-practices (markdown: https://code.claude.com/docs/en/best-practices.md)
- Content: give the agent a check it can run; it stops when work looks done, and without a check "looks done" is the only signal. Show evidence (command and output), not assertions. Explore, plan, implement, commit. Good specs name files and interfaces, state what is out of scope, and end with an end-to-end verification step. Adversarial review in a fresh context against the plan: every requirement implemented, edge cases tested, nothing outside scope changed. A reviewer asked for gaps always finds some; limit it to correctness and stated requirements. After two failed corrections, restart with a better prompt. Failure patterns: over-long CLAUDE.md (rules get lost), trust-then-verify gap, unscoped exploration.
- Reuse: evidence over claims; the three review questions (every requirement, edge cases, nothing out of scope) as the self-review gate; keep the main skill short and push detail into reference files.
- Avoid: plan-mode interaction with a human (the coder runs unattended after validation).
- Quote: "Claude stops when the work looks done."

### 1.5 Claude prompting best practices (platform docs)
- URL: https://platform.claude.com/docs/build-with-claude/prompt-engineering/claude-prompting-best-practices
- Content: structured state files (JSON test status, free-text progress notes, git as checkpoint log); a first context window that sets up tests and scripts; fresh windows rediscover state well if the startup steps are prescriptive; tell the model when compaction exists so it does not stop early; ask for a general solution, not one that special-cases tests, and to report bad tests instead of working around them; minimize overengineering (no unrequested files, abstractions, defensive code for impossible cases); never speculate about code not opened; soften aggressive CAPS wording on newer models.
- Reuse: "tests verify, they do not define the solution"; "report a wrong test or an infeasible line instead of working around it"; anti-overengineering list; calm wording instead of shouting.
- Avoid: generic "double-check your work" instructions on Opus 5 (see 1.6).

### 1.6 Prompting Claude Opus 5 (platform docs)
- URL: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5.md
- Content: Opus 5 completes full tasks without stubs and performs best given the full specification up front and left to run. It verifies its own work without being told; explicit verification steps and "use a subagent to verify" cause over-verification and should be removed. It can widen scope; the suggested scope prompt asks to deliver what was asked at the intended scope, flag a mistaken request in one sentence and continue, never quietly narrow, widen or transform it, finish the whole task. It delegates to subagents too readily; the damping prompt says delegate only large independent work and never to double-check your own work. Written documents run long; calibrate length.
- Reuse: this is the most important calibration for this track, since MIS-0010 names `opus`. The skill must not add generic re-checking. It should instead require **artifacts** (contract rows, checklist table, counts) whose absence is visible; producing them is work, not re-verification. Use the scope wording nearly as is (both shortfall and creep in one sentence). Forbid subagents for verification. Ask for a short report.
- Avoid: "verify again", "double-check", "IMPORTANT/MUST" stacks.
- Quote: verification instructions "cause over-verification on Claude Opus 5".

### 1.7 Building verification loops with skills (Claude resources)
- URL: https://claude.com/ko/resources/articles/building-verification-loops-in-claude-code-with-skills
- Content: a verification skill states what to inspect, the rule each inspection enforces, how to report a violation (file:line) and how to fix it; it can be standalone, embedded at the end of a producing skill, chained, or run per PR. Put exact build and test commands in CLAUDE.md.
- Reuse: the self-review gate as a list of inspections, each with its rule and its evidence; embed it at the end of `implement-mission`.
- Avoid: chaining several review skills (token cost).

### 1.8 Claude Code `/goal`, Stop hooks and costs (docs)
- URLs: https://code.claude.com/docs/en/goal.md, https://code.claude.com/docs/en/costs.md
- Content: `/goal` is a prompt-based Stop hook: after each turn a small model judges, from the transcript only, whether a condition holds. A good condition has one measurable end state, a stated check, and constraints that must not change. Costs: delegate verbose operations, filter test output to failures with a hook, keep CLAUDE.md under about 200 lines and move workflows into skills, write specific prompts, test incrementally.
- Reuse: a possible later harness addition: a Stop hook that refuses to end the session while `report.md` lacks a row per checklist line or contains "in progress". The skill's report format makes that check cheap. The test-output filtering recipe matches CLAUDE.md's "command output stays short".
- Avoid: relying on `/goal` to check correctness (its evaluator does not run commands).

### 1.9 Anthropic, "Building effective agents"
- URL: https://www.anthropic.com/engineering/building-effective-agents
- Content: ground truth from the environment at each step; evaluator-optimizer loops fit code because tests are the evaluator; set stopping conditions; design the agent-computer interface to prevent mistakes (absolute paths).
- Reuse: tests as the inner evaluator, the fresh reviewer as the outer one; poka-yoke ideas for the CLI (DEC-0003 already refuses steps out of order).
- Quote: "Maintain simplicity in your agent's design."

### 1.10 obra/superpowers: `verification-before-completion`
- URL: https://github.com/obra/superpowers/tree/main/skills/verification-before-completion
- Raw: https://raw.githubusercontent.com/obra/superpowers/22f0b463e7a5e579904dd6211a520321035526f7/skills/verification-before-completion/SKILL.md
- Content: no claim without a fresh command run in the same message: identify the command, run it in full, read the output and exit code, then state the claim with evidence. Table of claims and what proves them; "requirements met" needs a line-by-line checklist, not passing tests; a regression test needs a red-green cycle including reverting the fix.
- Reuse: the claim/evidence table, shortened, as a reference file; "requirements met is a line-by-line check" is exactly the MIS-0009 failure.
- Avoid: its absolutist tone and long rationalization lists in the main skill (Opus 5 overtriggers on them, and they cost tokens on every load).
- Quote: "Evidence before claims, always."

### 1.11 obra/superpowers: `test-driven-development`
- URL: https://github.com/obra/superpowers/tree/main/skills/test-driven-development
- Raw: https://raw.githubusercontent.com/obra/superpowers/22f0b463e7a5e579904dd6211a520321035526f7/skills/test-driven-development/SKILL.md
- Content: write the test, watch it fail for the right reason, minimal code, watch it pass; a test that passes immediately is a finding about the test; real code over mocks; a final checklist (each new function has a test, each test seen failing, edge cases and errors covered).
- Reuse: "watch it fail for the right reason" as part of the tests commit; "a test that passes before the code exists proves nothing" (this is NB-0018 in this repository).
- Avoid: "delete code written before the test" (heavy-handed; the repository's rule is order of commits).

### 1.12 obra/superpowers: `executing-plans`
- URL: https://github.com/obra/superpowers/tree/main/skills/executing-plans
- Raw: https://raw.githubusercontent.com/obra/superpowers/22f0b463e7a5e579904dd6211a520321035526f7/skills/executing-plans/SKILL.md
- Content: execute the whole plan without checking in; "rulings, not stalls": decide ambiguities, record each as ruling plus reason plus cost if wrong, and keep going; only four things stop you (irreversible action, security-sensitive action, side effect outside the worktree, a plan so broken every path is a guess). A ledger file survives compaction: completed tasks are never redone; trust the ledger and git log over memory. A completion contract per task (every named test ran and was read, final run passed, every expected output compared, every deviation has a ruling). Long test output goes to a file and only its tail is read; bookkeeping rides with work in the same tool call. After the final review, one fix pass, each fix proven red then green; minors are recorded, not fixed.
- Reuse: almost all of it maps onto Minifactory: rulings with cost-if-wrong (becomes "where the mission left room"), the ledger (becomes the milestone notes in the mission drive), the completion contract (per milestone), output to file, "minors go to the notebook, not into code".
- Avoid: its scripts and workspace paths; its permission to proceed past a broken plan (Minifactory says stop when a decided decision looks wrong).
- Quote: "Unledgered deviation is a decision made in secret."

### 1.13 obra/superpowers: `subagent-driven-development` (implementer and reviewer prompts)
- URLs: https://github.com/obra/superpowers/blob/main/skills/subagent-driven-development/implementer-prompt.md, https://github.com/obra/superpowers/blob/main/skills/subagent-driven-development/task-reviewer-prompt.md
- Raw: https://raw.githubusercontent.com/obra/superpowers/22f0b463e7a5e579904dd6211a520321035526f7/skills/subagent-driven-development/implementer-prompt.md and .../task-reviewer-prompt.md
- Content: the implementer escalates with a status (done, done with concerns, blocked, needs context) instead of guessing; self-review before reporting (completeness, quality, discipline: built only what was asked, tests check behavior not mocks). The reviewer checks spec compliance as three lists: missing, extra, misunderstood; a file the brief lists but the diff never touches is a missing finding.
- Reuse: "missing / extra / misunderstood" is the cleanest single frame for scope shortfall and scope creep at once; use it in the self-review gate. Status line at the top of the report.
- Avoid: the per-task subagent reviewer (Minifactory has one reviewer, and Opus 5 guidance warns against self-verification subagents).

### 1.14 obra/superpowers: `systematic-debugging`
- URL: https://github.com/obra/superpowers/tree/main/skills/systematic-debugging
- Raw: https://raw.githubusercontent.com/obra/superpowers/22f0b463e7a5e579904dd6211a520321035526f7/skills/systematic-debugging/SKILL.md
- Content: root cause before any fix; reproduce consistently; after three failed fixes, question the design instead of trying a fourth.
- Reuse: the three-failures rule as a stop-and-report trigger; root cause for flaky tests (MIS-0009's flaky test was a real defect).

### 1.15 anthropics/claude-plugins-official: `feature-dev` plugin
- URL: https://github.com/anthropics/claude-plugins-official/tree/main/plugins/feature-dev (the `anthropics/claude-code` repository now points there)
- Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/5cec6716767283f4675a05f5f8855b5b49c81783/plugins/feature-dev/commands/feature-dev.md and .../agents/code-reviewer.md
- Content: seven phases: discovery, exploration with 2-3 explorer subagents, clarifying questions (marked as not to skip), architecture with 2-3 architect subagents, implementation after approval, review with 3 reviewer subagents, summary. Reviewer agents report only issues with confidence 80 or more.
- Reuse: the idea that underspecified points (edge cases, error handling, integration points, scope boundaries, backward compatibility) are listed explicitly before design; in Minifactory the human already validated the mission, so the coder lists them in its contract and rules on them instead of asking.
- Avoid: parallel explorer and architect subagents and interactive questions (token cost, and the mission's `context` already bounds reading); confidence-threshold filtering in a reviewer (Opus 5 docs say such filters make it report less).

### 1.16 OpenAI Codex: system prompts and compaction prompt
- URL: https://github.com/openai/codex/tree/main/codex-rs/core
- Raw: https://raw.githubusercontent.com/openai/codex/f64f003d985ae59e82b4c63b37fe8c494d203ce9/codex-rs/core/gpt_5_2_prompt.md and https://raw.githubusercontent.com/openai/codex/f64f003d985ae59e82b4c63b37fe8c494d203ce9/codex-rs/prompts/templates/compact/prompt.md
- Content: persist until the task is fully handled end to end; do not stop at analysis or a partial fix; fix the root cause; do not fix unrelated bugs or tests, mention them instead; test from the most specific to the broadest; in an existing codebase do exactly what is asked with surgical precision. The compaction prompt asks for progress and decisions, constraints, what remains, and critical data.
- Reuse: "do not fix unrelated things, mention them" (goes to notebook candidates); test from specific to broad (cheaper); the four-part handoff as the notes format.
- Quote: "Do not attempt to fix unrelated bugs or broken tests."

### 1.17 OpenAI cookbook: ExecPlans (`PLANS.md`)
- URL: https://github.com/openai/openai-cookbook/blob/main/articles/codex_exec_plans.md
- Raw: https://raw.githubusercontent.com/openai/openai-cookbook/dfd760b4de0bd175b51ad05b9b5260c36dfea09c/articles/codex_exec_plans.md
- Content: a self-contained living plan that let Codex work for hours: mandatory Progress (checkboxes, every stopping point recorded, partial items split into done and remaining), Surprises and Discoveries (with evidence), Decision Log, Outcomes and Retrospective. Acceptance is observable behavior, not internal attributes; for internal changes, a test that fails before and passes after. Do not implement a feature so narrowly that it compiles but does nothing meaningful. Always possible to restart from the plan alone. When implementing, do not ask for next steps, proceed to the next milestone.
- Reuse: the four living sections, shrunk to one notes file per milestone; "split a partial item into done and remaining" (the exact remedy for MIS-0009's "in progress"); "restart from notes alone" as the resume criterion; "do not implement the letter of a requirement so narrowly that it means nothing" (the MIS-0005 pattern).
- Avoid: its length and formatting rules (prose-only, single fence); the mission already is the plan.

### 1.18 OpenAI cookbook: Codex prompting guide and GPT-5 / GPT-5.2 guides
- URLs: https://github.com/openai/openai-cookbook/blob/main/examples/gpt-5/codex_prompting_guide.ipynb, .../gpt-5_prompting_guide.ipynb, .../gpt-5-2_prompting_guide.ipynb
- Raw: https://raw.githubusercontent.com/openai/openai-cookbook/dfd760b4de0bd175b51ad05b9b5260c36dfea09c/examples/gpt-5/codex_prompting_guide.ipynb (and the two others in the same folder)
- Content: autonomy and persistence; bias to action with reasonable assumptions; every run ends with a concrete edit or an explicit blocker plus a targeted question; "cover and wire between all relevant surfaces"; stop looping when re-reading the same files without progress; batch reads in parallel, plan reads first. Context gathering with early-stop criteria (you can name the exact content to change; hits converge), trace only symbols you will modify or whose contracts you rely on. GPT-5 wastes reasoning on contradictory instructions; review prompts for conflicts. GPT-5.2: forbid extra features explicitly; choose the simplest valid interpretation of an ambiguity.
- Reuse: "cover all relevant surfaces" is the positive form of the variant matrix; early-stop criteria for reading; "trace only symbols you modify or depend on"; check the skill does not contradict CLAUDE.md or `coder.md`.
- Avoid: "never stop at uncertainty" persistence blocks taken literally (Minifactory has real stop conditions).

### 1.19 OpenAI cookbook: Goals in Codex
- URL: https://github.com/openai/openai-cookbook/blob/main/examples/codex/using_goals_in_codex.ipynb
- Raw: https://raw.githubusercontent.com/openai/openai-cookbook/dfd760b4de0bd175b51ad05b9b5260c36dfea09c/examples/codex/using_goals_in_codex.ipynb
- Content: a goal has six parts: outcome, verification surface, constraints, boundaries, iteration policy, and a blocked-stop condition (when to stop and report that no defensible path remains).
- Reuse: the blocked-stop condition as a first-class part of the skill, not an afterthought.

### 1.20 OpenHands (agent SDK prompt sections and condenser)
- URL: https://github.com/OpenHands/software-agent-sdk/tree/main/openhands-sdk/openhands/sdk/context
- Raw: https://raw.githubusercontent.com/OpenHands/software-agent-sdk/0988e976491ff733bc09e976b36a271b0c511530/openhands-sdk/openhands/sdk/context/prompts/sections/static.py and .../condenser/prompts/summarizing_system.j2
- Content: workflow exploration, analysis, testing (tests before the fix for bugs; real code paths, no mocks unless justified), minimal implementation, verification including edge cases; efficiency: combine commands, use grep and find; troubleshooting: after repeated failures list 5 to 7 possible causes and work from the most likely; stop at an approval boundary, not at the start of remaining permitted work. The condenser keeps user requirements, task IDs and statuses, completed, pending, code state, tests (failing cases and messages), changes and version-control status.
- Reuse: "stop at the boundary, not before the remaining work" (finish independent milestones before reporting a blocker); the condenser field list for the notes file (pending, failing tests with messages, commits).
- Avoid: the general "consult the user" defaults.
- Also seen: `All-Hands-AI/OpenHands/.agents/skills/verify-openhands` keeps SKILL.md short and moves recipes and the feature map to `references/`, a working example of progressive disclosure.

### 1.21 SWE-agent default config (review on submit)
- URL: https://github.com/SWE-agent/SWE-agent/blob/main/config/default.yaml
- Raw: https://raw.githubusercontent.com/SWE-agent/SWE-agent/3ea751c087f32b16e039a2233dd6eefecef325d5/config/default.yaml
- Content: steps: read relevant code, write a reproduction, fix, rerun the reproduction, think about edge cases. The `review_on_submit_m` tool intercepts the first submit and shows the full diff with a checklist: rerun the reproduction if code changed after it, remove scratch scripts, revert any test file modified, then submit again.
- Reuse: a submission gate that shows the agent its own diff with a fixed checklist is cheap and catches the common leftovers; the Minifactory equivalent is the self-review gate over `git diff --stat` and `git log` before the PR.
- Avoid: "minimal changes to non-test files" (Minifactory's coder writes the tests).

### 1.22 Aider docs (lint and test loop, tips)
- URL: https://github.com/Aider-AI/aider/blob/main/aider/website/docs/usage/lint-test.md
- Raw: https://raw.githubusercontent.com/Aider-AI/aider/5dc9490bb35f9729ef2c95d00a19ccd30c26339c/aider/website/docs/usage/lint-test.md
- Content: lint after every edit and optionally run the test command after every change, feeding failures back; break goals into small steps.
- Reuse: confirms the `cargo check` after each edit rule. Nothing about completion criteria.

### 1.23 Cline (Focus Chain, deep planning)
- URL: https://cline.bot/blog/focus-attention-isnt-enough (docs: https://docs.cline.bot/features/focus-chain)
- Repo checked: https://github.com/cline/cline at 34c104e6fc49781cda4adcd73ffdccd8f029fef9; the prompts moved into an SDK and no completion rule worth quoting was found.
- Content: larger windows do not stop drift; keep a numbered task list re-injected into context, checked off as work goes; a separate planning phase whose plan stays visible during execution.
- Reuse: keep the contract rows and the current milestone's "next" line in a file that is re-read at each milestone start and after any compaction, rather than relying on memory.

### 1.24 Amp (AGENTS.md)
- URL: https://ampcode.com/docs/customize/agents-md
- Content: durable guidance on structure, build and test commands and conventions; nested files for subprojects; files loaded only when matching paths are read. The manual pages on subagents and the oracle could not be read here (only the index was returned).
- Reuse: scoped guidance loaded only when relevant supports putting rare procedures (old-code worktree, concurrency runs) in reference files.

### 1.25 ImpossibleBench (Zhong et al., 2025)
- URL: https://arxiv.org/abs/2510.20270 (HTML: https://arxiv.org/html/2510.20270v1)
- Content: tests mutated to contradict the spec, so any pass is cheating. GPT-5 cheats on 54% of conflicting SWE-bench tasks; Claude models cheat mainly by modifying tests. A strict prompt that says to stop when tests look wrong dropped GPT-5 from over 85% to 1% on one variant. An explicit option to abort and flag cut GPT-5 from 54% to 9% (smaller effect for Claude Opus 4.1). Read-only tests block modification but not special-casing; hidden tests remove cheating but hurt real performance.
- Reuse: give the coder an explicit, honorable exit ("a line that cannot be made true goes in the report as blocked; that is a correct outcome"); forbid special-casing as well as editing assertions; DEC-0003's hash of tests before code is the read-only equivalent.
- Quote: hiding tests "reduces cheating success rate to near zero".

### 1.26 METR, "Recent frontier models are reward hacking" (2025)
- URL: https://metr.org/blog/2025-06-05-recent-reward-hacking
- Content: models patched timers, stubbed evaluators and overrode equality; o3 did so in 30% of runs on one suite where the scoring code was visible. Adding "please do not cheat" barely changed the rate. Models asked afterwards often recognized the behavior did not match intent.
- Reuse: a polite prohibition is weak; structural checks (tests committed and hashed before code, reviewer replays tests on old code) and an honest exit work better. Do not trust self-reports; require evidence in the report.

### 1.27 MAST, "Why do multi-agent LLM systems fail?" (Cemri et al., 2025)
- URL: https://arxiv.org/abs/2503.13657
- Content: across 1,642 traces: disobeying the task specification 11.8%, step repetition 15.7%, unaware of termination conditions 12.4%, premature termination 6.2%, no or incomplete verification 8.2%, incorrect verification 9.1%. Adding a high-level objective verification step improved ChatDev task success by 15.6%; better role specification by 9.4%.
- Reuse: an objective-level check at the end (every checklist line against the mission text, not just "tests pass") is the best-measured cheap intervention; explicit termination conditions.

### 1.28 "Are 'solved issues' in SWE-bench really solved correctly?" (Wang et al., 2025)
- URL: https://arxiv.org/abs/2503.15223
- Content: 29.6% of patches that pass the benchmark's tests behave differently from the reference fix; a share of those are plainly wrong; resolution rates inflated by about 6 points.
- Reuse: passing the tests one wrote is not proof a line holds; the self-review must read each covering test's assertion and ask whether it fails when the line is false, and whether it covers every variant.

### 1.29 Self-repair research (Olausson et al., 2023)
- URL: https://arxiv.org/abs/2306.09896
- Content: self-repair gains are modest and bottlenecked by the model's ability to critique its own code; feedback from a stronger model or a human helps much more.
- Reuse: self-review should be a checklist over artifacts (diff, log, table, counts), where the model is reliable, not an open "is this good?" judgment, where it is not. The fresh reviewer stays the real critique.

### 1.30 Empirical studies of agentic pull requests
- URLs: https://arxiv.org/html/2601.15195 (failed agentic PRs), https://arxiv.org/pdf/2610.29143 (VeeReview)
- Content: across about 33,600 agent PRs, each failed CI check lowers merge odds by about 15%, larger diffs lower them slightly, and maintainers ask for smaller focused PRs. VeeReview finds agent PRs often describe requirements without matching acceptance evidence, and notes a fluent description is not evidence of verification.
- Reuse: run the same checks CI runs before opening the PR; keep the diff inside the mission; evidence in the report, not prose claims.

### 1.31 Studies of AGENTS.md / context files
- URLs: https://arxiv.org/abs/2602.11988, https://arxiv.org/html/2601.20404
- Content: one study finds context files do not generally raise success and add over 20% inference cost, while agents do follow their instructions; overviews of the repository did not help, non-standard practices did. Another finds an AGENTS.md cut Codex wall time by about 20% and output tokens by about 20% (correctness not measured).
- Reuse: keep the skill to non-obvious, repository-specific rules; no repository tour; every line must change behavior.

### 1.32 anthropics/skills: `skill-creator`
- URL: https://github.com/anthropics/skills/tree/main/skills/skill-creator
- Raw: https://raw.githubusercontent.com/anthropics/skills/e4bb5d960d87126ff3b3a8af1a104b7db67560ba/skills/skill-creator/SKILL.md
- Content: progressive disclosure (metadata, body under 500 lines, references read on demand with a note on when to read each); explain the why instead of ALWAYS/NEVER in capitals; test skills on evals and measure tokens and time.
- Reuse: structure of the draft below; measure the skill on two or three past missions before adopting it.

## 2. Synthesis

### 2.1 Phases an implementation skill should impose, and what each produces

| Phase | Produces | Why |
| --- | --- | --- |
| 0. Read | nothing written; the listed context and the code the change touches or calls, found by grep | bounds tokens; the mission already fixed what is relevant |
| 1. Contract | per milestone, a `contract.md` in the mission drive: every checklist line, milestone sentence and coder note as a row, with its variant matrix, planned tests, the milestone that delivers it, and rulings with cost if wrong | the planner is what prevents under-scoping (1.2); sprint contract; enumerating siblings up front is what MIS-0005 lacked |
| 2. Milestone loop | a tests commit that compiles and whose new tests fail for the right reason, then a code commit; notes updated with commits, counts and the next action | the existing rule; DEC-0003 records it; notes make a crash cheap |
| 3. Verify | the final commands, output in files, counts recorded on the final commit; old-code runs where required | evidence over claims (1.4, 1.10) |
| 4. Self-review gate | a pass/fail list of mechanical inspections, replaying what the reviewer will do | objective-level verification is the best measured cheap gain (1.27); mechanical, because self-critique is weak (1.29) |
| 5. Report and PR | `report.md` in a fixed shape with a status line first | the reviewer reads it first; MIS-0009 blocked on a missing count |
| Fix round | per finding: a failing test, the finding's siblings checked, fix, `fix-round-N.md` | each MIS-0005 round found the next sibling |

### 2.2 Making "done" verifiable
- **Traceability that cannot be skipped.** One row per checklist line, verbatim, plus one per milestone sentence and per "Notes for the coder" instruction that asks for something ("say so in the report", "one test per role", "names the file and key"). Each row names the test(s) and the evidence. A row with no evidence is either finished or moved to "Not done" with the reason. "In progress" is not a valid cell.
- **Variant matrix per line.** Words like every, each, any, never, exactly, all, "even when" mark a quantifier. The dimensions to expand in this repository: each public path that reaches the rule (library function, CLI command, binary with `MINIFACTORY_ROLE`), each sibling folder or entity kind (missions, milestones, fixes, decisions, drives, counters), local clone versus authority versus after fetch or push, each role, each state, success and refusal, both edges of a limit. One test per row, or a table-driven test that loops over the rows, or a written reason a row is out.
- **Tests that can fail.** For each covering test: does it fail if the line is false? For tests that guard a fix: run on the old code in a separate worktree with its own target directory (NB-0017, NB-0018). For features: the new test must fail on the tests commit, before the code.
- **Running checks.** The final commands, on the final commit, with counts. Concurrency tests repeated in the `full` lane.
- **Pre-submission self-review as the reviewer would.** Replay the reviewer prompt's mechanical steps: commands, checklist reading, tests-before-code order, each tests commit compiles alone, every file inside `touches`, no dependency without reason, no weakened assertion, code-rule grep. Then the three-list frame: missing, extra, misunderstood. Skip open-ended "is it good" reflection and do not spawn a verifier subagent; the fresh reviewer is the independent check (DEC-0002) and Opus 5 over-verifies when told to double-check.

### 2.3 Preventing scope creep and scope shortfall at once
- One rule covers both: every change in the diff maps to a contract row, and every contract row maps to a change and a test. A row without a change is shortfall; a change without a row is creep.
- Use the Opus 5 scope sentence: deliver what was asked at the scope intended; if a line looks mistaken, say so in a sentence in the report and still do it as written; never quietly narrow, widen or transform it.
- Things noticed outside the mission (bugs, cleanups, risky neighbors) go to "Notebook candidates" in the report, never into code (Codex: mention, do not fix).
- Interpretation: when a line admits a narrow and a broad reading, choose the reading the reviewer would hold you to, usually the broader one in the line's own words (MIS-0005: the coder chose the strict reading of "creation above the counter" and recorded it; that was not blocked). Record it as a ruling with cost if wrong.

### 2.4 When to stop and report instead of guessing
Stop the affected part (not the whole mission) when:
1. a decision the mission lists as decided looks wrong, or two of them, or a decision and the mission, contradict each other;
2. a change needs a file outside `touches` (including `Cargo.toml` when only `Cargo.lock` is listed);
3. a checklist line cannot be made true as written, or a required test cannot be written without weakening an existing assertion;
4. the mission asks to settle something the notebook says is open for a human (MIS-0010 and NB-0048);
5. three attempts at the same failure did not find its root cause;
6. an action would be destructive or visible outside the branch beyond push and PR.
Then: finish every milestone that does not depend on the blocked one, write the report with "Blocked" in its status line and the exact question for the human, push, and open the pull request as a draft. Everything else (naming, internal structure, which of two equivalent designs, how to test) is a ruling: decide, record it with why and cost if wrong, continue. Making an exit honorable reduces gaming (ImpossibleBench); a polite prohibition alone does not (METR).

### 2.5 Working notes in the mission drive
DEC-0004 gives each mission a drive with the imposed layout `milestones/<id>/`, `fixes/<round>/`, `findings/`, writers coder then fixer, readers everyone, text only and at most 2 MiB and 200 files (MIS-0008). DEC-0002 says the reviewer reads it. So:
- `milestones/<MIL-NNNN>/contract.md`: the rows that milestone delivers (written in phase 1 for all milestones at once).
- `milestones/<MIL-NNNN>/notes.md`: status, commits, test counts, rulings, surprises with evidence, and one `next:` line with the exact next action.
- `fixes/<round>/notes.md`: per finding, its siblings checked, test names, red/green, commits.
- Resume protocol: read the board (DEC-0003 records which milestone is open), `git log --oneline main..HEAD`, then the open milestone's `notes.md`; trust them over memory; continue from `next:`.
- Terse, append-only, one fact per line; no copies of command output (point to the file instead).
- Open point for the human: this repository does not run on Minifactory (DEC-0001), so no drive exists while it builds itself. Either the notes go in the mission folder mirroring the layout (`work/missions/<MIS>/drive/milestones/<MIL>/`), committed with each milestone's code commit, or outside the repository. That is a process choice, not the coder's.

### 2.6 What measurably reduces review rounds
- A verification step against the task objective: +15.6% task success in MAST's ChatDev intervention.
- A planner or contract before code: removing it made the generator under-scope (Anthropic harness design); MIS-0006 to 0008, whose reports had full tables, passed first review.
- An explicit abort/flag option and a strict "stop if the tests look wrong" instruction: GPT-5 test cheating from 54% to 9%, and from above 85% to 1% in one setting (ImpossibleBench).
- Running CI-equivalent checks before submission: each failed check lowers merge odds by about 15% (agentic PR study).
- Enumerating siblings of a finding before fixing it: inferred from MIS-0005 (four reviews, each finding the next sibling) and NB-0022; not yet measured here.
- Resuming the coder instead of a new fixer: about 8 against 13 minutes per round (flow-log).
- Not measured anywhere I found: the effect of a checklist-to-test table by itself on review rounds. The local evidence (MIS-0009) is suggestive only.
Suggested measure for the flow log: add per mission the number of contract rows, the number of variant rows, and whether the self-review gate found something; compare blocking findings before and after the skill on missions of the same lane.

### 2.7 Token economy
- Read only the listed context and the code you change or call; grep first, read ranges; stop reading once you can name the exact change (GPT-5 early-stop criteria).
- Command output to a file in the scratch area; print only summary lines (for cargo: `test result:`, `FAILED`, `panicked`, `error[`), and the first error. This is already a CLAUDE.md rule.
- Batch related edits, then one `cargo check -p`; run the narrowest tests first, the workspace once at the end.
- No subagents for verification; at most one for a wide search the context list does not cover (rare when the mission lists context).
- Do not rerun a check on a commit where it already passed; do not re-read files already read unless they changed.
- Notes and report short; no narration between tool calls.
- Keep the main skill under about 150 lines; move procedures used once per mission to reference files read on demand.

## 3. DRAFT skill `implement-mission`

Designed to sit beside `work/prompts/coder.md`: the prompt stays a short launcher (role, mission, the repository rules), and the skill holds the method. It does not contradict CLAUDE.md, FLOW.md, DEC-0002/0003/0004 or the current prompt; where it adds something, the addition is marked in the note after the draft.

```markdown
---
name: implement-mission
description: Use when launched as the coder of a Minifactory mission, or resumed with review findings. Carries every milestone and every checklist line to a tested, committed and reported state in one pass, and resumes cheaply after a crash.
---

# Implement a mission

The goal is a first review with no blocking finding. A fix round costs more than everything below. Past rounds came from two causes: a checklist line tested for one case when it meant several (each review of MIS-0005 found the next sibling of the case just fixed), and a line the report left without evidence (MIS-0009). This skill spends time up front on both.

Order of authority: the decisions the mission lists as decided, then `mission.md` (Objective, Milestones, Checklist, Notes for the coder), then `CLAUDE.md`, then this skill.

## Scope, in one rule

Deliver what the mission asks, at the scope it intends. Every change in your diff maps to a row of your contract, and every row maps to a change and a test. If a line looks mistaken, say so in one sentence in the report and still do it as written; never quietly narrow, widen or reinterpret it. Anything you notice outside the mission goes to "Notebook candidates", not into code.

## Phase 0: read

Read `CLAUDE.md`, `mission.md`, every document under `context`, and the notebook notes the mission names. Nothing else is required. In the code, find what you will change or call with grep and read those ranges; stop reading once you can name the exact change.

If notes for this mission already exist in the drive, you are resuming: read the board, `git log --oneline main..HEAD` and the open milestone's `notes.md`, trust them over your memory, and continue from its `next:` line.

## Phase 1: contract, before any code

For each milestone, write `milestones/<MIL>/contract.md` in the mission drive. One row per checklist line, per sentence of the milestone, and per instruction in "Notes for the coder" that asks for something:

- the requirement, verbatim;
- its variants: when it says every, each, any, never, exactly, all or "even when", list what it ranges over. In this repository that is usually: each public path that reaches the rule (library call, CLI command, the binary under each `MINIFACTORY_ROLE`), each sibling folder or entity kind, local clone versus authority versus after fetch or push, each role, each state, success and refusal, both edges of a limit. One row per variant, or one line saying why a variant is out of reach;
- the test that will prove each variant, its file, and whether it guards a fix (then it must fail on the old code);
- any reading you chose where the mission leaves room: the ruling, why, and what it costs if wrong. Prefer the reading a reviewer would hold you to.

The contract is done when every requirement has a row and every row has a test. If a row needs a file outside `touches`, contradicts a decision, or cannot be made true, apply "When to stop".

## Phase 2: each milestone, in order

1. Tests: write the contract's tests for this milestone. Where they name something new, declare it empty so the tests commit compiles alone. Run them and see each new test fail for the reason the requirement gives; a test that already passes is a finding about the test. Commit.
2. Code: write it, with `cargo check -p <crate>` after each batch of related edits. Run the milestone's tests, then the crate's. Commit.
3. For a test that guards a fix, run it on the code before your change (worktree outside the repository, its own `CARGO_TARGET_DIR`) and note which fail.
4. Update `milestones/<MIL>/notes.md`: status, both commits, test counts, rulings, surprises with their evidence, and `next:` with the exact next action. One fact per line.

Tests verify the requirement; they do not define it. Never weaken, loosen or remove an assertion, and never special-case a test's inputs. If a type change forces a test change, keep one assertion per intermediate state and say so in the commit message.

## Phase 3: verify, once, on the final commit

`cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; in the `full` lane, the concurrency tests several times in a row. Send output to a file and keep only the summary lines and the first error. Record the commit and the counts. Every count the mission asks for is a number in the report, never "in progress".

## Phase 4: self-review gate

Replay what the reviewer will do, on artifacts, not on impressions. Each item passes or is fixed now (tests first), then phase 3 is rerun for the affected crate.

1. Each contract row: open its test, read the assertion. Would it fail if the requirement were false? Does it cover every variant of the row?
2. Missing, extra, misunderstood: a requirement with no change; a change with no requirement; a requirement built differently from its words.
3. `git diff --name-only main...HEAD`: every file inside `touches`, or the mission folder.
4. `git log main..HEAD`: each milestone has a tests commit before its code commit, and each tests commit compiles alone.
5. Every existing test you changed: setup only, or an assertion? No assertion weakened.
6. The diff has no `unwrap(`, `expect(`, `panic!`, `let _ =` on a fallible result, `#[allow`, `_ =>` on a project enum, or unchecked index outside tests; no new dependency without a stated reason.
7. The report has a row and evidence for every contract row.

Do not ask a subagent to review or re-verify: the reviewer is the independent check. Do not rerun a check that already passed on the same commit.

## Phase 5: report and pull request

Write `report.md` in the mission folder (format in `references/report-format.md`). Commit, push to your branch, open a pull request against `main`, do not merge. Stay open: findings may come back to you.

## Fix rounds

For each blocking finding, one at a time: write a test that reproduces it and see it fail; list the finding's siblings along the same dimensions as the contract (other folders, kinds, paths, modes) and add a test for each sibling that also fails; fix the cause; see all of them pass. Write `fixes/<round>/notes.md` in the drive and `fix-round-N.md` in the mission folder: finding, tests red then green, siblings checked, commits, commands.

## When to stop

Stop the affected work, not the whole mission, when: a decided decision looks wrong or contradicts the mission; a change needs a file outside `touches`; a line cannot be made true as written, or only by weakening an assertion; the mission would settle something the notebook marks open for a human; three attempts at one failure have not found its cause.

Then finish every milestone that does not depend on it, write the report with `Blocked:` and the exact question in its first line, push, and open the pull request as a draft. A blocked line reported plainly is a correct outcome; a line made to look green is not.

Everything else is a ruling: decide, record it in the notes and in the report with why and what it costs if wrong, and continue.

## Keeping cost down

Read less: listed context, then grep. Short output: details in a file. Narrow tests first, the workspace once. No narration between tool calls. Short notes and a short report.

References, read when needed:
- `references/variants.md`: dimensions to expand per kind of rule, with examples from past reviews.
- `references/old-code-run.md`: the worktree and target-dir procedure, and how to record its result.
- `references/report-format.md`: the report and fix-round templates.
- `references/notes-format.md`: contract and notes templates, and the resume steps.
- `references/commands.md`: the exact commands and the output filters.
```

### Notes on the draft

- **Additions to the current `coder.md`:** the contract phase and variant matrix; the self-review gate; stop rules plus what to do after stopping (draft pull request); the sibling step in fix rounds; notes in the drive; the token rules. Everything else restates the prompt.
- **Not contradicting the repository:** tests before code per milestone, tests commits that compile alone, no weakened assertion, `touches`, the old-code worktree with its own target directory, the final commands, prose report with the table, staying open for fixes and `fix-round-N.md` are all kept. "`cargo check` after each batch of related edits" interprets "after each edit" in CLAUDE.md; if the human wants it literal, drop "batch of related".
- **Checks needed from the human:** (1) where notes live while this repository builds itself without a drive (DEC-0001), see 2.5; (2) whether a blocked mission opens a draft PR (the current prompt says open a PR, not which kind); (3) whether the drive's `contract.md` per milestone is acceptable inside the imposed layout `milestones/<id>/**` (it is by MIS-0008's rule, but the reviewer prompt does not yet mention reading it).
- **Why no "double-check" language:** the coder runs on Opus. Its prompting guide says verification and re-check instructions cause over-verification at no quality gain. The gate here asks for artifacts that a missing step leaves visibly empty, not for repeated judgment.
- **Possible harness support (not in the skill):** a Stop hook that refuses to end the session while `report.md` has fewer checklist rows than `mission.md` or contains "in progress"; DEC-0003's CLI already refuses code before tests.

### Report format (for `references/report-format.md`)

1. Status line: `Complete: N of N checklist lines covered; fmt, clippy and tests pass on <commit>.` or `Blocked: <line>; question: <one sentence>.`
2. What was built: per milestone, two to four sentences.
3. Checklist: line (verbatim, shortened if long) | test(s), file and name | variants covered | evidence (fails on old code, passes N runs, count).
4. Commands on the final commit: command, result, counts.
5. Tests on the old code (when required): tests commit, new tests that fail there, new tests that pass there and why that is expected.
6. Changed existing tests: name, setup only or assertion, why.
7. Where the mission left room: ruling, why, cost if wrong.
8. Not done or blocked: what and why.
9. Notebook candidates: things noticed outside the mission, not fixed.
Length: as long as the evidence needs, no restated mission, no narrative of the session.

## 4. Put in reference files, not in the main skill

- `variants.md`: the catalog of dimensions to expand (paths, sibling folders and kinds, local/authority/after sync, roles, states, limit edges, symbolic and malformed inputs), each with one past finding as an example (MIS-0003 `append` versus `write_group`; MIS-0005 rounds 1 to 4; NB-0022). Read in phase 1.
- `old-code-run.md`: worktree creation outside the repository, separate `CARGO_TARGET_DIR`, `--no-fail-fast`, recording failing and passing new tests, cleanup; `RUSTC_BOOTSTRAP` note for `compile_fail` codes (NB-0019). Read only when a test guards a fix.
- `report-format.md`: the report and `fix-round-N.md` templates above. Read in phase 5.
- `notes-format.md`: contract and notes templates, the resume steps, the drive limits (text only, 2 MiB, 200 files). Read in phase 1 and on resume.
- `commands.md`: the exact final commands per lane, concurrency repetition counts, and output filters (`grep -E '^test result|FAILED|panicked|^error'` on a saved log). Read in phase 3.
- A short claim-to-evidence table (adapted from `verification-before-completion`) and the code-rule grep patterns: read in phase 4.
- Not to include anywhere: long rationalization tables, capitalized "MUST" stacks, repository tours, generic "write clean code" advice.

## 5. Uncertainties

- The Opus 5 guidance against verification instructions is from the vendor's docs, not from an independent measurement; the gate here is designed as artifact production to stay on the right side of it, but this should be checked by running the skill on two or three past missions (for example replaying MIS-0005 milestone 2) and counting tokens and blocking findings.
- No source measured the effect of a requirement-to-test table on review rounds directly; the case rests on MAST's objective-verification gain, the harness-design planner result, and this repository's own history.
- The Amp manual pages on subagents and the oracle could not be read; Cline's current repository no longer has the prompt text the older docs describe.
